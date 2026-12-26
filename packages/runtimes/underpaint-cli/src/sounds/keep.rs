//! What a movie takes: the files in `sounds/`, the list in `sounds.json`, and the credits.

use std::io;
use std::path::Path;
use std::{ffi::OsStr, fs};

use block_in_schema::Scene;
use sha2::{Digest as _, Sha256};
use underpaint_sounds::{Book, Found, Kept, Measured, Wrong};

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
        lay(movie, one, &file, measured, out)?;
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    let sign = |half: u8| char::from_digit(u32::from(half), 16).unwrap_or('0');
    bytes.iter().flat_map(|byte| [sign(byte >> 4), sign(byte & 15)]).collect()
}

/// Copies a file into the movie and writes down where it is from. The list is written last, so it never names a file that is not there.
pub(super) fn lay(
    movie: &Path,
    one: Found,
    file: &Path,
    measured: Measured,
    out: &mut impl io::Write,
) -> Result<(), Fault> {
    let mut book = book(movie)?.unwrap_or_default();
    if let Some(why) = one.licence.terms.forbids(book.film) {
        return Err(format!("this film may not use {}. Its licence is {}: {why}", one.id, one.licence.name).into());
    }
    let bytes = fs::read(file).map_err(|error| format!("{}: {error}", file.display()))?;
    let sha256 = hex(&Sha256::digest(&bytes));
    if let Some(same) = book.same(&sha256).filter(|same| movie.join(&same.file).is_file()) {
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
pub(crate) fn wrong(movie: &Path, scenes: &[Scene]) -> Result<Vec<Wrong>, Fault> {
    let book: Option<Book> = read(&movie.join(BOOK))?;
    Ok(book.map_or_else(Vec::new, |book| book.wrong(played(scenes))))
}

/// The same for one scene. Sounds of the movie that it does not play are not its fault.
pub(crate) fn check(scene: &Scene, path: &str, out: &mut impl io::Write) -> Result<bool, Fault> {
    let scenes = std::slice::from_ref(scene);
    let mut wrong = wrong(&folder(path), scenes)?;
    let played: Vec<&str> = played(scenes).map(|file| file.trim_start_matches("./")).collect();
    wrong.retain(|one| played.contains(&one.file.as_str()));
    tell(&wrong, out)?;
    Ok(wrong.is_empty())
}

fn played(scenes: &[Scene]) -> impl Iterator<Item = &str> {
    scenes.iter().flat_map(|scene| &scene.sounds).filter_map(|sound| sound.file.as_deref())
}

/// Writes the credits of a movie, and what is wrong. The answer is whether nothing is.
pub(super) fn credits(movie: &Path, out: &mut impl io::Write) -> Result<bool, Fault> {
    let Some(list) = book(movie)? else {
        writeln!(out, "this movie took no sound yet. `underpaint sounds take` does it")?;
        return Ok(true);
    };
    // A folder may hold sounds before it holds scenes.
    let scenes = Movie::open(movie).and_then(|movie| movie.read()).unwrap_or_default();
    let credits = list.credits();
    if credits.is_empty() {
        writeln!(out, "nobody has to be named")?;
    } else {
        writeln!(out, "Sounds and music, cut and mixed for this film:\n")?;
    }
    for line in &credits {
        writeln!(out, "{line}")?;
    }
    let wrong = list.wrong(played(&scenes));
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
    use super::slug;

    #[test]
    fn a_title_becomes_a_file_name() {
        assert_eq!(slug("01-29 Footsteps, Wood, Barefoot.wav"), "01-29-footsteps-wood-barefoot");
        assert_eq!((slug("../../etc"), slug("बारिश")), ("etc".to_owned(), "sound".to_owned()));
        assert!(slug(&"long word ".repeat(20)).len() <= 48);
        assert_eq!(slug(&"x".repeat(200)).len(), 48);
    }
}
