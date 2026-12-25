//! Whether a movie is written as programs.
//!
//! A scene in TypeScript runs with the rights of the person who opens it. In a terminal that is plain. In an app a folder
//! looks like a document, so the app asks before it opens one from somebody else.

use std::fs;
use std::path::Path;

/// Whether opening this folder runs something. The same endings as `script.rs` of the command.
pub(crate) fn runs(folder: &Path) -> bool {
    let Ok(files) = fs::read_dir(folder) else { return false };
    files.filter_map(Result::ok).any(|file| {
        let path = file.path();
        path.extension().is_some_and(|end| ["ts", "mts", "js", "mjs"].iter().any(|one| end == *one))
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::runs;

    #[test]
    fn only_scripts_run() {
        assert!(!runs(Path::new("capabilities")));
        assert!(!runs(Path::new("nowhere")));
        assert!(runs(Path::new("../../../examples")));
    }
}
