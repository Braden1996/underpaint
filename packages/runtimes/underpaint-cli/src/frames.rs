//! A folder for each key frame, with everything that an image model needs.

use std::fs;
use std::io;
use std::path::Path;

use block_in_draw::{Detail, frame, hint};
use block_in_motion::Stage;
use block_in_schema::Scene;
use rayon::prelude::*;
use underpaint_pack::{IMAGES, Image, Like, PLAN, Turn, VIDEOS, lively, order, paint};

use crate::Fault;
use crate::beside::at;
use crate::film::camera;
use crate::gate::{Folder, folders};
use crate::next;
use crate::pack::copy;
use crate::print::{DRAWN, drawn, keep, says};
use crate::uploads::REQUEST;

/// Lies beside a request instead of the plan when the scene does not say what a body does.
pub(crate) const UNSAID: &str = "unsaid.txt";

/// Which frames, for whom, and whether people are soft in the plan.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Options {
    /// Seconds of the film. None is what `keys` finds worth a picture.
    pub at: Vec<f32>,
    pub model: Image,
    /// Nothing here lets the moment decide.
    pub soft: Option<bool>,
}

impl Options {
    /// From the words after the folder: `--at 0.3,5 --model nano_banana_3 --plan soft`.
    pub(crate) fn read(words: &[&str]) -> Result<Self, Fault> {
        let [model, ..] = IMAGES;
        let mut options = Self { at: Vec::new(), model, soft: None };
        for pair in words.chunks(2) {
            match pair {
                ["--at", all] => options.at = seconds("--at", all)?,
                ["--model", name] => options.model = Image::named(name)?,
                ["--plan", "soft"] => options.soft = Some(true),
                ["--plan", "sharp"] => options.soft = Some(false),
                _ => {
                    let words = pair.join(" ");
                    return Err(format!("I do not know \"{words}\": --at, --model or --plan soft | sharp").into());
                }
            }
        }
        Ok(options)
    }
}

/// Seconds of the film from the words after `name`: "0.3,5".
pub(crate) fn seconds(name: &str, all: &str) -> Result<Vec<f32>, Fault> {
    let seconds: Result<Vec<f32>, _> = all.split(',').map(|one| one.trim().parse()).collect();
    Ok(seconds.map_err(|error| format!("{name} takes seconds of the film, not \"{all}\": {error}"))?)
}

/// Writes the requests of the scene at `path` to the folder `to`. Without seconds these are the frames whose turn it is.
pub(crate) fn frames(
    scene: &Scene,
    path: &str,
    to: &str,
    options: &Options,
    out: &mut impl io::Write,
) -> Result<bool, Fault> {
    crate::gate::pass(scene, path)?;
    let mut wanted = options.at.clone();
    if wanted.is_empty() {
        let keys = underpaint_desk::keys(&Stage::new(scene));
        wanted = keys.iter().filter(|key| key.paint).map(|key| key.film).collect();
    }
    if wanted.is_empty() {
        writeln!(out, "`keys` finds no frame that is worth a picture. Name one with --at")?;
        return Ok(true);
    }
    let to = Path::new(to);
    let there = folders(to).unwrap_or_default();
    let turns = order(scene, &seconds_of(&there, &wanted, &[]));
    let written: Result<Vec<Written>, Fault> = turns
        .par_iter()
        .filter(|turn| wanted.iter().any(|second| (second - turn.second).abs() < NEAR))
        .map(|turn| write(scene, path, to, turn, &there, options))
        .collect();
    let mut good = true;
    for one in written? {
        out.write_all(one.said.as_bytes())?;
        good &= one.ready;
    }
    if !good {
        writeln!(out, "\nnot ready to be painted: say what the bodies do, and run this again")?;
    }
    Ok(good)
}

/// How near a second is to a frame that is there when both mean the same moment.
pub(crate) const NEAR: f32 = 0.3;

/// The seconds of the frames that are there, and of those that are wanted besides. Two takes join at the seconds in `joins`, and
/// a frame beside such a second is no help.
pub(crate) fn seconds_of(there: &[Folder], wanted: &[f32], joins: &[f32]) -> Vec<f32> {
    let mut all: Vec<f32> = there.iter().map(|one| one.time).collect();
    all.extend(joins.iter().filter(|join| there.iter().all(|one| (one.time - *join).abs() >= 0.02)));
    let new = wanted.iter().filter(|second| all.iter().all(|one| (one - *second).abs() >= NEAR));
    let new: Vec<f32> = new.copied().collect();
    all.extend(new);
    all.sort_by(f32::total_cmp);
    all
}

/// One request that lies in its folder, what is to be said about it, and whether it can be sent.
pub(crate) struct Written {
    pub said: String,
    pub ready: bool,
}

/// The name of the folder for a frame.
fn folder(scene: &Scene, second: f32) -> Result<String, Fault> {
    Ok(format!("{second:.2}-{}", scene.shots[at(scene, second)?.0].id))
}

/// Writes one request. The frames that it waits for are named by the place where they will lie, so that nothing has to be written
/// again when they are painted.
pub(crate) fn write(
    scene: &Scene,
    path: &str,
    to: &Path,
    turn: &Turn,
    there: &[Folder],
    options: &Options,
) -> Result<Written, Fault> {
    let film = turn.second;
    let (index, time) = at(scene, film)?;
    let shot = &scene.shots[index];
    let soft = options.soft.unwrap_or_else(|| lively(scene, time));
    let like = turn.after.iter().map(|after| {
        let painted = there.iter().find(|one| (one.time - after.second).abs() < 0.006);
        let painted = painted.and_then(|one| one.painted.as_ref()?.file_name());
        let name = painted.map_or_else(|| "painted.png".into(), |name| name.to_string_lossy());
        Ok(Like { things: after.things.clone(), file: format!("../{}/{name}", folder(scene, after.second)?) })
    });
    let like = like.collect::<Result<Vec<Like>, Fault>>()?;
    let mut request = paint(scene, shot, time, &options.model, soft, &like).map_err(|refused| refused.join("\n"))?;
    let into = to.join(folder(scene, film)?);
    fs::create_dir_all(&into)?;
    let [width, height] = scene.picture.map(usize::from);
    let stage = Stage::new(scene);
    let (moment, view) = (stage.filmed(shot, time), camera(&stage, shot, time)?);
    let mark = into.join(DRAWN);
    let now = format!("{} {soft}", drawn(scene)?);
    if !into.join(PLAN).is_file() || !says(&mark, &now) {
        let plan = if soft {
            hint(&stage, &moment, &view, width, height)
        } else {
            frame(scene, &moment, &view, width, height, Detail::Edges)
        };
        keep(&into.join(PLAN), &plan.png()?)?;
        fs::write(mark, now + "\n")?;
    }
    let others = like.iter().filter(|one| request.medias.iter().any(|media| media.file == one.file)).count();
    let own = request.medias.len() - others;
    copy(request.medias[..own].iter_mut().skip(1), path, &into, 2)?;
    keep(&into.join("prompt.txt"), request.prompt.as_bytes())?;
    keep(&into.join(REQUEST), (serde_json::to_string_pretty(&request)? + "\n").as_bytes())?;
    // `next` lets nobody pay for a request without the first of these.
    let (ready, unsaid) = (into.join(next::PLAN), into.join(UNSAID));
    for old in [&ready, &unsaid].into_iter().filter(|old| old.exists()) {
        fs::remove_file(old)?;
    }
    next::packed(scene, if request.unsaid.is_empty() { &ready } else { &unsaid })?;

    let count = request.prompt.split_whitespace().count();
    let (kind, images) = (if soft { "soft" } else { "sharp" }, request.medias.len());
    let mut said = vec![format!("{}: {count} words, {images} pictures, people {kind} in the plan", into.display())];
    said.extend(
        turn.after
            .iter()
            .map(|after| format!("  waits for the frame at {:.2} s, for {}", after.second, after.things.join(" and "))),
    );
    said.extend(request.left_out.iter().map(|gone| format!("  left out: \"{gone}\". Blur belongs in the guide film")));
    said.extend(request.unsaid.iter().map(|one| format!("  before you pay: {one}")));
    if count > options.model.words {
        said.push(format!("  more than {} words: shorten the looks", options.model.words));
    }
    Ok(Written { said: said.join("\n") + "\n", ready: request.unsaid.is_empty() })
}

/// Every model, with its limits and what it is known for.
pub(crate) fn models(out: &mut impl io::Write) -> io::Result<()> {
    let habits = |habits: &[underpaint_pack::Habit], out: &mut dyn io::Write| {
        habits.iter().try_for_each(|habit| {
            let from = match habit.tries {
                0 => "others say so".to_owned(),
                1 => "seen once, so a guess".to_owned(),
                tries => format!("seen {tries} times"),
            };
            writeln!(out, "    {} ({from})", habit.says)
        })
    };
    writeln!(out, "for `prompt` and `pack`:")?;
    for model in VIDEOS {
        let [least, most] = model.seconds;
        writeln!(
            out,
            "  {:<16}{least} to {most} s, {} words, {} pictures, first at {}",
            model.id, model.words, model.images, model.first
        )?;
        habits(model.habits, out)?;
    }
    writeln!(out, "for `frames`:")?;
    for model in IMAGES {
        writeln!(out, "  {:<16}{} words, {} pictures, {}", model.id, model.words, model.images, model.size)?;
        habits(model.habits, out)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Options;

    #[test]
    fn the_moments_the_model_and_the_plan_can_be_named() {
        let asked = Options::read(&["--at", "0.3, 5", "--model", "Seedream 5.5", "--plan", "sharp"]).unwrap();
        assert_eq!(
            (asked.at.as_slice(), asked.model.id, asked.soft),
            ([0.3, 5.0].as_slice(), "seedream_5_5", Some(false))
        );
        for wrong in [["--at", "soon"], ["--model", "seedance_2_6"], ["--plan", "grey"]] {
            assert!(Options::read(&wrong).unwrap_err().to_string().contains(wrong[1]), "{wrong:?}");
        }
    }
}
