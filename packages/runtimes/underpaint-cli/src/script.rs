//! Scenes that are written as TypeScript.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, ExitCode};

use block_in_script::{LIBRARY, STARTER};

use crate::{Fault, Outcome, print};

/// Prints what the file exports. Node 22.18 and later, and Bun, run TypeScript as it is.
const RUN: &str = "const { pathToFileURL } = await import('node:url'); \
    const file = await import(pathToFileURL(process.argv.at(-1)).href); \
    if (!file.default) throw new Error('export it: export default scene({ ... }), or movie({ ... }) in movie.ts'); \
    process.stdout.write(JSON.stringify(file.default));";

const SETTINGS: &str = r#"{
  "compilerOptions": {
    "target": "esnext",
    "module": "nodenext",
    "strict": true,
    "noEmit": true,
    "allowImportingTsExtensions": true,
    "erasableSyntaxOnly": true
  }
}
"#;

pub(crate) fn is_script(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|extension| ["ts", "mts", "js", "mjs"].iter().any(|one| extension == *one))
}

/// Runs the script and returns the scene as JSON.
pub(crate) fn run(path: &str) -> Result<Vec<u8>, Fault> {
    fs::metadata(path).map_err(|error| format!("{path}: {error}"))?;
    let full = std::path::absolute(path)?;
    let node = Command::new("node").args(["--no-warnings", "--input-type=module", "-e", RUN, "--"]).arg(&full).output();
    let done = node.or_else(|_| Command::new("bun").args(["-e", RUN, "--"]).arg(&full).output());
    let done = done.map_err(|error| format!("{path}: a script needs Node 22.18 or later, or Bun: {error}"))?;
    if done.status.success() {
        return Ok(done.stdout);
    }
    let said = String::from_utf8_lossy(&done.stderr);
    // The lines of the runtime itself help nobody.
    let useful = said.lines().filter(|line| !line.contains("node:internal") && !line.starts_with("Node.js v"));
    Err(format!("{path}: the script failed\n{}", useful.collect::<Vec<_>>().join("\n").trim()).into())
}

pub(crate) fn sdk(how: &[&str], out: &mut impl io::Write) -> Outcome {
    let topic = match how {
        ["language"] => {
            writeln!(out, "{}", serde_json::to_string_pretty(&block_in_language::catalogue())?)?;
            return Ok(ExitCode::SUCCESS);
        }
        [] => "README",
        [name] => name,
        _ => return Err("use underpaint sdk [topic-or-name]".into()),
    };
    let pages = block_in_script::reference();
    let page = format!("sdk/{topic}.md");
    let body = pages
        .into_iter()
        .find(|(path, _)| path == &page)
        .map(|(_, body)| body)
        .or_else(|| block_in_script::symbol(topic))
        .ok_or_else(|| format!("no SDK page or name matches {topic}. Check the spelling and case in underpaint sdk"))?;
    write!(out, "{body}")?;
    if how.is_empty() {
        writeln!(out, "\nTry underpaint sdk camera, underpaint sdk camera.orbit or underpaint sdk language.")?;
    }
    Ok(ExitCode::SUCCESS)
}

/// Only replace files known to match a previous installation. Never own the scene or compiler settings.
pub(crate) fn init(folder: &str, refresh: bool, out: &mut impl io::Write) -> Result<(), Fault> {
    let folder = Path::new(folder);
    fs::create_dir_all(folder.join("sdk"))?;
    let manifest = folder.join("sdk/installed.json");
    let mut installed: BTreeMap<String, String> = match fs::read(&manifest) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
        Err(e) => return Err(e.into()),
    };
    let pages = block_in_script::reference();
    for (name, text) in LIBRARY.into_iter().chain(pages.iter().map(|(file, body)| (file.as_str(), body.as_str()))) {
        let path = folder.join(name);
        let wanted = print::hash(text.as_bytes());
        if path.try_exists()? {
            let actual = print::hash(&fs::read(&path)?);
            if actual == wanted {
                installed.insert(name.to_owned(), actual);
                continue;
            }
            if installed.get(name) != Some(&actual) || path.is_symlink() {
                if refresh {
                    let updates = folder.join("sdk/updates");
                    fs::create_dir_all(&updates)?;
                    let incoming = updates.join(format!("{}-{wanted}.new", name.replace('/', "-")));
                    if !incoming.try_exists()? {
                        io::Write::write_all(&mut fs::File::create_new(&incoming)?, text.as_bytes())?;
                    }
                    writeln!(
                        out,
                        "kept local {}. Compare with git diff --no-index -- \"{}\" \"{}\"",
                        path.display(),
                        path.display(),
                        incoming.display()
                    )?;
                } else {
                    writeln!(
                        out,
                        "kept local {}. Run underpaint init {} --refresh for a comparison.",
                        path.display(),
                        folder.display()
                    )?;
                }
                continue;
            }
            if !refresh {
                writeln!(out, "update available for {}. Run underpaint init {} --refresh", name, folder.display())?;
                continue;
            }
        }
        fs::write(&path, text)?;
        installed.insert(name.to_owned(), wanted);
        writeln!(out, "wrote {}", path.display())?;
    }
    print::keep(&manifest, &serde_json::to_vec_pretty(&installed)?)?;
    for (name, text) in [("scene.ts", STARTER), ("tsconfig.json", SETTINGS)] {
        let path = folder.join(name);
        if path.exists() {
            writeln!(out, "kept {}", path.display())?;
        } else {
            fs::write(&path, text)?;
            writeln!(out, "wrote {}", path.display())?;
        }
    }
    writeln!(out, "next: underpaint suggest {} --json", folder.join("scene.ts").display())?;
    writeln!(
        out,
        "SDK: {}. For live feedback add --watch. For strict checks install typescript@7.1.2 locally.",
        folder.join("sdk/README.md").display()
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::sdk;

    fn lookup(name: &str) -> String {
        let mut out = Vec::new();
        assert_eq!(sdk(&[name], &mut out).unwrap(), std::process::ExitCode::SUCCESS);
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn a_camera_helper_shows_its_signature_and_its_own_fields() {
        let orbit = lookup("camera.orbit");
        assert!(orbit.contains(r#"orbit(options: Options<"orbit">): Cue<"orbit">"#));
        assert!(orbit.contains("degrees: number;"));
        assert!(orbit.contains("span?: [number, number];"));
        assert!(orbit.contains("underpaint sdk CameraEase"));
        assert!(!orbit.contains("distanceRatio"));
        let mount = lookup("camera.mount");
        assert!(mount.contains("anchor: CameraAnchor;"));
        assert!(mount.contains("underpaint sdk Mount"));
        assert!(!mount.contains("degrees: number;"));
    }

    #[test]
    fn a_name_shows_its_scope_and_links_to_the_full_page() {
        let motion = lookup("Motion");
        assert!(motion.contains("protect?: [number, number][];"));
        assert!(motion.contains("underpaint sdk moving"));
        assert!(motion.contains("underpaint sdk schema-scene"));
        assert!(lookup("Actor.say").contains("underpaint sdk actor"));
        assert!(lookup("Options").contains("(local type)"));
        assert!(lookup("round").contains("(stage.ts only)"));
        let spot = lookup("Spot");
        assert!(spot.contains("underpaint sdk schema-cast"));
        assert!(spot.contains("underpaint sdk stage"));
        let unknown = sdk(&["motion"], &mut Vec::new()).unwrap_err();
        assert!(unknown.to_string().contains("spelling and case"));
        let extra = sdk(&["camera", "orbit"], &mut Vec::new()).unwrap_err();
        assert!(extra.to_string().contains("underpaint sdk"));
    }

    #[test]
    fn catalogue_and_topic_names_keep_their_existing_meaning() {
        let json: serde_json::Value = serde_json::from_str(&lookup("language")).unwrap();
        assert_eq!(json, serde_json::to_value(block_in_language::catalogue()).unwrap());
        assert!(lookup("actor").contains("## Actor.say"));
        assert!(lookup("Actor").contains("class Actor"));
        assert!(!lookup("Actor").contains("## Actor.say"));
    }
}
