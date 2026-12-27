//! Watch source content, never a clock or compiler banner. Recheck after the pass to discard obsolete work.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

use crate::print;

/// Read literal local import paths before running a script, including an incomplete graph.
/// This is a watch hint, never an interpreter or a substitute for the compiler's resolved list.
fn imports(mut text: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut literal = false;
    while let Some(first) = text.chars().next() {
        if text.starts_with("//") {
            text = text.split_once('\n').map_or("", |(_, rest)| rest);
        } else if text.starts_with("/*") {
            text = text.split_once("*/").map_or("", |(_, rest)| rest);
        } else if matches!(first, '\'' | '"' | '`') {
            text = &text[1..];
            let mut escape = false;
            let end = text.find(|c| {
                let close = !escape && c == first;
                escape = !escape && c == '\\';
                close
            });
            let Some(end) = end else { break };
            let value = &text[..end];
            if literal
                && (value.starts_with("./") || value.starts_with("../"))
                && !value.contains(['\\', '\n', '\r'])
                && !value.contains("${")
            {
                let name = value.split(['?', '#']).next().unwrap_or(value);
                names.push(name);
            }
            text = &text[end + 1..];
            literal = false;
        } else if first.is_alphanumeric() || matches!(first, '_' | '$') {
            let end = text.find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '$'))).unwrap_or(text.len());
            literal = matches!(&text[..end], "from" | "import" | "require");
            text = &text[end..];
        } else {
            if !first.is_whitespace() && first != '(' {
                literal = false;
            }
            text = &text[first.len_utf8()..];
        }
    }
    names
}

fn local_files(dir: &Path, name: &str, pending: &mut Vec<PathBuf>) {
    let path = dir.join(name);
    let path = std::path::absolute(&path).unwrap_or(path);
    if path.extension().is_none() && !path.is_file() {
        // CommonJS supports extensionless files and index modules. Track missing candidates
        // as well, so creating the dependency after a failed save wakes the watch.
        for ext in ["js", "ts", "json", "mjs", "mts", "cjs", "cts"] {
            pending.push(path.with_extension(ext));
            pending.push(path.join("index").with_extension(ext));
        }
    }
    pending.push(path);
}

fn config(dir: &Path, name: &str, pending: &mut Vec<PathBuf>) {
    for folder in dir.ancestors() {
        let file = folder.join(name);
        let found = file.is_file();
        pending.push(file);
        if found {
            break;
        }
    }
}

#[derive(PartialEq, Eq)]
pub(super) struct Revision(BTreeMap<PathBuf, Option<String>>);

impl Revision {
    pub(super) fn read(source: &str, dependencies: &BTreeSet<PathBuf>) -> Self {
        let mut inputs = BTreeMap::new();
        let entry = std::path::absolute(source).unwrap_or_else(|_| PathBuf::from(source));
        let mut pending = dependencies.iter().cloned().collect::<Vec<_>>();
        if let Some(dir) = entry.parent() {
            pending.extend(crate::book::FILES.map(|name| dir.join(name)));
            pending.push(dir.join("guide.json"));
            if entry.extension().is_some_and(|s| s == "ts" || s == "mts") {
                config(dir, "tsconfig.json", &mut pending);
            }
        }
        pending.push(entry);
        let mut resolved = BTreeSet::new();
        let mut dirs = BTreeSet::new();
        while let Some(file) = pending.pop() {
            if inputs.contains_key(&file) {
                continue;
            }
            let bytes = fs::read(&file).ok();
            inputs.insert(file.clone(), bytes.as_deref().map(print::hash));
            let (Some(dir), Some(bytes)) = (file.parent(), bytes) else { continue };
            if file.extension().is_some_and(|e| e == "json")
                || dir.components().any(|x| x.as_os_str() == "node_modules")
            {
                continue;
            }
            // Keep the original lookup path in the watch map but only traverse an actual
            // module once, even through a cycle of symlinks or sub/../ spellings.
            let Ok(real) = fs::canonicalize(&file) else { continue };
            if !resolved.insert(real) {
                continue;
            }
            if dirs.insert(dir.to_owned()) {
                config(dir, "package.json", &mut pending);
            }
            for name in imports(&String::from_utf8_lossy(&bytes)) {
                local_files(dir, name, &mut pending);
            }
        }
        Self(inputs)
    }

    pub(super) fn fingerprint(&self) -> String {
        let mut bytes = Vec::new();
        for (name, value) in &self.0 {
            bytes.extend(name.to_string_lossy().replace('\\', "/").as_bytes());
            bytes.push(0);
            bytes.extend(value.as_deref().unwrap_or("-").as_bytes());
        }
        print::hash(&bytes)
    }

    pub(super) fn stale(&self, now: &Self) -> bool {
        self != now
    }

    pub(super) fn wait(self, source: &str, files: &BTreeSet<PathBuf>) -> Self {
        // Respond quickly to a burst of saves, then back off while the writer is thinking.
        const SETTLE: u64 = 35;
        let mut last = self;
        let mut changed = false;
        let mut pause = SETTLE;
        loop {
            sleep(Duration::from_millis(pause));
            // Hash known files while idle. Rebuild the import graph only after a change.
            if last.0.iter().any(|(file, hash)| fs::read(file).ok().map(|bytes| print::hash(&bytes)) != *hash) {
                last = Self::read(source, files);
                changed = true;
                pause = SETTLE;
            } else if changed {
                return last;
            } else {
                pause = (pause * 2).min(100);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_sources_exclude_comments_computed_paths_and_plain_strings() {
        let text = r#"
            // import "../unrelated.ts"
            const note = "she writes \"import './fiction.ts'\" on the blackboard";
            /* export { name } from './old.ts' */
            import type { Beat } from /* about a performance */ './sdk/types.ts';
            import "./setup.mjs";
            export * as cards
                from '../cards.js';
            const choice = await import(`./camera.mts?first`);
            const asset = require('./props');
            import { module } from 'dependency';
            const computed = import(`./${path}.mjs`);
        "#;
        assert_eq!(imports(text), ["./sdk/types.ts", "./setup.mjs", "../cards.js", "./camera.mts", "./props"]);
    }

    #[test]
    fn nested_imports_recover_without_compiler_output_and_drop_unrelated_files() {
        let root = std::env::temp_dir().join(format!("underpaint-watch-graph-{}", std::process::id()));
        let folder = root.join("film");
        let sdk = root.join("sdk");
        fs::create_dir_all(&folder).unwrap();
        fs::create_dir_all(&sdk).unwrap();
        let entry = folder.join("scene.ts");
        let nested = sdk.join("nested.mjs");
        let read = || Revision::read(entry.to_str().unwrap(), &BTreeSet::new());
        fs::write(&entry, "import { choice } from '../sdk/entry.ts';").unwrap();
        fs::write(sdk.join("entry.ts"), "export { choice } from './nested.mjs';").unwrap();
        let missing = read();
        fs::write(&nested, "import '../film/scene.ts'; export const choice = 'hold';").unwrap();
        let good = read();
        assert!(missing.stale(&good));
        fs::write(folder.join("other.ts"), "unrelated").unwrap();
        fs::write(sdk.join("unrelated.ts"), "unrelated").unwrap();
        assert!(!good.stale(&read()));
        fs::write(&nested, "export const choice = 'fragment';").unwrap();
        assert!(good.stale(&read()));
        fs::write(&entry, "export default {};").unwrap();
        let removed = read();
        fs::remove_file(nested).unwrap();
        assert!(!removed.stale(&read()));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_local_movie_and_newly_resolved_compiler_inputs_can_invalidate_a_pass() {
        let root = std::env::temp_dir().join(format!("underpaint-watch-movie-{}", std::process::id()));
        let parts = root.join("parts");
        fs::create_dir_all(&parts).unwrap();
        let entry = root.join("scene.js");
        let read = |files| Revision::read(entry.to_str().unwrap(), files);
        let none = BTreeSet::new();
        fs::write(&entry, "export default {};").unwrap();
        let before = read(&none);
        fs::write(root.join("movie.js"), "export default require('./parts');").unwrap();
        let missing = read(&none);
        assert!(before.stale(&missing));
        fs::write(parts.join("index.js"), "module.exports = {};").unwrap();
        let ready = read(&none);
        assert!(missing.stale(&ready));
        let alias = parts.join("external.ts");
        fs::write(&alias, "export const name = 'film';").unwrap();
        let resolved = BTreeSet::from([alias]);
        assert!(!ready.stale(&read(&none)));
        assert!(ready.stale(&read(&resolved)));
        assert!(!read(&resolved).stale(&read(&resolved)));
        fs::remove_dir_all(root).unwrap();
    }
}
