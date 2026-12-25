//! A folder for each key frame, with everything that an image model needs.

use std::fs;
use std::io;
use std::path::Path;

use underpaint_draw::{Detail, frame, hint};
use underpaint_motion::Stage;
use underpaint_pack::{IMAGES, Image, PLAN, VIDEOS, lively, paint};
use underpaint_schema::Scene;

use crate::Fault;
use crate::beside::at;
use crate::film::camera;
use crate::next;
use crate::pack::copy;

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

/// Writes the requests of the scene at `path` to the folder `to`.
pub(crate) fn frames(
    scene: &Scene,
    path: &str,
    to: &str,
    options: &Options,
    out: &mut impl io::Write,
) -> Result<bool, Fault> {
    crate::gate::pass(scene, path)?;
    let mut good = true;
    let stage = Stage::new(scene);
    let mut wanted = options.at.clone();
    if wanted.is_empty() {
        wanted = underpaint_desk::keys(&stage).iter().filter(|key| key.paint).map(|key| key.film).collect();
    }
    if wanted.is_empty() {
        writeln!(out, "`keys` finds no frame that is worth a picture. Name one with --at")?;
        return Ok(true);
    }
    let [width, height] = scene.picture.map(usize::from);
    for film in wanted {
        let (index, time) = at(scene, film)?;
        let shot = &scene.shots[index];
        let soft = options.soft.unwrap_or_else(|| lively(scene, time));
        let mut request = paint(scene, shot, time, &options.model, soft).map_err(|refused| refused.join("\n"))?;
        let into = Path::new(to).join(format!("{film:.2}-{}", shot.id));
        fs::create_dir_all(&into)?;
        let (moment, view) = (stage.filmed(shot, time), camera(&stage, shot, time)?);
        let plan = if soft {
            hint(&stage, &moment, &view, width, height)
        } else {
            frame(scene, &moment, &view, width, height, Detail::Fine)
        };
        fs::write(into.join(PLAN), plan.png()?)?;
        copy(request.medias.iter_mut().skip(1), path, &into, 2)?;
        fs::write(into.join("prompt.txt"), &request.prompt)?;
        fs::write(into.join("request.json"), serde_json::to_string_pretty(&request)? + "\n")?;
        let count = request.prompt.split_whitespace().count();
        let kind = if soft { "soft" } else { "sharp" };
        let images = request.medias.len();
        writeln!(out, "{}: {count} words, {images} pictures, people {kind} in the plan", into.display())?;
        for gone in &request.left_out {
            writeln!(out, "  left out: \"{gone}\". Blur belongs in the guide film")?;
        }
        // `next` lets nobody pay for a request without this.
        let ready = into.join(next::PLAN);
        if request.unsaid.is_empty() {
            next::packed(scene, &into)?;
        } else if ready.exists() {
            fs::remove_file(ready)?;
        }
        for one in &request.unsaid {
            writeln!(out, "  before you pay: {one}")?;
            good = false;
        }
        if count > options.model.words {
            writeln!(out, "  more than {} words: shorten the looks", options.model.words)?;
        }
        writeln!(out, "  when it is painted: underpaint match {path} {film} {}/painted.png {0}", into.display())?;
    }
    if !good {
        writeln!(out, "\nnot ready to be painted: say what the bodies do, and run this again")?;
    }
    Ok(good)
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
