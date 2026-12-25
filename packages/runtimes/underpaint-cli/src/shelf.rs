//! What lies in a folder of scenes: the scenes, and the takes and pictures beside them.

use std::ffi::OsStr;
use std::fs;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::path::{Component, Path, PathBuf};

use crate::Fault;
use crate::book::is_book;
use crate::script::is_script;

/// The folder beside a scene that holds its finished films.
const TAKES: &str = "takes";
/// What the page may read, and how a browser has to take it.
const KINDS: [(&str, &str); 12] = [
    ("html", "text/html; charset=utf-8"),
    ("js", "text/javascript"),
    ("css", "text/css"),
    ("woff2", "font/woff2"),
    ("svg", "image/svg+xml"),
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("webp", "image/webp"),
    ("mp4", "video/mp4"),
    ("m4a", "audio/mp4"),
    ("wav", "audio/wav"),
];

/// One folder. Everything outside it stays unread.
pub(crate) struct Shelf {
    root: PathBuf,
}

impl Shelf {
    pub(crate) fn new(root: &Path) -> Result<Self, Fault> {
        Ok(Self { root: fs::canonicalize(root)? })
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    /// The names of the scenes, in the order of the alphabet.
    pub(crate) fn scenes(&self) -> Result<Vec<String>, Fault> {
        let mut found: Vec<String> = names(&self.root)?.into_iter().filter(|name| self.is_scene(name)).collect();
        found.sort();
        Ok(found)
    }

    fn is_scene(&self, name: &str) -> bool {
        if name.ends_with(".scene.json") || name.ends_with(".msgpack") {
            return true;
        }
        // The helpers export no scene, and the movie file exports the movie.
        is_script(name)
            && !is_book(name)
            && !name.ends_with(".d.ts")
            && fs::read_to_string(self.root.join(name)).is_ok_and(|text| text.contains("export default"))
    }

    /// Finished films of a scene: `takes/<scene>*.mp4`. With one scene in the folder every film is its own.
    pub(crate) fn takes(&self, scene: &str) -> Vec<String> {
        let stem = stem(scene);
        let films = names(&self.root.join(TAKES)).unwrap_or_default().into_iter();
        let films =
            films.filter(|name| Path::new(name).extension().is_some_and(|kind| kind.eq_ignore_ascii_case("mp4")));
        let alone = self.scenes().is_ok_and(|all| all.len() == 1);
        let mut found: Vec<String> = films.filter(|name| alone || name.starts_with(stem)).collect();
        found.sort();
        found.into_iter().map(|name| format!("{TAKES}/{name}")).collect()
    }

    /// The whole path of something in the folder that is there and may be read, and its kind.
    pub(crate) fn find(&self, name: &str) -> Option<(PathBuf, &'static str)> {
        let kind = kind(name)?;
        let inside = Path::new(name).components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir));
        let path = fs::canonicalize(self.root.join(name)).ok()?;
        // A link may lead out of the folder.
        (inside && path.starts_with(&self.root) && path.is_file()).then_some((path, kind))
    }

    /// A picture that the movie file names. Several movies can share a library, so it may lie outside the folder.
    pub(crate) fn picture(&self, name: &str) -> Option<(PathBuf, &'static str)> {
        let kind = kind(name).filter(|kind| kind.starts_with("image/"))?;
        let path = fs::canonicalize(self.root.join(name)).ok()?;
        path.is_file().then_some((path, kind))
    }

    pub(crate) fn path(&self, scene: &str) -> Option<String> {
        let known = self.scenes().ok()?.iter().any(|name| name == scene);
        known.then(|| self.root.join(scene).to_str().map(str::to_owned)).flatten()
    }

    /// Another number after any change in the folder, or in the takes.
    pub(crate) fn revision(&self) -> u64 {
        let mut sum = DefaultHasher::new();
        for folder in [self.root.clone(), self.root.join(TAKES)] {
            let mut files = names(&folder).unwrap_or_default();
            files.sort();
            for name in files {
                let about = fs::metadata(folder.join(&name)).ok();
                let written = about.map(|about| (about.modified().ok(), about.len()));
                (name, written).hash(&mut sum);
            }
        }
        // A page reads whole numbers up to 2^53.
        sum.finish() >> 11
    }
}

/// "the-letter" of "the-letter.scene.json".
pub(crate) fn stem(scene: &str) -> &str {
    scene.split('.').next().unwrap_or(scene)
}

fn kind(name: &str) -> Option<&'static str> {
    let end = Path::new(name).extension().and_then(OsStr::to_str)?.to_lowercase();
    KINDS.iter().find(|(one, _)| *one == end).map(|(_, kind)| *kind)
}

fn names(folder: &Path) -> Result<Vec<String>, Fault> {
    let files = fs::read_dir(folder)?.filter_map(Result::ok);
    Ok(files.filter_map(|file| file.file_name().into_string().ok()).filter(|name| !name.starts_with('.')).collect())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Shelf;

    #[test]
    fn a_shelf_gives_only_what_lies_on_it() {
        let shelf = Shelf::new(Path::new("../../../examples")).unwrap();
        assert!(shelf.scenes().unwrap().contains(&"letter.scene.json".to_owned()));
        assert!(shelf.path("letter.scene.json").is_some());
        for name in ["../README.md", "../docs/brand/mark-dark.svg", "/etc/hosts", "letter.scene.json"] {
            assert!(shelf.find(name).is_none(), "{name}");
        }
        assert!(shelf.path("../Cargo.toml").is_none());
    }
}
