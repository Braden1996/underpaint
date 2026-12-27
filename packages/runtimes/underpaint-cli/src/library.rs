//! `underpaint library`, and `underpaint check` of a whole movie: who and what it shows, and what it still needs.

use std::io;
use std::path::Path;

use block_in_lint::{Finding, Severity};
use block_in_schema::{Kind, Scene, Shows};
use serde::Serialize;
use underpaint_library::{Browsed, Fault as Wrong, Want, browse, faults, references, wants};

use crate::movie::Movie;
use crate::{Fault, Told};

/// Everything that is wrong with a movie, as data.
#[derive(Serialize)]
struct Checked<'a> {
    movie: &'a [Wrong],
    #[serde(skip_serializing_if = "Vec::is_empty")]
    sounds: Vec<underpaint_sounds::Wrong>,
    scenes: Vec<Scenes<'a>>,
}

#[derive(Serialize)]
struct Scenes<'a> {
    scene: &'a str,
    findings: &'a [Finding],
}

/// What the page shows of the library.
#[derive(Serialize)]
pub(crate) struct Page {
    #[serde(flatten)]
    browsed: Browsed,
    faults: Vec<Wrong>,
}

/// The library with what the scenes ask of it. `find` says where the page finds the file of a picture.
pub(crate) fn page(
    movie: &Movie,
    scenes: &[Scene],
    mut find: impl FnMut(&str) -> Result<String, Fault>,
) -> Result<Page, Fault> {
    let mut book = movie.book.clone();
    for picture in references(&mut book).filter(|picture| movie.shelf.picture(&picture.file).is_some()) {
        picture.file = find(&picture.file)?;
    }
    let browsed = browse(&book, &movie.scenes, &wants(&book, &named(movie, scenes)));
    Ok(Page { browsed, faults: wrong(movie, scenes) })
}

/// Checks the movie and every scene of it. Says whether it can be made as it is written.
pub(crate) fn check(path: &str, how: Told, out: &mut impl io::Write) -> Result<bool, Fault> {
    let movie = Movie::open(Path::new(path))?;
    let scenes = movie.read()?;
    let wrong = wrong(&movie, &scenes);
    let sounds = crate::sounds::wrong(movie.shelf.root(), &movie.scenes, &scenes)?;
    let allowed = sounds.is_empty();
    let found: Vec<Vec<Finding>> = scenes.iter().map(crate::suggest::checked).collect();
    if how == Told::Json {
        let scenes = movie.scenes.iter().zip(&found);
        let scenes = scenes.map(|(scene, findings)| Scenes { scene, findings }).collect();
        writeln!(out, "{}", serde_json::to_string_pretty(&Checked { movie: &wrong, sounds, scenes })?)?;
    } else {
        for (name, found) in movie.scenes.iter().zip(&found) {
            writeln!(out, "{name}")?;
            crate::report(found, how, out)?;
        }
        writeln!(out, "\n{}", movie.title)?;
        report(&wrong, out)?;
        crate::sounds::tell(&sounds, out)?;
        if !movie.book.library.is_empty() {
            let all = wants(&movie.book, &named(&movie, &scenes));
            let open = all.iter().filter(|want| !want.missing.is_empty()).count();
            writeln!(
                out,
                "{open} of {} in the library or the scenes need a picture: `underpaint library {path}`",
                all.len()
            )?;
        }
    }
    let errors = found.iter().flatten().any(|finding| finding.severity == Severity::Error);
    Ok(allowed && !errors && !wrong.iter().any(|fault| fault.rule.stops()))
}

/// Everybody and everything that the camera sees, with the pictures that are missing.
pub(crate) fn list(path: &str, json: bool, out: &mut impl io::Write) -> Result<(), Fault> {
    let movie = Movie::open(Path::new(path))?;
    let scenes = movie.read()?;
    let all = wants(&movie.book, &named(&movie, &scenes));
    if json {
        writeln!(out, "{}", serde_json::to_string_pretty(&all)?)?;
        return Ok(());
    }
    for want in &all {
        writeln!(out, "{}", line(want))?;
    }
    let missing: usize = all.iter().map(|want| want.missing.len()).sum();
    let silent = all.iter().filter(|want| !want.described).count();
    writeln!(out, "\n{} in the movie. {missing} pictures missing, {silent} without a description", all.len())?;
    Ok(())
}

fn wrong(movie: &Movie, scenes: &[Scene]) -> Vec<Wrong> {
    faults(&movie.book, &named(movie, scenes), |file| movie.shelf.picture(file).is_some())
}

fn named<'a>(movie: &'a Movie, scenes: &'a [Scene]) -> Vec<(&'a str, &'a Scene)> {
    movie.scenes.iter().map(String::as_str).zip(scenes).collect()
}

fn report(wrong: &[Wrong], out: &mut impl io::Write) -> io::Result<()> {
    for fault in wrong {
        let mark = if fault.rule.stops() { "error" } else { "warning" };
        writeln!(out, "{mark:<8}{:<18}{}", fault.rule.name(), fault.who)?;
        writeln!(out, "        {}", fault.message)?;
        writeln!(out, "        fix: {}\n", fault.fix)?;
    }
    let errors = wrong.iter().filter(|fault| fault.rule.stops()).count();
    writeln!(out, "{errors} errors, {} warnings about the movie", wrong.len() - errors)
}

/// "character  ada/shop         12.5 s  needs face, whole. No description".
fn line(want: &Want) -> String {
    let kind = match want.kind {
        Kind::Character => "character",
        Kind::Extras => "extras",
        Kind::Prop => "prop",
        Kind::Set => "set",
    };
    let missing: Vec<&str> = want.missing.iter().copied().map(shows).collect();
    let needs =
        if missing.is_empty() { "has its pictures".to_owned() } else { format!("needs {}", missing.join(", ")) };
    let silent = if want.described { "" } else { ". No description" };
    let known = if want.known { "" } else { ". Not in the library" };
    format!("{kind:<11}{:<28}{:>6.1} s  {needs}{silent}{known}", want.of, want.seconds)
}

const fn shows(shows: Shows) -> &'static str {
    match shows {
        Shows::Face => "face",
        Shows::Whole => "whole",
        Shows::Back => "back",
        Shows::Detail => "detail",
        Shows::Place => "place",
        Shows::Sky => "sky",
        Shows::Frame => "frame",
    }
}
