//! The movies that were opened, newest first, and what this person chose. All of it stays on this computer.

use std::fs;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

use crate::Fault;
use crate::engine::About;

/// Movies that are remembered.
const MOST: usize = 24;
const FILE: &str = "desk.json";
const POSTERS: &str = "posters";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Recent {
    pub folder: PathBuf,
    pub title: String,
    pub scenes: usize,
    /// The file of its picture, among the posters.
    pub poster: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Theme {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    theme: Theme,
    movies: Vec<Recent>,
    /// Folders whose scripts this person let run.
    trusted: Vec<PathBuf>,
}

#[derive(Debug)]
pub(crate) struct Shelf {
    root: PathBuf,
    kept: Mutex<Kept>,
}

impl Shelf {
    /// A file that cannot be read is as good as none: it holds nothing that a person made.
    pub(crate) fn open(root: PathBuf) -> Self {
        let kept = fs::read(root.join(FILE)).ok().and_then(|text| serde_json::from_slice(&text).ok());
        Self { root, kept: Mutex::new(kept.unwrap_or_default()) }
    }

    pub(crate) fn posters(&self) -> PathBuf {
        self.root.join(POSTERS)
    }

    pub(crate) fn theme(&self) -> Theme {
        self.kept().theme
    }

    pub(crate) fn wear(&self, theme: Theme) -> Result<(), Fault> {
        self.change(|kept| kept.theme = theme)
    }

    /// The movies whose folders are there. One on a disk that is not connected comes back with it.
    pub(crate) fn movies(&self) -> Vec<Recent> {
        self.kept().movies.iter().filter(|movie| movie.folder.exists()).cloned().collect()
    }

    pub(crate) fn trusts(&self, folder: &Path) -> bool {
        self.kept().trusted.iter().any(|one| one == folder)
    }

    pub(crate) fn trust(&self, folder: &Path) -> Result<(), Fault> {
        self.change(|kept| {
            if !kept.trusted.iter().any(|one| one == folder) {
                kept.trusted.push(folder.to_owned());
            }
        })
    }

    /// Puts a movie first, with the picture that it has now.
    pub(crate) fn remember(&self, folder: &Path, about: About) -> Result<(), Fault> {
        let name = name(folder);
        if let Some(poster) = &about.poster {
            fs::create_dir_all(self.posters())?;
            fs::write(self.posters().join(&name), poster)?;
        }
        if let Some(glimpse) = &about.glimpse {
            fs::create_dir_all(self.posters())?;
            fs::write(self.posters().join(small(&name)), glimpse)?;
        }
        self.change(|kept| {
            let old = kept.movies.iter().position(|movie| movie.folder == folder).map(|at| kept.movies.remove(at));
            // A script that does not run today keeps the picture of yesterday.
            let poster = about.poster.map(|_| name).or_else(|| old?.poster);
            let movie = Recent { folder: folder.to_owned(), title: about.title, scenes: about.scenes, poster };
            kept.movies.insert(0, movie);
            kept.movies.truncate(MOST);
        })
    }

    /// Takes a movie out of the list. Its folder stays as it is.
    pub(crate) fn forget(&self, folder: &Path) -> Result<(), Fault> {
        self.change(|kept| {
            kept.movies.retain(|movie| movie.folder != folder);
            kept.trusted.retain(|one| one != folder);
        })?;
        // Not every movie has a picture.
        let name = name(folder);
        drop(fs::remove_file(self.posters().join(small(&name))));
        drop(fs::remove_file(self.posters().join(name)));
        Ok(())
    }

    /// The small picture of a movie, and its title, if it was open before.
    pub(crate) fn glimpse(&self, folder: &Path) -> (Option<String>, Option<Vec<u8>>) {
        let title = self.kept().movies.iter().find(|movie| movie.folder == folder).map(|movie| movie.title.clone());
        (title, fs::read(self.posters().join(small(&name(folder)))).ok())
    }

    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change(&self, change: impl FnOnce(&mut Kept)) -> Result<(), Fault> {
        let mut kept = self.kept();
        change(&mut kept);
        fs::create_dir_all(&self.root)?;
        // Half a file would lose every movie, so it takes the place of the old one only when it is whole.
        let half = self.root.join("desk.half");
        fs::write(&half, serde_json::to_vec_pretty(&*kept)?)?;
        fs::rename(half, self.root.join(FILE))?;
        Ok(())
    }
}

/// The picture of a folder.
fn name(folder: &Path) -> String {
    let mut sum = DefaultHasher::new();
    folder.hash(&mut sum);
    format!("{:016x}.png", sum.finish())
}

fn small(name: &str) -> String {
    format!("small-{name}")
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::{env, fs, process};

    use super::{Shelf, Theme};
    use crate::engine::About;

    /// A folder of its own for each test, gone after it.
    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Self {
            let place = env::temp_dir().join(format!("underpaint-app-{name}-{}", process::id()));
            fs::create_dir_all(place.join("gate")).unwrap();
            fs::create_dir_all(place.join("letter")).unwrap();
            Self(place)
        }

        fn shelf(&self) -> Shelf {
            Shelf::open(self.0.join("data"))
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.0));
        }
    }

    fn about(title: &str, poster: Option<&[u8]>) -> About {
        About {
            title: title.to_owned(),
            scenes: 2,
            poster: poster.map(<[u8]>::to_vec),
            glimpse: poster.map(<[u8]>::to_vec),
        }
    }

    fn titles(shelf: &Shelf) -> Vec<String> {
        shelf.movies().into_iter().map(|movie| movie.title).collect()
    }

    #[test]
    fn the_last_movie_is_first_and_stands_there_once() {
        let place = Place::new("order");
        let (shelf, gate, letter) = (place.shelf(), place.0.join("gate"), place.0.join("letter"));
        shelf.remember(&gate, about("Gate", None)).unwrap();
        shelf.remember(&letter, about("Letter", None)).unwrap();
        shelf.remember(&gate, about("The gate", None)).unwrap();
        assert_eq!(titles(&shelf), ["The gate", "Letter"]);
        assert_eq!(titles(&place.shelf()), ["The gate", "Letter"]);
        fs::remove_dir(&letter).unwrap();
        assert_eq!(titles(&shelf), ["The gate"]);
    }

    #[test]
    fn a_picture_stays_when_the_script_fails_and_goes_with_its_movie() {
        let place = Place::new("poster");
        let (shelf, gate) = (place.shelf(), place.0.join("gate"));
        shelf.remember(&gate, about("Gate", Some(b"png"))).unwrap();
        shelf.remember(&gate, about("Gate", None)).unwrap();
        let poster = shelf.posters().join(shelf.movies()[0].poster.as_deref().unwrap());
        assert_eq!(fs::read(&poster).unwrap(), b"png");
        assert_eq!(shelf.glimpse(&gate), (Some("Gate".to_owned()), Some(b"png".to_vec())));
        shelf.forget(&gate).unwrap();
        assert_eq!(shelf.glimpse(&gate), (None, None));
        assert!(shelf.movies().is_empty() && !poster.exists() && gate.exists());
    }

    #[test]
    fn trust_and_theme_last_until_the_next_start() {
        let place = Place::new("trust");
        let gate = place.0.join("gate");
        assert!(!place.shelf().trusts(&gate));
        assert_eq!(place.shelf().theme(), Theme::Dark);
        place.shelf().trust(&gate).unwrap();
        place.shelf().wear(Theme::Light).unwrap();
        assert!(place.shelf().trusts(&gate) && !place.shelf().trusts(Path::new("letter")));
        assert_eq!(place.shelf().theme(), Theme::Light);
    }

    #[test]
    fn a_broken_file_starts_an_empty_shelf() {
        let place = Place::new("broken");
        fs::create_dir_all(place.0.join("data")).unwrap();
        fs::write(place.0.join("data/desk.json"), "{ \"movies\": 3").unwrap();
        assert_eq!(titles(&place.shelf()), Vec::<String>::new());
    }
}
