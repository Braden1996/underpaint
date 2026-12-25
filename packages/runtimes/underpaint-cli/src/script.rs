//! Scenes that are written as TypeScript.

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use underpaint_script::{LIBRARY, STARTER};

use crate::Fault;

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

/// Writes the library and a first scene. A scene that is there already is kept.
pub(crate) fn init(folder: &str, out: &mut impl io::Write) -> Result<(), Fault> {
    let folder = Path::new(folder);
    fs::create_dir_all(folder)?;
    for (name, text) in LIBRARY {
        fs::write(folder.join(name), text)?;
        writeln!(out, "wrote {}", folder.join(name).display())?;
    }
    for (name, text) in [("scene.ts", STARTER), ("tsconfig.json", SETTINGS)] {
        let path = folder.join(name);
        if path.exists() {
            writeln!(out, "kept {}", path.display())?;
        } else {
            fs::write(&path, text)?;
            writeln!(out, "wrote {}", path.display())?;
        }
    }
    writeln!(out, "next: underpaint check {}", folder.join("scene.ts").display())?;
    Ok(())
}
