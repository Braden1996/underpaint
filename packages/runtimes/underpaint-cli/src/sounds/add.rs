//! Sounds that a person brings: a single file for a movie, or a whole folder for every search.

use std::ffi::OsStr;
use std::io::{self, Read as _};
use std::path::Path;
use std::time::Duration;
use std::{fs, iter};

use underpaint_sounds::sources::shelf::{HEAD, KINDS, Shelf, found, wav};
use underpaint_sounds::{Found, Kind, Licence, Terms};

use super::store::Store;
use super::{keep, listen};
use crate::Fault;

/// How deep folders on a shelf may lie in each other.
const DEEP: usize = 12;

/// What a person says about their files.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Options {
    licence: Option<Licence>,
    author: Option<String>,
    title: Option<String>,
    page: Option<String>,
}

impl Options {
    pub(super) fn read(words: &[&str]) -> Result<Self, Fault> {
        let mut options = Self::default();
        for pair in words.chunks(2) {
            match pair {
                ["--licence" | "--license", said] => options.licence = Licence::said(said),
                ["--author", name] => options.author = Some((*name).to_owned()),
                ["--title", title] => options.title = Some((*title).to_owned()),
                ["--page", page] => options.page = Some((*page).to_owned()),
                _ => {
                    let pair = pair.join(" ");
                    return Err(format!("I do not know \"{pair}\": --licence, --author, --title or --page").into());
                }
            }
        }
        Ok(options)
    }

    /// The licence, and whose it is. Nobody can be thanked who is not named.
    fn known(&self) -> Result<(Licence, String), Fault> {
        let licence = self.licence.clone().ok_or(
            "say what licence it has: --licence mine, sonniss, cc0, \"by 4.0\", or how you got it: \"Epidemic Sound\"",
        )?;
        let author = match (&self.author, licence.terms) {
            (Some(author), _) => author.clone(),
            (None, Terms::Own) => "the makers of the film".to_owned(),
            (None, Terms::Sonniss) => "Sonniss".to_owned(),
            (None, terms) if terms.wants_credit() => {
                return Err(format!("{} asks for a name: --author \"...\"", licence.name).into());
            }
            _ => "unknown".to_owned(),
        };
        Ok((licence, author))
    }
}

/// Writes down a file that a person has.
pub(super) fn add(
    store: &Store,
    file: &str,
    movie: &Path,
    how: &Options,
    out: &mut impl io::Write,
) -> Result<(), Fault> {
    keep::book(movie)?;
    let path = Path::new(file);
    // A scene names its files from the folder of the movie, and so does the check.
    let beside = movie.join(file);
    let path = if path.is_file() || !beside.is_file() { path } else { beside.as_path() };
    if !path.is_file() {
        return Err(format!("{file} is not there").into());
    }
    let (licence, author) = how.known()?;
    let name = path.file_stem().and_then(OsStr::to_str).unwrap_or("sound");
    let one = Found {
        id: format!("own:{name}"),
        title: how.title.clone().unwrap_or_else(|| name.to_owned()),
        author,
        source: "your own".to_owned(),
        page: how.page.clone().unwrap_or_default(),
        file: file.to_owned(),
        licence,
        credit: None,
        seconds: None,
        words: String::new(),
        preview: false,
    };
    let measured = listen::measured(path, Kind::Effect).map_err(|error| format!("{file}: {error}"))?;
    // Only the same words about the same file are what is written down now.
    store.remember(&one)?;
    keep::lay(store, movie, one, path, measured, out)
}

/// Puts a folder of recordings on the shelf, or looks through it again.
pub(super) fn shelf(store: &Store, folder: &str, how: &Options, out: &mut impl io::Write) -> Result<(), Fault> {
    let folder = fs::canonicalize(folder).map_err(|error| format!("{folder}: {error}"))?;
    let name = folder.to_str().ok_or("the name of this folder has signs that I cannot write down")?.to_owned();
    let mut all = store.shelves()?;
    let before = all.iter().position(|one| one.folder == name).map(|index| all.remove(index));
    let shelf = match before {
        Some(before) if how.licence.is_none() => before,
        _ => {
            let (licence, author) = how.known()?;
            Shelf { folder: name, licence, author }
        }
    };
    let there = look(&shelf)?;
    if there.is_empty() {
        return Err(format!("no recording is in {}", shelf.folder).into());
    }
    store.keep_answer(&shelf.folder, &serde_json::to_vec(&there)?)?;
    writeln!(out, "{} recordings in {}, {}", there.len(), shelf.folder, shelf.licence.name)?;
    all.push(shelf);
    store.keep_shelves(&all)
}

/// Every recording on every shelf.
pub(super) fn shelves(store: &Store) -> Result<Vec<Found>, Fault> {
    let mut all = Vec::new();
    for shelf in store.shelves()? {
        if let Some(known) = store.answer(&shelf.folder, Duration::MAX) {
            all.extend(serde_json::from_slice::<Vec<Found>>(&known)?);
        } else if Path::new(&shelf.folder).is_dir() {
            // Somebody emptied the cache.
            let there = look(&shelf)?;
            store.keep_answer(&shelf.folder, &serde_json::to_vec(&there)?)?;
            all.extend(there);
        }
    }
    Ok(all)
}

/// Reads the names and the first bytes of everything in a folder and the folders in it.
fn look(shelf: &Shelf) -> Result<Vec<Found>, Fault> {
    let root = Path::new(&shelf.folder);
    let mut folders = vec![(root.to_owned(), 0)];
    let mut all = Vec::new();
    while let Some((folder, deep)) = folders.pop() {
        let entries: Vec<_> = fs::read_dir(&folder)?.collect::<Result<_, _>>()?;
        for entry in entries {
            let (path, kind) = (entry.path(), entry.file_type()?);
            let hidden = entry.file_name().to_string_lossy().starts_with('.');
            if hidden {
                continue;
            }
            // A link could lead round in a circle.
            if kind.is_dir() && deep < DEEP {
                folders.push((path, deep + 1));
            } else if kind.is_file() && sounds(&path) {
                let inside: Vec<_> = path.strip_prefix(root)?.iter().map(OsStr::to_string_lossy).collect();
                let mut head = Vec::new();
                fs::File::open(&path)?.take(HEAD as u64).read_to_end(&mut head)?;
                all.push(found(shelf, &inside.join("/"), &path.to_string_lossy(), &wav(&head)));
            }
        }
    }
    all.sort_by(|one, other| one.id.cmp(&other.id));
    // Two shelves may hold files of the same name.
    let of = crate::print::hash(shelf.folder.as_bytes());
    let short: String = of.chars().take(6).collect();
    iter::zip(&mut all, iter::repeat(short)).for_each(|(one, short)| {
        one.id = one.id.replacen("shelf:", &format!("shelf:{short}/"), 1);
    });
    Ok(all)
}

fn sounds(path: &Path) -> bool {
    path.extension().and_then(OsStr::to_str).is_some_and(|kind| KINDS.contains(&kind.to_lowercase().as_str()))
}
