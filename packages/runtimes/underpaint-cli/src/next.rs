//! The one thing to do now, worked out from the files that are there. Whoever makes a film with this tool has not made one
//! before, and the order saves the money: the plan is free, a picture is cheap, and a take is not.
//!
//! Everything about the scene `night.ts` lies beside it in `work/night`: `agreed.json`, `frames`, `pack`, and a review for each take.
//! The takes lie in `takes`, where the desk finds them: `takes/night-1.mp4`. A scene that is too full for one take has a folder for
//! each stretch, `work/night/0-5`, with a pack and takes of its own.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use underpaint_lint::Severity;
use underpaint_motion::Stage;
use underpaint_pack::{SEEDANCE_2_5, Video, lively};
use underpaint_schema::{Scene, to_json};

use crate::Fault;
use crate::beside::judge;
use crate::gate::{self, ANSWERS};
use crate::movie::Movie;
use crate::shelf::{Shelf, stem};
use crate::stretch::split;
use crate::takes;

const AGREED: &str = "agreed.json";
/// The plan that a pack was made from.
pub(crate) const PLAN: &str = "plan.txt";

/// One step, for a person or as JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Step {
    pub scene: String,
    /// What to do, in a few words.
    pub what: &'static str,
    pub why: String,
    /// What to run, in this order.
    pub run: Vec<String>,
    /// The skill that says how to do it well.
    pub skill: &'static str,
    /// Whether it costs money. Then a person has to say yes to the price first.
    pub pays: bool,
}

/// Somebody has seen the plan and said yes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Agreed {
    plan: String,
    words: String,
}

pub(crate) fn folder(path: &str) -> PathBuf {
    let folder = Path::new(path).parent().filter(|folder| !folder.as_os_str().is_empty());
    folder.unwrap_or_else(|| Path::new(".")).to_owned()
}

/// "night" of "films/night.scene.json".
pub(crate) fn name(path: &str) -> String {
    stem(&Path::new(path).file_name().unwrap_or_default().to_string_lossy()).to_owned()
}

/// The folder for everything that is made from the scene at `path`.
fn work(path: &str) -> PathBuf {
    folder(path).join("work").join(name(path))
}

/// Another number for another plan. Pictures of people and things may still come after somebody has agreed.
pub(crate) fn fingerprint(scene: &Scene) -> Result<String, Fault> {
    let mut plan = scene.clone();
    (plan.image, plan.sky) = (None, None);
    for person in &mut plan.cast {
        (person.image, person.face) = (None, None);
        person.outfits.iter_mut().for_each(|one| one.image = None);
    }
    plan.scenery.iter_mut().for_each(|one| (one.image, one.sky) = (None, None));
    plan.props.iter_mut().for_each(|prop| prop.image = None);
    plan.shots.iter_mut().for_each(|shot| shot.image = None);
    // FNV-1a: the same on every machine and in every version.
    let hash = to_json(&plan)?
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3));
    Ok(format!("{hash:016x}"))
}

/// Writes down that a person said yes to the plan as it is now.
pub(crate) fn agree(scene: &Scene, path: &str, words: &str, out: &mut impl io::Write) -> Result<(), Fault> {
    let to = work(path);
    fs::create_dir_all(&to)?;
    let agreed = Agreed { plan: fingerprint(scene)?, words: words.to_owned() };
    fs::write(to.join(AGREED), serde_json::to_string_pretty(&agreed)? + "\n")?;
    writeln!(out, "written down for the plan as it is now. When people, cameras or times change, ask again")?;
    Ok(())
}

/// The first step that is open in the scene at `path`. Nothing is left when a take is as planned.
pub(crate) fn next(scene: &Scene, path: &str, model: &Video) -> Result<Option<Step>, Fault> {
    let to = work(path);
    let step = |what: &'static str, skill: &'static str, why: String, run: Vec<String>| Step {
        scene: path.to_owned(),
        what,
        why,
        run,
        skill,
        pays: false,
    };
    let found = gate::open(scene);
    if let Some(first) = found.first() {
        let errors = found.iter().filter(|one| one.severity == Severity::Error).count();
        let what = if errors > 0 {
            "the scene cannot be filmed as it is written"
        } else {
            "a picture or a film of it would be money lost"
        };
        let why = format!("{what}: {} at {:.1} s, {}", first.who, first.at, first.message);
        return Ok(Some(step(
            "settle what `check` finds",
            "fix-findings",
            why,
            vec![format!("underpaint check {path}")],
        )));
    }
    let plan = fingerprint(scene)?;
    let agreed: Option<Agreed> = fs::read(to.join(AGREED)).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok());
    if agreed.as_ref().is_none_or(|agreed| agreed.plan != plan) {
        let why = if agreed.is_some() {
            "the plan has changed since somebody said yes to it"
        } else {
            "nobody has said yes to the plan yet, and it is free to change until then"
        };
        let run = vec![
            format!("underpaint sheet {path} {}", to.join("sheet.png").display()),
            format!("underpaint animatic {path} {}", to.join("animatic.mp4").display()),
            format!("underpaint agree {path} \"what they said\""),
        ];
        return Ok(Some(step("look at the plan, show it, and get a yes", "direct-the-shots", why.to_owned(), run)));
    }
    if let Some(bare) = scene.cast.iter().find(|person| person.image.is_none() && person.face.is_none()) {
        let why = format!("{} has no picture, so every key frame and every take invents another person", bare.id);
        let run = vec![format!("underpaint library {path}")];
        return Ok(Some(Step {
            pays: true,
            ..step("make or find the pictures of the people", "fill-the-library", why, run)
        }));
    }
    if let Some(open) = frames(scene, path, &to, &step)? {
        return Ok(Some(open));
    }
    takes::film(scene, path, &to, model)
}

/// The first thing that is open in the key frames.
fn frames(
    scene: &Scene,
    path: &str,
    to: &Path,
    step: &impl Fn(&'static str, &'static str, String, Vec<String>) -> Step,
) -> Result<Option<Step>, Fault> {
    let keys = underpaint_desk::keys(&Stage::new(scene));
    let wanted = keys.iter().filter(|key| key.paint).map(|key| key.film);
    let into = to.join("frames");
    let there = gate::folders(&into).unwrap_or_default();
    let missing: Vec<f32> = wanted.filter(|time| !there.iter().any(|one| (one.time - time).abs() < 0.3)).collect();
    if !missing.is_empty() && there.is_empty() {
        let hard = if keys.iter().any(|key| lively(scene, key.scene)) {
            ". It also names every body that nobody has told what to do"
        } else {
            ""
        };
        let why = format!("{} moments are worth a picture for the video model{hard}", missing.len());
        let run = vec![format!("underpaint frames {path} {} --model MODEL", into.display())];
        return Ok(Some(step("write the requests for the key frames", "paint-key-frames", why, run)));
    }
    // `frames` writes down the plan only when nothing is left to say about the moment.
    let mut open = there.iter().filter(|one| one.painted.is_none());
    let plan = fingerprint(scene)?;
    let written = |one: &gate::Folder| fs::read_to_string(one.path.join(PLAN)).is_ok_and(|text| text.trim() == plan);
    if let Some(unready) = open.find(|one| !written(one)) {
        let folder = unready.path.display();
        let why = format!(
            "{folder} is from another plan, or `frames` found something that is not said. What it names has to be in the scene \
             first"
        );
        let run = vec![
            format!("underpaint frames {path} {} --at {} --model MODEL", into.display(), unready.time),
            format!("say in the scene what it names, or take {folder} away if this moment is gone"),
        ];
        return Ok(Some(step("write the request for a key frame again", "paint-key-frames", why, run)));
    }
    let bare: Vec<String> =
        there.iter().filter(|one| one.painted.is_none()).map(|one| one.path.display().to_string()).collect();
    if !bare.is_empty() {
        let why = format!(
            "{} key frames are not painted. Ask for the price of all of them, and a person for a yes to it",
            bare.len()
        );
        let run = bare
            .iter()
            .map(|folder| format!("send {folder}/request.json, and save the picture as {folder}/painted.png"))
            .collect();
        return Ok(Some(Step { pays: true, ..step("paint the key frames", "paint-key-frames", why, run) }));
    }
    for one in &there {
        let Some(painted) = &one.painted else { continue };
        let folder = one.path.display();
        let (judged, _) = judge(scene, one.time, &painted.to_string_lossy())?;
        if let Some(wrong) = judged.wrong.first() {
            let why = format!("{folder}: {}. A video model that gets this picture leaps to it", wrong.message);
            let run = vec![format!("underpaint match {path} {} {} {folder}", one.time, painted.display())];
            return Ok(Some(Step { pays: true, ..step("paint a key frame again", "paint-key-frames", why, run) }));
        }
        if !one.answered {
            let why = format!(
                "{folder}: nobody who does not know the script has seen it. Whoever asked for a picture sees in it what they asked for"
            );
            let run = vec![
                format!("underpaint match {path} {} {} {folder}", one.time, painted.display()),
                format!(
                    "give {folder}/things.png and {folder}/questions.md to a fresh AI, and save its answers as {folder}/{ANSWERS}"
                ),
            ];
            return Ok(Some(step("ask a stranger what the key frame shows", "paint-key-frames", why, run)));
        }
    }
    Ok(None)
}

/// What `next` is asked with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Options {
    pub json: bool,
    pub model: Video,
}

impl Options {
    pub(crate) fn read(words: &[&str]) -> Result<Self, Fault> {
        let mut options = Self { json: false, model: SEEDANCE_2_5 };
        let mut words = words.iter();
        while let Some(word) = words.next() {
            match *word {
                "--json" => options.json = true,
                "--model" => options.model = Video::named(words.next().unwrap_or(&""))?,
                _ => return Err(format!("I do not know \"{word}\": --json or --model").into()),
            }
        }
        Ok(options)
    }
}

/// Writes the plan's number into a pack or the folder of a key frame, so that a changed plan is seen.
pub(crate) fn packed(scene: &Scene, to: &Path) -> Result<(), Fault> {
    Ok(fs::write(to.join(PLAN), fingerprint(scene)? + "\n")?)
}

/// Says the first open step of a scene, or of all scenes in a folder. Every plan is settled before the first money goes into any of them.
pub(crate) fn tell(path: &str, how: &Options, out: &mut impl io::Write) -> Result<(), Fault> {
    // The steps of a scene are one row, and a stretch waits for the one before it. So a stretch asks for its scene.
    let (path, _) = split(path);
    let file = Path::new(path);
    let mut open: Vec<Step> = Vec::new();
    if file.is_file() {
        open.extend(next(&crate::read(path)?, path, &how.model)?);
    } else if Shelf::new(file).and_then(|shelf| shelf.scenes()).is_ok_and(|scenes| !scenes.is_empty()) {
        let movie = Movie::open(file)?;
        for (name, scene) in movie.scenes.iter().zip(movie.read()?) {
            open.extend(next(&scene, &file.join(name).to_string_lossy(), &how.model)?);
        }
    } else {
        open.push(Step {
            scene: path.to_owned(),
            what: "write the first scene",
            why: "no scene is in this folder".to_owned(),
            run: vec![format!("underpaint init {path}")],
            skill: "write-a-scene",
            pays: false,
        });
    }
    let planned = |one: &&Step| matches!(one.skill, "fix-findings" | "direct-the-shots");
    let first = open.iter().find(planned).or_else(|| open.first());
    if how.json {
        writeln!(out, "{}", serde_json::to_string_pretty(&first)?)?;
        return Ok(());
    }
    let Some(step) = first else {
        writeln!(
            out,
            "every scene has a take that was looked at. Hold the strangers' answers against the plan, and make one film of the takes with the skill finish-the-film"
        )?;
        return Ok(());
    };
    writeln!(out, "{}: {}", step.scene, step.what)?;
    writeln!(out, "  why: {}", step.why)?;
    if step.pays {
        writeln!(out, "  THIS COSTS MONEY. Say the price, and wait until a person says yes")?;
    }
    for line in &step.run {
        writeln!(out, "  - {line}")?;
    }
    writeln!(out, "  how: the skill {}", step.skill)?;
    if open.len() > 1 {
        writeln!(out, "  after that: {} more scenes have an open step", open.len() - 1)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use underpaint_pack::SEEDANCE_2_5;
    use underpaint_schema::{Scene, from_json};

    use super::{Options, agree, next, packed, tell, work};

    fn letter() -> Scene {
        from_json(&fs::read("../../../examples/letter.scene.json").unwrap()).unwrap()
    }

    #[test]
    fn the_steps_follow_one_another_and_the_free_ones_come_first() {
        let folder = std::env::temp_dir().join(format!("underpaint-next-{}", std::process::id()));
        let path = folder.join("letter.scene.json");
        let path = path.to_str().unwrap();
        let mut scene = letter();
        let step = |scene: &Scene| next(scene, path, &SEEDANCE_2_5).unwrap().map(|one| (one.what, one.pays));
        let look = scene.look.replace("A tavern, then a ship".to_owned());
        assert_eq!(step(&scene), Some(("settle what `check` finds", false)));
        scene.look = look;
        assert_eq!(step(&scene), Some(("look at the plan, show it, and get a yes", false)));
        agree(&scene, path, "yes, go on", &mut Vec::new()).unwrap();
        assert_eq!(step(&scene), Some(("make or find the pictures of the people", true)));
        // A picture is no other plan. Another lens is.
        scene.cast.iter_mut().for_each(|person| person.image = Some("one.png".to_owned()));
        assert_eq!(step(&scene), Some(("write the requests for the key frames", false)));
        let frame = work(path).join("frames/2.00-enters");
        fs::create_dir_all(&frame).unwrap();
        assert_eq!(step(&scene), Some(("write the request for a key frame again", false)));
        packed(&scene, &frame).unwrap();
        assert_eq!(step(&scene), Some(("paint the key frames", true)));
        fs::remove_dir_all(work(path).join("frames")).unwrap();
        scene.shots[0].lens += 1.0;
        assert_eq!(step(&scene), Some(("look at the plan, show it, and get a yes", false)));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_stretch_asks_for_its_scene() {
        let mut out = Vec::new();
        let how = Options { json: false, model: SEEDANCE_2_5 };
        tell("../../../examples/letter.scene.json@0-5", &how, &mut out).unwrap();
        let said = String::from_utf8(out).unwrap();
        assert!(said.starts_with("../../../examples/letter.scene.json: ") && !said.contains("first scene"), "{said}");
    }

    #[test]
    fn a_pack_knows_its_plan() {
        let folder = std::env::temp_dir().join(format!("underpaint-packed-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let mut scene = letter();
        packed(&scene, &folder).unwrap();
        let before = fs::read_to_string(folder.join("plan.txt")).unwrap();
        scene.shots[0].seconds += 0.5;
        packed(&scene, &folder).unwrap();
        assert_ne!(before, fs::read_to_string(folder.join("plan.txt")).unwrap());
        fs::remove_dir_all(&folder).unwrap();
    }
}
