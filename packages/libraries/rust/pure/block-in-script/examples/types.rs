//! Prints the TypeScript types of a scene.

use std::io::Write as _;

fn main() -> std::io::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--docs") {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../docs");
        std::fs::create_dir_all(folder.join("sdk"))?;
        for (name, text) in block_in_script::reference() {
            std::fs::write(folder.join(name), text)?;
        }
        return Ok(());
    }
    if std::env::args().nth(1).as_deref() == Some("--write") {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ts");
        for (name, text) in block_in_script::modules() {
            std::fs::write(folder.join(name), text)?;
        }
        return Ok(());
    }
    std::io::stdout().write_all(block_in_script::types().as_bytes())
}
