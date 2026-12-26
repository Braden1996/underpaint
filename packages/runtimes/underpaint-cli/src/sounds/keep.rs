//! What a movie takes: the files in `sounds/`, the list in `sounds.json`, and the credits.

use std::io;
use std::path::Path;
use std::{ffi::OsStr, fs};

use block_in_schema::Scene;
use sha2::{Digest as _, Sha256};
use underpaint_sounds::{Book, Found, Kept, Measured, Played, Wrong};

use super::listen;
use super::store::{Store, pretty, read, write};
use super::web::kind;
use crate::Fault;
use crate::movie::Movie;
use crate::next::folder;

const BOOK: &str = "sounds.json";
const FOLDER: &str = "sounds";
/// Letters of a file name.
const NAME: usize = 48;

/// The list of a movie. One that took nothing has none.
pub(super) fn book(movie: &Path) -> Result<Option<Book>, Fault> {
    if !movie.is_dir() {
        return Err(format!("{} is not the folder of a movie", movie.display()).into());
    }
    read(&movie.join(BOOK))
}

/// "Old Door, creaking!.wav" as "old-door-creaking".
fn slug(title: &str) -> String {
    let title = [".wav", ".mp3", ".ogg", ".flac"].iter().find_map(|end| title.strip_suffix(end)).unwrap_or(title);
    let signs = title.to_lowercase();
    let words = signs.split(|sign: char| !sign.is_ascii_alphanumeric()).filter(|word| !word.is_empty());
    let mut name = String::new();
    for word in words {
        if !name.is_empty() && name.len() + word.len() >= NAME {
            break;
        }
        if !name.is_empty() {
            name.push('-');
        }
        name.extend(word.chars().take(NAME));
    }
    if name.is_empty() { "sound".to_owned() } else { name }
}

/// A file name in the folder that nothing has yet.
fn free(folder: &Path, name: &str, kind: &str) -> String {
    let numbered = (2_u32..).map(|number| format!("{name}-{number}.{kind}"));
    let mut names = std::iter::once(format!("{name}.{kind}")).chain(numbered);
    names.find(|name| !folder.join(name).exists()).unwrap_or_else(|| format!("{name}.{kind}"))
}

/// Takes sounds into a movie.
pub(super) fn take(store: &Store, ids: &[&str], movie: &Path, out: &mut impl io::Write) -> Result<(), Fault> {
    book(movie)?;
    for id in ids {
        let one = store.found(id)?;
        let (file, measured) = listen::heard(store, &one).map_err(|error| format!("{id}: {error}"))?;
        lay(store, movie, one, &file, measured, out)?;
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    let sign = |half: u8| char::from_digit(u32::from(half), 16).unwrap_or('0');
    bytes.iter().flat_map(|byte| [sign(byte >> 4), sign(byte & 15)]).collect()
}

/// The SHA-256 of a file of the movie, when it is there.
fn lies(movie: &Path, file: &str) -> Option<String> {
    fs::read(movie.join(file)).ok().map(|bytes| hex(&Sha256::digest(bytes)))
}

/// Copies a file into the movie and writes down where it is from. The list is written last, so it never names a file that is not there.
pub(super) fn lay(
    store: &Store,
    movie: &Path,
    one: Found,
    file: &Path,
    measured: Measured,
    out: &mut impl io::Write,
) -> Result<(), Fault> {
    book(movie)?;
    // An agent may take several sounds at once. Each has to see what the one before wrote down.
    let _alone = store.alone(movie)?;
    let mut book = book(movie)?.unwrap_or_default();
    if let Some(why) = one.licence.terms.forbids(book.film) {
        return Err(format!("this film may not use {}. Its licence is {}: {why}", one.id, one.licence.name).into());
    }
    let bytes = fs::read(file).map_err(|error| format!("{}: {error}", file.display()))?;
    let sha256 = hex(&Sha256::digest(&bytes));
    if let Some(same) = book.same(&sha256).filter(|same| lies(movie, &same.file).as_ref() == Some(&sha256)) {
        writeln!(out, "{} is the same recording as {}, which this movie has already", one.id, same.file)?;
        return Ok(());
    }
    let shelf = movie.join(FOLDER);
    fs::create_dir_all(&shelf)?;
    let inside = fs::canonicalize(file)?.strip_prefix(fs::canonicalize(movie)?).ok().map(Path::to_owned);
    // A file that lies in the movie already stays where it is.
    let to = if let Some(inside) = inside {
        inside.iter().map(OsStr::to_string_lossy).collect::<Vec<_>>().join("/")
    } else {
        let name = free(&shelf, &slug(&one.title), kind(&file.to_string_lossy()));
        write(&shelf.join(&name), &bytes)?;
        format!("{FOLDER}/{name}")
    };
    let kept = Kept::new(one, to, sha256, measured);
    writeln!(out, "{}  {}", kept.file, kept.licence.name)?;
    writeln!(out, "    in a scene: sound(\"what is heard\", {{ start: ..., file: \"{}\" }})", kept.file)?;
    if kept.preview {
        writeln!(out, "    this is the smaller copy. The whole recording needs an account: {}", kept.page)?;
    }
    book.keep(kept);
    write(&movie.join(BOOK), &pretty(&book)?)
}

/// What keeps a film from being shown because of the sounds that these scenes play. A movie without a list is not asked.
pub(crate) fn wrong(movie: &Path, names: &[String], scenes: &[Scene]) -> Result<Vec<Wrong>, Fault> {
    let book: Option<Book> = read(&movie.join(BOOK))?;
    Ok(book.map_or_else(Vec::new, |book| book.wrong(&played(names, scenes), |file| lies(movie, file))))
}

/// The same for one scene. Sounds of the movie that it does not play are not its fault.
pub(crate) fn check(scene: &Scene, path: &str, out: &mut impl io::Write) -> Result<bool, Fault> {
    let movie = folder(path);
    let Some(mut book) = read::<Book>(&movie.join(BOOK))? else { return Ok(true) };
    let name = Path::new(path).file_name().map_or_else(|| path.into(), OsStr::to_string_lossy).into_owned();
    let played = played(&[name], std::slice::from_ref(scene));
    book.sounds.retain(|one| played.iter().any(|heard| heard.plays(one)));
    let wrong = book.wrong(&played, |file| lies(&movie, file));
    tell(&wrong, out)?;
    Ok(wrong.is_empty())
}

fn played(names: &[String], scenes: &[Scene]) -> Vec<Played> {
    let sounds = names.iter().zip(scenes).flat_map(|(name, scene)| scene.sounds.iter().map(move |sound| (name, sound)));
    sounds
        .filter_map(|(name, sound)| {
            Some(Played::new(name, sound.caption.as_deref(), sound.start, sound.file.as_deref()?))
        })
        .collect()
}

/// Writes the credits of a movie, and what is wrong. The answer is whether nothing is.
pub(super) fn credits(movie: &Path, out: &mut impl io::Write) -> Result<bool, Fault> {
    let Some(list) = book(movie)? else {
        writeln!(out, "this movie took no sound yet. `underpaint sounds take` does it")?;
        return Ok(true);
    };
    // A folder may hold sounds before it holds scenes.
    let scenes = Movie::open(movie).and_then(|movie| Ok((movie.read()?, movie.scenes)));
    let (scenes, names) = scenes.unwrap_or_default();
    let credits = list.credits();
    if credits.is_empty() {
        writeln!(out, "nobody has to be named")?;
    } else {
        writeln!(out, "Sounds and music, cut and mixed for this film:\n")?;
    }
    for line in &credits {
        writeln!(out, "{line}")?;
    }
    let wrong = list.wrong(&played(&names, &scenes), |file| lies(movie, file));
    tell(&wrong, out)?;
    Ok(wrong.is_empty())
}

/// The findings as `underpaint check` writes them.
pub(crate) fn tell(wrong: &[Wrong], out: &mut impl io::Write) -> io::Result<()> {
    for Wrong { file, message, fix } in wrong {
        writeln!(out, "\nerror   sound-licence     {file}\n        {message}\n        fix: {fix}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::{fs, thread};

    use block_in_schema::{Scene, from_json};
    use underpaint_sounds::{Book, Found, Licence, Measured};

    use super::super::store::{Store, read};
    use super::{check, lay, slug, wrong};

    /// A movie of one scene that plays this file 1.5 seconds in.
    fn movie(name: &str, file: &str) -> (PathBuf, Store, Scene) {
        let home = std::env::temp_dir().join(format!("underpaint-{name}-{}", std::process::id()));
        let movie = home.join("movie");
        fs::create_dir_all(&movie).unwrap();
        let store = Store::at(home.join("cache"), &home).unwrap();
        let bytes = fs::read("../../../examples/letter.scene.json").unwrap();
        let mut scene = from_json(&bytes).unwrap();
        scene.sounds =
            serde_json::from_value(serde_json::json!([{ "caption": "door", "start": 1.5, "file": file }])).unwrap();
        (home, store, scene)
    }

    fn found(title: &str) -> Found {
        Found {
            id: format!("test:{title}"),
            title: title.to_owned(),
            author: "Ada".to_owned(),
            source: "test".to_owned(),
            page: String::new(),
            file: String::new(),
            licence: Licence::said("cc0").unwrap(),
            credit: None,
            seconds: None,
            words: String::new(),
            preview: false,
        }
    }

    fn put(store: &Store, home: &Path, title: &str) {
        let file = home.join(format!("{title}.wav"));
        fs::write(&file, title).unwrap();
        lay(store, &home.join("movie"), found(title), &file, Measured::default(), &mut Vec::new()).unwrap();
    }

    /// What the check of the scene says.
    fn said(home: &Path, scene: &Scene) -> String {
        let mut out = Vec::new();
        let path = home.join("movie").join("night.ts");
        let good = check(scene, &path.to_string_lossy(), &mut out).unwrap();
        assert_eq!(good, out.is_empty());
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn a_scene_is_quiet_until_its_recording_is_another_one() {
        // As somebody on Windows writes it.
        let (home, store, scene) = movie("replaced", ".\\sounds\\door.wav");
        assert_eq!(said(&home, &scene), "");
        put(&store, &home, "other");
        assert!(said(&home, &scene).contains("night.ts plays \"door\" at 1.50 s. Nobody wrote down"));
        put(&store, &home, "door");
        assert_eq!(said(&home, &scene), "");
        fs::write(home.join("movie/sounds/door.wav"), "something else").unwrap();
        assert!(said(&home, &scene).contains("night.ts plays \"door\" at 1.50 s. It is not the recording"));
        let all = wrong(&home.join("movie"), &["night.ts".to_owned()], &[scene]).unwrap();
        assert_eq!(all.len(), 1);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn sounds_that_are_taken_at_once_are_all_written_down() {
        let (home, store, _) = movie("at-once", "");
        let titles: Vec<String> = (0..12).map(|index| format!("sound-{index}")).collect();
        thread::scope(|scope| {
            for title in &titles {
                scope.spawn(|| put(&store, &home, title));
            }
        });
        let book: Book = read(&home.join("movie/sounds.json")).unwrap().unwrap();
        assert_eq!(book.sounds.len(), titles.len());
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_title_becomes_a_file_name() {
        assert_eq!(slug("01-29 Footsteps, Wood, Barefoot.wav"), "01-29-footsteps-wood-barefoot");
        assert_eq!((slug("../../etc"), slug("बारिश")), ("etc".to_owned(), "sound".to_owned()));
        assert!(slug(&"long word ".repeat(20)).len() <= 48);
        assert_eq!(slug(&"x".repeat(200)).len(), 48);
    }
}
