//! Everything that can be made for nothing before anybody pays, in one go: the order of the pictures, their requests, the guide
//! films, their requests, and one list of what to upload. Asked again, it makes only what has changed.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use block_in_lint::guided;
use block_in_motion::Stage;
use block_in_schema::Scene;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use underpaint_pack::{IMAGES, Image, Turn, VIDEOS, Video, order, part, shared, takes};

use crate::Fault;
use crate::frames::{self, seconds_of};
use crate::gate::{self, FRAMES, Folder, belongs, folders};
use crate::measured::{measure, wrong};
use crate::movie::Movie;
use crate::next::{PLAN, work};
use crate::pack::{self, AFTER, Frames};
use crate::print::{DRAWN, fingerprint, keep};
use crate::shelf::Shelf;
use crate::stretch::{self, split};
use crate::uploads;

const PREPARED: &str = "prepared.json";
/// A key frame this near to a join tells the model the same moment twice.
const BESIDE: f32 = 0.5;

/// What was asked for. Whoever asks again without a word gets the same.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Options {
    model: Option<Video>,
    image: Option<Image>,
    guide: Option<String>,
    also: Vec<f32>,
}

impl Options {
    /// From the words at the end: `--model seedance_2_6 --image-model seedream_5_5 --guide plain --at 3.5`.
    pub(crate) fn read(words: &[&str]) -> Result<Self, Fault> {
        let mut options = Self::default();
        for pair in words.chunks(2) {
            match pair {
                ["--model", name] => options.model = Some(Video::named(name)?),
                ["--image-model", name] => options.image = Some(Image::named(name)?),
                ["--guide", name] => {
                    crate::guide(name)?;
                    options.guide = Some((*name).to_owned());
                }
                ["--at", all] => options.also = frames::seconds("--at", all)?,
                _ => {
                    let words = pair.join(" ");
                    return Err(format!("I do not know \"{words}\": --model, --image-model, --guide or --at").into());
                }
            }
        }
        Ok(options)
    }
}

/// How one scene is to be made: which frames get a picture, which takes it is filmed in, and with what.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Prepared {
    pub plan: String,
    pub model: String,
    pub image: String,
    pub guide: String,
    /// Seconds of the film that somebody wants a picture of, besides those that `keys` finds.
    also: Vec<f32>,
    /// Seconds of the film. Those at which two takes join are among them.
    pub frames: Vec<f32>,
    joins: Vec<f32>,
    pub takes: Vec<[f32; 2]>,
}

impl Prepared {
    /// What was worked out before, for this plan or for another one.
    pub(crate) fn read(to: &Path) -> Option<Self> {
        serde_json::from_slice(&fs::read(to.join(PREPARED)).ok()?).ok()
    }

    /// Works it out, or takes what was worked out before for the same plan and the same wishes.
    pub(crate) fn make(scene: &Scene, to: &Path, how: &Options) -> Result<Self, Fault> {
        let old = Self::read(to);
        let ([video, ..], [image, ..]) = (VIDEOS, IMAGES);
        let plan = fingerprint(scene)?;
        let mut asked = old.clone().unwrap_or_else(|| Self {
            plan: String::new(),
            model: video.id.to_owned(),
            image: image.id.to_owned(),
            guide: "plain".to_owned(),
            also: Vec::new(),
            frames: Vec::new(),
            joins: Vec::new(),
            takes: Vec::new(),
        });
        asked.model = how.model.map_or(asked.model, |model| model.id.to_owned());
        asked.image = how.image.map_or(asked.image, |model| model.id.to_owned());
        asked.guide = how.guide.clone().unwrap_or(asked.guide);
        if !how.also.is_empty() {
            asked.also.clone_from(&how.also);
        }
        // To find the moments takes seconds, and nothing else about them has changed.
        if old.is_some_and(|old| old.plan == plan && old == asked) {
            return Ok(asked);
        }
        asked.plan = plan;
        let model = Video::named(&asked.model)?;
        let (keys, takes) = rayon::join(
            || underpaint_desk::keys(&Stage::new(scene)),
            || takes(&guided(scene), crate::guide(&asked.guide).unwrap_or_default(), &model),
        );
        let joins = shared(scene, &takes);
        let keys = keys.iter().filter(|key| key.paint).map(|key| key.film).chain(asked.also.iter().copied());
        let mut all: Vec<f32> = keys
            .filter(|second| joins.iter().all(|join| (join - second).abs() >= BESIDE))
            .chain(joins.iter().copied())
            .collect();
        all.sort_by(f32::total_cmp);
        (asked.frames, asked.joins, asked.takes) = (all, joins, takes);
        Ok(asked)
    }

    pub(crate) fn video(&self) -> Result<Video, Fault> {
        Ok(Video::named(&self.model)?)
    }

    /// Every frame of the scene, and what it waits for.
    pub(crate) fn turns(&self, scene: &Scene, there: &[Folder]) -> Vec<Turn> {
        order(scene, &seconds_of(there, &self.frames, &self.joins))
    }

    /// The folder of one take: its own when there are several.
    pub(crate) fn folder(&self, to: &Path, take: [f32; 2]) -> PathBuf {
        if self.takes.len() == 1 { to.to_owned() } else { to.join(stretch::name(take)) }
    }

    /// The path of one take, as every command takes it.
    pub(crate) fn path(&self, path: &str, take: [f32; 2]) -> String {
        if self.takes.len() == 1 { path.to_owned() } else { stretch::join(path, take) }
    }

    /// The scene of one take.
    pub(crate) fn scene(&self, scene: &Scene, take: [f32; 2]) -> Scene {
        if self.takes.len() == 1 { scene.clone() } else { part(scene, take) }
    }

    /// What a pack has to say about itself to be the one for this take: the plan, the model, the guide and every key frame.
    pub(crate) fn mark(&self, scene: &Scene, frames: &[(f32, String)]) -> Result<String, Fault> {
        let frames: Vec<String> = frames.iter().map(|(second, file)| format!("{second:.2} {file}\n")).collect();
        Ok(format!("{}\n{} {}\n{}", fingerprint(scene)?, self.model, self.guide, frames.concat()))
    }

    /// The key frames of one take, by their seconds in it and their way from its pack.
    pub(crate) fn linked(&self, scene: &Scene, take: [f32; 2], there: &[Folder]) -> Vec<(f32, String)> {
        let up = if self.takes.len() == 1 { "..".to_owned() } else { "../..".to_owned() };
        let own = there.iter().filter(|one| belongs(one.time, take, scene));
        own.map(|one| {
            let folder = one.path.file_name().unwrap_or_default().to_string_lossy();
            let name = one.painted.as_ref().and_then(|painted| painted.file_name());
            let name = name.map_or_else(|| "painted.png".into(), |name| name.to_string_lossy());
            (one.time - take[0], format!("{up}/{FRAMES}/{folder}/{name}"))
        })
        .collect()
    }
}

/// Prepares one scene, or every scene in a folder. The answer is whether nothing is left to be said in the scenes.
pub(crate) fn prepare(path: &str, how: &Options, out: &mut impl io::Write) -> Result<bool, Fault> {
    let mut good = true;
    for (path, scene) in scenes(path)? {
        let open = gate::open(&scene);
        if let Some(first) = open.first() {
            writeln!(out, "{path}: nothing was made. {} at {:.1} s: {}", first.who, first.at, first.message)?;
            writeln!(out, "  settle what `underpaint check {path}` finds first")?;
            good = false;
            continue;
        }
        good &= one(&scene, &path, how, out)?;
    }
    let work = uploads::work(path);
    uploads::tell(&uploads::settle(&work)?, &work, out)?;
    Ok(good)
}

/// Every scene at a path, with its own path. A stretch stands for its scene.
pub(crate) fn scenes(path: &str) -> Result<Vec<(String, Scene)>, Fault> {
    let (path, _) = split(path);
    let file = Path::new(path);
    if file.is_file() {
        return Ok(vec![(path.to_owned(), crate::read(path)?)]);
    }
    if Shelf::new(file).and_then(|shelf| shelf.scenes()).map_or(true, |scenes| scenes.is_empty()) {
        return Ok(Vec::new());
    }
    let movie = Movie::open(file)?;
    let paths = movie.scenes.iter().map(|name| file.join(name).to_string_lossy().into_owned());
    Ok(paths.zip(movie.read()?).collect())
}

fn one(scene: &Scene, path: &str, how: &Options, out: &mut impl io::Write) -> Result<bool, Fault> {
    let to = work(path);
    fs::create_dir_all(&to)?;
    let plan = Prepared::make(scene, &to, how)?;
    keep(&to.join(PREPARED), (serde_json::to_string_pretty(&plan)? + "\n").as_bytes())?;
    let into = to.join(FRAMES);
    sweep(&into, &plan)?;

    let there = folders(&into).unwrap_or_default();
    let paint = frames::Options { at: Vec::new(), model: Image::named(&plan.image)?, soft: None };
    let turns = plan.turns(scene, &there);
    let is_painted = |second: f32| there.iter().any(|one| one.painted.is_some() && (one.time - second).abs() < 0.006);
    let open: Vec<&Turn> = turns.iter().filter(|turn| !is_painted(turn.second)).collect();
    let mut good = true;
    let mut request = |turns: &[&Turn], there: &[Folder], out: &mut dyn io::Write| -> Result<(), Fault> {
        let written: Result<Vec<_>, Fault> =
            turns.par_iter().map(|turn| frames::write(scene, path, &into, turn, there, &paint)).collect();
        for one in written? {
            out.write_all(one.said.as_bytes())?;
            good &= one.ready;
        }
        Ok(())
    };
    request(&open, &there, out)?;
    let there = folders(&into).unwrap_or_default();
    measure(scene, &there, out)?;
    // Whoever paints a picture again needs the request of today, not the one that the picture came from.
    let again = again(scene, &there)?;
    let again: Vec<&Turn> =
        turns.iter().filter(|turn| again.iter().any(|second| (second - turn.second).abs() < 0.006)).collect();
    request(&again, &there, out)?;

    let options = pack::Options { guide: crate::guide(&plan.guide)?, model: plan.video()?, ..pack::Options::new() };
    for take in &plan.takes {
        let own = plan.scene(scene, *take);
        let pack = plan.folder(&to, *take).join("pack");
        // Somebody has packed this take by hand, to go on from another one.
        if repaired(&pack, &own)? {
            continue;
        }
        let frames = plan.linked(scene, *take, &there);
        fs::create_dir_all(&pack)?;
        pack::write(&own, &plan.path(path, *take), &pack, &options, Frames::Linked(&frames), out)?;
        keep(&pack.join(PLAN), plan.mark(&own, &frames)?.as_bytes())?;
    }
    let first = open.iter().filter(|turn| turn.after.is_empty()).count();
    let seconds: f32 = plan.takes.iter().map(|[from, to]| to - from).sum();
    writeln!(
        out,
        "{path}: {} pictures to paint, {first} of them at once and the others after them, and {} takes of {seconds} s in all, at \
         once when their pictures are good. Ask for one price for everything, and for one yes",
        open.len(),
        plan.takes.len(),
    )?;
    Ok(good)
}

/// The seconds of the painted frames that are not as planned, and that nobody took as they are.
fn again(scene: &Scene, there: &[Folder]) -> Result<Vec<f32>, Fault> {
    let long: f32 = scene.shots.iter().map(|shot| shot.seconds).sum();
    let mut again = Vec::new();
    for one in there.iter().filter(|one| one.painted.is_some() && !one.accepted && one.time < long) {
        if !wrong(one)?.is_empty() {
            again.push(one.time);
        }
    }
    Ok(again)
}

/// Whether a pack goes on from a finished take, and still fits the scene.
pub(crate) fn repaired(pack: &Path, scene: &Scene) -> Result<bool, Fault> {
    let Ok(text) = fs::read_to_string(pack.join(PLAN)) else { return Ok(false) };
    let mut lines = text.lines();
    Ok(lines.next() == Some(fingerprint(scene)?.as_str()) && lines.any(|line| line.starts_with(AFTER)))
}

/// Takes away the requests of moments that the plan no longer has. Nothing goes that a person or a model has made.
fn sweep(into: &Path, plan: &Prepared) -> Result<(), Fault> {
    for one in folders(into).unwrap_or_default() {
        let wanted = plan.frames.iter().any(|second| (second - one.time).abs() < 0.006);
        let ours = |file: &PathBuf| {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            matches!(&*name, "plan.png" | "prompt.txt" | uploads::REQUEST | PLAN | DRAWN | frames::UNSAID)
                || name.starts_with("image-")
        };
        if one.painted.is_none() && !wanted && gate::files(&one.path)?.iter().all(ours) {
            fs::remove_dir_all(&one.path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use block_in_schema::{Scene, from_json};

    use super::{Options, Prepared, one, sweep};
    use crate::gate::folders;

    /// One shot that is longer than any take.
    fn long() -> Scene {
        let mut scene = from_json(&fs::read("../../../examples/letter.scene.json").unwrap()).unwrap();
        scene.shots.truncate(1);
        scene.shots[0].seconds = 36.0;
        scene
    }

    #[test]
    fn a_picture_that_is_no_longer_as_planned_gets_the_request_of_today() {
        let mut scene = from_json(&fs::read("../../../examples/letter.scene.json").unwrap()).unwrap();
        let home = std::env::temp_dir().join(format!("underpaint-again-{}", std::process::id()));
        fs::create_dir_all(&home).unwrap();
        let path = home.join("letter.scene.json").to_string_lossy().into_owned();
        let how = Options::default();
        one(&scene, &path, &how, &mut Vec::new()).unwrap();
        let into = super::work(&path).join(super::FRAMES);
        let first = folders(&into).unwrap().remove(0);
        // Grey, with nobody in it.
        let [width, height] = [320_usize, 180];
        let grey = block_in_draw::Picture { width, height, rgb: vec![90; width * height * 3] };
        fs::write(first.path.join("painted.png"), grey.png().unwrap()).unwrap();
        for shot in &mut scene.shots {
            shot.lens = 85.0;
        }
        one(&scene, &path, &how, &mut Vec::new()).unwrap();
        let mark = fs::read_to_string(first.path.join(super::PLAN)).unwrap();
        assert_eq!(mark.trim(), crate::print::fingerprint(&scene).unwrap());
        assert!(first.path.join("painted.png").is_file());
        fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn two_takes_of_one_shot_share_a_frame() {
        let scene = long();
        let plan = Prepared::make(&scene, std::path::Path::new("nowhere"), &Options::default()).unwrap();
        assert!(plan.takes.len() > 1, "{plan:?}");
        let into = std::env::temp_dir().join(format!("underpaint-shared-{}", std::process::id()));
        for second in &plan.frames {
            fs::create_dir_all(into.join(format!("{second:.2}-enters"))).unwrap();
        }
        let there = folders(&into).unwrap();
        for pair in plan.takes.windows(2) {
            let ([from, join], [_, to]) = (pair[0], pair[1]);
            let (before, after) = (plan.linked(&scene, [from, join], &there), plan.linked(&scene, [join, to], &there));
            let (last, first) = (before.last().unwrap(), after.first().unwrap());
            assert_eq!((last.0, first.0), (join - from, 0.0), "{before:?} {after:?}");
            assert_eq!(last.1, first.1);
        }
        // What nobody has made anything of goes when its moment is gone, and a picture stays.
        for gone in ["0.77-enters", "0.88-enters"] {
            fs::create_dir_all(into.join(gone)).unwrap();
            fs::write(into.join(gone).join("prompt.txt"), "x").unwrap();
        }
        fs::write(into.join("0.88-enters/painted.png"), "x").unwrap();
        sweep(&into, &plan).unwrap();
        assert!(!into.join("0.77-enters").exists() && into.join("0.88-enters").exists());
        assert_eq!(folders(&into).unwrap().len(), plan.frames.len() + 1);
        fs::remove_dir_all(&into).unwrap();
    }
}
