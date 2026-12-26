//! Painted key frames, held against the plan all at once. The program that finds people takes seconds to start and moments for
//! each picture, so they go to it together, and what it found is kept until the picture or the plan is another one.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use block_in_draw::Picture;
use block_in_schema::Scene;
use rayon::prelude::*;
use serde_json::Value;

use crate::Fault;
use crate::beside::{WIDTH, judged, load, write};
use crate::gate::{ANSWERS, Folder};
use crate::people;
use crate::print::{drawn, says, when};

/// The film that a picture was held against.
const MEASURED: &str = "measured.txt";
const MATCH: &str = "match.json";

/// Whether this picture was held against the film with this number.
pub(crate) fn is_measured(one: &Folder, film: &str) -> bool {
    let mark = one.path.join(MEASURED);
    one.painted.as_deref().is_some_and(|picture| when(&mark) >= when(picture)) && says(&mark, film)
}

/// What is wrong with a picture that was measured, each with its repair.
pub(crate) fn wrong(one: &Folder) -> Result<Vec<[String; 2]>, Fault> {
    let told: Value = serde_json::from_slice(&fs::read(one.path.join(MATCH))?)?;
    let word = |wrong: &Value, name: &str| wrong[name].as_str().unwrap_or_default().to_owned();
    let all = told["wrong"].as_array().into_iter().flatten();
    let mut all: Vec<[String; 2]> = all.map(|wrong| [word(wrong, "message"), word(wrong, "fix")]).collect();
    if one.refused {
        all.push([
            "somebody who does not know the script looked at it, and says that it is not usable".to_owned(),
            format!("read {ANSWERS} there, change the words or the scene for the worst fault, and paint it again"),
        ]);
    }
    Ok(all)
}

/// Holds every painted frame against the plan that was not held against it yet, and writes the same files as `match` into its
/// folder. The answer is whether all of them are as planned.
pub(crate) fn measure(scene: &Scene, all: &[Folder], out: &mut impl io::Write) -> Result<bool, Fault> {
    let film = drawn(scene)?;
    // A frame of a moment that the film no longer has is left alone.
    let long: f32 = scene.shots.iter().map(|shot| shot.seconds).sum();
    let open: Vec<(&Folder, &PathBuf)> = all
        .iter()
        .filter(|one| one.time < long && !is_measured(one, &film))
        .filter_map(|one| Some((one, one.painted.as_ref()?)))
        .collect();
    let made: Result<Vec<Picture>, Fault> =
        open.par_iter().map(|(_, painted)| load(&painted.to_string_lossy(), WIDTH)).collect();
    let made = made?;
    // The program takes pictures of one size.
    let mut sizes: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (index, picture) in made.iter().enumerate() {
        sizes.entry(picture.height).or_default().push(index);
    }
    let mut found = vec![Vec::new(); made.len()];
    for some in sizes.into_values() {
        let pictures: Vec<&Picture> = some.iter().map(|index| &made[*index]).collect();
        for (index, people) in some.into_iter().zip(people::find(&pictures)?) {
            found[index] = people;
        }
    }
    let jobs: Vec<_> = open.into_iter().zip(made).zip(found).collect();
    jobs.into_par_iter().try_for_each(|(((one, painted), made), found)| -> Result<(), Fault> {
        let judged = judged(scene, one.time, &made, &found)?;
        write(scene, one.time, &painted.to_string_lossy(), (&judged, made), &one.path)?;
        Ok(fs::write(one.path.join(MEASURED), format!("{film}\n"))?)
    })?;
    let mut good = true;
    for one in all.iter().filter(|one| one.time < long && one.painted.is_some()) {
        let wrong = wrong(one)?;
        if !wrong.is_empty() {
            tell(one, &wrong, out)?;
            good &= one.accepted;
        }
    }
    Ok(good)
}

/// What is wrong with one picture, and that somebody takes it all the same.
pub(crate) fn tell(one: &Folder, wrong: &[[String; 2]], out: &mut impl io::Write) -> io::Result<()> {
    let taken = if one.accepted { "taken as it is, with" } else { "not as planned" };
    writeln!(out, "{}: {taken}", one.path.display())?;
    for [message, fix] in wrong {
        writeln!(out, "  {message}\n      fix: {fix}")?;
    }
    Ok(())
}

/// `underpaint match <scene> <folder of key frames>`: all of them.
pub(crate) fn all(scene: &Scene, of: &str, out: &mut impl io::Write) -> Result<bool, Fault> {
    let there = crate::gate::folders(Path::new(of))?;
    let painted = there.iter().filter(|one| one.painted.is_some()).count();
    let good = measure(scene, &there, out)?;
    writeln!(out, "{painted} of {} key frames are painted and measured. Each folder has its match.png", there.len())?;
    Ok(good)
}
