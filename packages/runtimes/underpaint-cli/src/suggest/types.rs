//! Scope a real no-emit compiler invocation to the entry points. Never install software on a save.
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

use crate::{Fault, print};

const INSTALL: &str =
    "Run npm install --save-dev typescript@7.1.2 in the project or set UNDERPAINT_TSC to the compiler executable.";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Mode {
    #[default]
    Auto,
    Required,
    Off,
}

/// A private compiler cache for this watch session. Never read or write the project's build information.
#[derive(Default)]
pub(super) struct Compiler {
    cache: Option<PathBuf>,
    pub(super) dependencies: BTreeSet<PathBuf>,
}

impl Drop for Compiler {
    fn drop(&mut self) {
        if let Some(dir) = &self.cache {
            drop(fs::remove_file(dir.join("tsconfig.json")));
            drop(fs::remove_file(dir.join("cache.tsbuildinfo")));
            drop(fs::remove_dir(dir));
        }
    }
}

pub(super) struct Check {
    pub(super) state: &'static str,
    pub(super) status: u8,
    pub(super) diagnostics: Vec<Value>,
}

impl Check {
    const fn new(state: &'static str) -> Self {
        Self { state, status: 0, diagnostics: Vec::new() }
    }
}

fn compiler(folder: &Path) -> Option<Command> {
    if let Some(exe) = env::var_os("UNDERPAINT_TSC") {
        return Some(Command::new(exe));
    }
    for parent in folder.ancestors() {
        let js = parent.join("node_modules/typescript/bin/tsc");
        if js.is_file() {
            let mut cmd = Command::new(if executable("node").is_some() { "node" } else { "bun" });
            cmd.arg(js);
            return Some(cmd);
        }
    }
    if cfg!(windows)
        && let Some(paths) = env::var_os("PATH")
    {
        // npm on Windows puts a .cmd shim next to node_modules. Run the installed entry directly.
        for dir in env::split_paths(&paths).filter(|dir| dir.is_absolute()) {
            let js = dir.join("node_modules/typescript/bin/tsc");
            if js.is_file() {
                let mut cmd = Command::new("node");
                cmd.arg(js);
                return Some(cmd);
            }
        }
    }
    executable("tsc").map(Command::new)
}

fn executable(name: &str) -> Option<PathBuf> {
    let name = format!("{name}{}", env::consts::EXE_SUFFIX);
    env::split_paths(&env::var_os("PATH")?).filter(|p| p.is_absolute()).map(|dir| dir.join(&name)).find(|p| p.is_file())
}

impl Compiler {
    fn project(&mut self, folder: &Path, files: &[PathBuf]) -> Result<PathBuf, Fault> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        if self.cache.is_none() {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let mut dir = env::temp_dir().join(format!("underpaint-types-{}-{id}", std::process::id()));
            // A prior watch can have been interrupted and the operating system can reuse a process ID.
            while let Err(e) = fs::create_dir(&dir) {
                if e.kind() != std::io::ErrorKind::AlreadyExists {
                    return Err(e.into());
                }
                let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
                dir = env::temp_dir().join(format!("underpaint-types-{}-{suffix}", std::process::id()));
            }
            self.cache = Some(dir);
        }
        let dir = self.cache.as_ref().ok_or("no TypeScript cache")?;
        let mut config = json!({"compilerOptions": {
            "strict": true, "noCheck": false, "noEmit": true, "allowImportingTsExtensions": true,
            "erasableSyntaxOnly": true, "incremental": true, "tsBuildInfoFile": dir.join("cache.tsbuildinfo"),
            "composite": false
        }, "files": files, "include": [], "exclude":[]});
        let mut inherited = false;
        for parent in folder.ancestors() {
            let project = parent.join("tsconfig.json");
            self.dependencies.insert(project.clone());
            if project.is_file() {
                config["extends"] = json!(project);
                inherited = true;
                break;
            }
        }
        if !inherited {
            config["compilerOptions"]["target"] = json!("esnext");
            config["compilerOptions"]["module"] = json!("nodenext");
        }
        let path = dir.join("tsconfig.json");
        print::keep(&path, &serde_json::to_vec(&config)?)?;
        Ok(path)
    }

    pub(super) fn check(&mut self, source: &str, mode: Mode) -> Result<Check, Fault> {
        // A deleted import must not stay in the watch graph forever.
        self.dependencies.clear();
        let entry = std::path::absolute(source)?;
        let folder = entry.parent().ok_or("choose one scene file")?;
        if !entry.extension().is_some_and(|e| e == "ts" || e == "mts") {
            return Ok(Check::new("notApplicable"));
        }
        if mode == Mode::Off {
            return Ok(Check::new("disabled"));
        }
        let Some(mut cmd) = compiler(folder) else {
            let mut check = Check::new("unavailable");
            check.status = if mode == Mode::Required { 2 } else { 0 };
            check
                .diagnostics
                .push(json!({"code":"compiler-unavailable","message":"Skipped TypeScript.", "fix":INSTALL}));
            return Ok(check);
        };
        let mut files = vec![entry.clone()];
        files.extend(["movie.ts", "movie.mts"].map(|s| folder.join(s)).into_iter().filter(|file| file.is_file()));
        let config = self.project(folder, &files)?;
        let result = cmd
            .arg("--project")
            .arg(config)
            .args(["--pretty", "false", "--locale", "en", "--listFiles"])
            .output()
            .map_err(|e| format!("Cannot start TypeScript: {e}. {INSTALL}"))?;
        let output = String::from_utf8_lossy(&result.stdout);
        let mut messages = String::new();
        for line in output.lines() {
            if Path::new(line).is_absolute() && !line.contains("error TS") {
                if !line.replace('\\', "/").contains("/node_modules/typescript/lib/") {
                    self.dependencies.insert(PathBuf::from(line));
                }
            } else {
                messages.push_str(line);
                messages.push('\n');
            }
        }
        if result.status.success() {
            return Ok(Check::new("passed"));
        }
        messages.push_str(&String::from_utf8_lossy(&result.stderr));
        let diagnostics = diagnostics(&messages);
        if diagnostics.is_empty() {
            return Err(format!("Compiler stopped: {messages}. {INSTALL}").into());
        }
        Ok(Check { state: "failed", status: 1, diagnostics })
    }
}

/// Split at the last parentheses so a drive letter or parentheses in a directory survive.
fn diagnostics(text: &str) -> Vec<Value> {
    let mut result: Vec<Value> = Vec::new();
    for line in text.lines() {
        let Some((where_, detail)) = line.split_once("error TS") else {
            if let Some(last) = result.last_mut() {
                let prior = last["message"].as_str().unwrap_or_default();
                last["message"] = json!(format!("{prior}\n{line}"));
            }
            continue;
        };
        let (code, message) = detail.split_once(": ").unwrap_or(("", detail));
        let mut item = json!({"code": format!("TS{code}"), "message":message});
        if let Some((file, point)) = where_.trim_end_matches([':', ' ', ')']).rsplit_once('(')
            && let Some((row, col)) = point.split_once(',')
            && let (Ok(row), Ok(col)) = (row.parse::<usize>(), col.parse::<usize>())
        {
            item["file"] = json!(file);
            item["line"] = json!(row);
            item["column"] = json!(col);
        }
        result.push(item);
    }
    result
}

#[cfg(test)]
mod tests {
    #[test]
    fn compiler_locations_and_continuations() {
        let errors =
            super::diagnostics("C:\\film (1)\\a.ts(7,32): error TS123: Bad field\n  detail\nerror TS765: Missing file");
        assert_eq!(errors[0]["file"], "C:\\film (1)\\a.ts");
        assert_eq!(errors[0]["line"], 7);
        assert_eq!(errors[0]["column"], 32);
        assert_eq!(errors[0]["message"], "Bad field\n  detail");
        assert_eq!(errors[1]["code"], "TS765");
        assert!(errors[1].get("file").is_none());
    }
}
