//! `underpaint sounds`: finds free sounds and music, listens to them, and keeps what a movie takes with its credits.

mod add;
mod keep;
mod listen;
pub(crate) mod server;
mod store;
mod web;

use std::io;
use std::path::Path;

use rayon::prelude::*;
use underpaint_sounds::sources::{Source, commons, incompetech, openverse};
use underpaint_sounds::{Found, Kind, Query, best};

pub(crate) use self::keep::{check, tell, wrong};
use self::store::Store;
use crate::Fault;

/// Sounds that one search writes.
const MOST: usize = 20;

/// `underpaint sounds <verb> ...`. The answer is whether nothing is wrong.
pub(crate) fn run(words: &[&str], out: &mut impl io::Write) -> Result<bool, Fault> {
    let store = Store::open()?;
    match words {
        ["find", asked, how @ ..] => find(&store, &wanted(asked, how)?, out)?,
        ["hear", ids @ ..] if !ids.is_empty() => {
            for id in ids {
                let picture = listen::tell(&store, id, out)?;
                writeln!(out, "    picture    {}", picture.display())?;
            }
        }
        ["take", ids @ .., movie] if !ids.is_empty() => keep::take(&store, ids, Path::new(movie), out)?,
        ["add", file, movie, how @ ..] => add::add(&store, file, Path::new(movie), &add::Options::read(how)?, out)?,
        ["shelf", folder, how @ ..] => add::shelf(&store, folder, &add::Options::read(how)?, out)?,
        ["credits", movie] => return keep::credits(Path::new(movie), out),
        ["sources"] => sources(&store, out)?,
        _ => {
            return Err("underpaint sounds find | hear | take | add | shelf | credits | sources. `underpaint help` \
                        says what each wants"
                .into());
        }
    }
    Ok(true)
}

/// What somebody looks for, from the words after it: `--music --longest 5 --movie <folder>`.
fn wanted(asked: &str, how: &[&str]) -> Result<Query, Fault> {
    let mut query = Query { words: asked.trim().to_owned(), ..Query::default() };
    if query.words.is_empty() {
        return Err("say in a few words what is heard: \"wood door creak\"".into());
    }
    let seconds = |text: &str| -> Result<Option<f32>, Fault> {
        let long = text.parse().ok().filter(|long: &f32| long.is_finite() && *long >= 0.0);
        Ok(Some(long.ok_or_else(|| format!("\"{text}\" is no number of seconds"))?))
    };
    let mut how = how.iter();
    while let Some(word) = how.next() {
        let mut next = || how.next().ok_or_else(|| format!("{word} needs a value"));
        match *word {
            "--music" => query.kind = Kind::Music,
            "--shortest" => query.shortest = seconds(next()?)?,
            "--longest" => query.longest = seconds(next()?)?,
            "--movie" => query.film = keep::book(Path::new(next()?))?.unwrap_or_default().film,
            _ => return Err(format!("I do not know \"{word}\": --music, --shortest, --longest or --movie").into()),
        }
    }
    Ok(query)
}

/// What one source found, and what there is to say about it.
type Answer = (Source, Result<(Vec<Found>, Option<String>), Fault>);

/// Asks every source that has such sounds, all at once. One that does not answer is told, and stops nobody.
fn find(store: &Store, query: &Query, out: &mut impl io::Write) -> Result<(), Fault> {
    let asked: Vec<Source> = Source::ALL.into_iter().filter(|source| source.has(query.kind)).collect();
    let answers: Vec<Answer> = asked.into_par_iter().map(|source| (source, ask(store, source, query))).collect();
    let mut found = Vec::new();
    let mut notes = Vec::new();
    for (source, answer) in answers {
        match answer {
            Ok((sounds, note)) => {
                found.extend(sounds);
                notes.extend(note.map(|note| format!("{}: {note}", source.name())));
            }
            Err(error) => notes.push(format!("{} gave no answer: {error}", source.name())),
        }
    }
    let all = best(query, found);
    for one in all.iter().take(MOST) {
        store.remember(one)?;
        writeln!(out, "{}", line(one))?;
    }
    let more = if all.len() > MOST { format!(" of {}", all.len()) } else { String::new() };
    writeln!(out, "\n{}{more} sounds that this film may use. Their words are those of strangers", all.len().min(MOST))?;
    for note in notes {
        writeln!(out, "{note}")?;
    }
    Ok(())
}

fn ask(store: &Store, source: Source, query: &Query) -> Result<(Vec<Found>, Option<String>), Fault> {
    let near = |all: Vec<Found>| all.into_iter().filter(|one| one.fits(&query.words) > 0.0).collect();
    Ok(match source {
        Source::Shelf => (near(add::shelves(store)?), None),
        Source::Incompetech => (near(incompetech::read(&web::catalogue(store, incompetech::CATALOGUE)?)?), None),
        Source::Commons => (web::patient(store, &commons::ask(query), commons::read)?, None),
        Source::Openverse => {
            let (answer, left) = web::search(store, &openverse::ask(query), openverse::LEFT)?;
            let note = left.map(|left| format!("{left} new searches left today. The same words again cost none"));
            (openverse::read(&answer)?, note)
        }
    })
}

fn line(one: &Found) -> String {
    let long = one.seconds.map_or_else(|| "length not told".to_owned(), |seconds| format!("{seconds:.1} s"));
    let small = if one.preview { ", smaller copy" } else { "" };
    let words = if one.words.is_empty() { String::new() } else { format!("\n    {}", one.words) };
    format!(
        "{}\n    {}\n    {long}, {}, by {}, {}{small}{words}",
        one.id, one.title, one.licence.name, one.author, one.source
    )
}

fn sources(store: &Store, out: &mut impl io::Write) -> Result<(), Fault> {
    for source in Source::ALL {
        writeln!(out, "{:<12} {}", source.name(), source.about())?;
    }
    for shelf in store.shelves()? {
        writeln!(out, "    on your shelf: {} ({})", shelf.folder, shelf.licence.name)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use underpaint_sounds::Kind;

    use super::wanted;

    #[test]
    fn somebody_can_say_how_long_and_of_what_kind() {
        let query = wanted("tense strings", &["--music", "--longest", "90"]).unwrap();
        assert_eq!((query.kind, query.longest, query.shortest), (Kind::Music, Some(90.0), None));
        let no: &[&str] = &[];
        for (asked, how) in [(" ", no), ("door", &["--longest"]), ("door", &["--longest", "x"]), ("door", &["--loud"])]
        {
            assert!(wanted(asked, how).is_err(), "{asked} {how:?}");
        }
    }
}
