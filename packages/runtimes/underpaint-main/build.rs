//! Tells Tauri which commands a page may ask for, so that each window can be given its own few.

use tauri_build::{AppManifest, Attributes};

const COMMANDS: &[&str] =
    &["about", "begin", "copy_words", "create", "example", "forget", "leave", "open", "pick", "update", "wear"];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=public/icons");
    tauri_build::try_build(Attributes::new().app_manifest(AppManifest::new().commands(COMMANDS)))?;
    Ok(())
}
