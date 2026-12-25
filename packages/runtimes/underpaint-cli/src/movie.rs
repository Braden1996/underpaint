//! A folder of scenes is one movie. Its scenes stand in the order of their names, unless `movie.ts` or `movie.json` says another.

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use rayon::prelude::*;
use underpaint_desk::name_of;
use underpaint_pack::named;
use underpaint_schema::{Movie as Book, Scene};

use crate::shelf::Shelf;
use crate::{Fault, book};

pub(crate) struct Movie {
    pub shelf: Shelf,
    pub title: String,
    pub scenes: Vec<String>,
    /// Its style, its library and its sequences.
    pub book: Book,
}

impl Movie {
    /// The movie in a folder, or the one that a single scene makes.
    pub(crate) fn open(path: &Path) -> Result<Self, Fault> {
        fs::metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
        if path.is_dir() {
            return Self::of(Shelf::new(path)?);
        }
        let folder = path.parent().filter(|folder| !folder.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
        let name = path.file_name().and_then(OsStr::to_str).ok_or("this file has no name")?.to_owned();
        let title = named(name_of(crate::shelf::stem(&name)));
        Ok(Self { shelf: Shelf::new(folder)?, title, scenes: vec![name], book: book::read(folder)? })
    }

    /// Everything on a shelf.
    pub(crate) fn of(shelf: Shelf) -> Result<Self, Fault> {
        let book = book::read(shelf.root())?;
        let there = shelf.scenes()?;
        let scenes = underpaint_library::order(&book).unwrap_or_else(|| there.clone());
        if let Some(name) = scenes.iter().find(|name| !there.contains(name)) {
            return Err(format!("the movie names a scene that is not there: {name}").into());
        }
        if scenes.is_empty() {
            return Err(format!("{}: no scene is in this folder", shelf.root().display()).into());
        }
        let folder = shelf.root().file_name().and_then(OsStr::to_str).unwrap_or("Movie");
        let title = book.title.clone().unwrap_or_else(|| named(name_of(folder)));
        Ok(Self { shelf, title, scenes, book })
    }

    /// Every scene of it, in order, with what the movie says about each.
    pub(crate) fn read(&self) -> Result<Vec<Scene>, Fault> {
        let path = |name: &String| self.shelf.path(name).ok_or_else(|| format!("{name}: no such scene in this folder"));
        self.scenes.par_iter().map(|name| crate::dressed(&path(name)?, name, &self.book)).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::Movie;
    use crate::shelf::Shelf;

    #[test]
    fn a_folder_is_a_movie_in_the_order_of_its_names() {
        let movie = Movie::open(Path::new("../../../examples")).unwrap();
        assert_eq!(movie.title, "Examples");
        assert!(movie.scenes.is_sorted() && movie.scenes.contains(&"letter.scene.json".to_owned()));
        let one = Movie::open(Path::new("../../../examples/letter.scene.json")).unwrap();
        assert_eq!((one.title.as_str(), one.scenes.len()), ("Letter", 1));
    }

    #[test]
    fn a_movie_can_name_itself_and_its_order() {
        let folder = std::env::temp_dir().join(format!("underpaint-movie-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        for name in ["a.scene.json", "b.scene.json"] {
            fs::copy("../../../examples/letter.scene.json", folder.join(name)).unwrap();
        }
        let told = |text: &str| {
            fs::write(folder.join("movie.json"), text).unwrap();
            Movie::of(Shelf::new(&folder).unwrap()).map(|movie| (movie.title, movie.scenes))
        };
        let (title, scenes) =
            told(r#"{ "title": "Two letters", "scenes": ["b.scene.json", "a.scene.json"] }"#).unwrap();
        assert_eq!((title.as_str(), scenes[0].as_str()), ("Two letters", "b.scene.json"));
        assert!(told(r#"{ "scenes": ["c.scene.json"] }"#).unwrap_err().to_string().contains("c.scene.json"));
        let sequence = r#"{ "sequences": [{ "id": "one", "scenes": ["b.scene.json"] }], "scenes": ["a.scene.json"] }"#;
        assert_eq!(told(sequence).unwrap().1, ["b.scene.json", "a.scene.json"]);
        fs::write(folder.join("movie.ts"), "export default {};").unwrap();
        assert!(told("{}").unwrap_err().to_string().contains("keep one of them"));
        fs::remove_dir_all(&folder).unwrap();
    }
}
