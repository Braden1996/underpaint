//! Everything that can be done now, worked out from the files that are there. Whoever makes a film with this tool has not made one
//! before, and the order saves the money: the plan is free, a picture is cheap, and a take is not.
//!
//! Everything about the scene `night.ts` lies beside it in `work/night`: `agreed.json`, `frames`, `pack`, and a review for each take.
//! The takes lie in `takes`, where the desk finds them: `takes/night-1.mp4`. A scene that is too full for one take has a folder for
//! each stretch, `work/night/0-5`, with a pack and takes of its own.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use block_in_lint::{Rule, Severity};
use block_in_schema::Scene;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use underpaint_pack::Video;

use crate::Fault;
use crate::gate::{self, FRAMES, folders};
use crate::painting;
use crate::prepare::{Prepared, scenes};
use crate::print::fingerprint;
use crate::shelf::stem;
use crate::takes;

const AGREED: &str = "agreed.json";
/// The plan that a request was made from.
pub(crate) const PLAN: &str = "plan.txt";

/// Workflow state is independent of optional plugin hints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Phase {
    Planning,
    Production,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Action {
    Write,
    Check,
    ReviewPlan,
    Library,
    Prepare,
    Paint,
    Take,
}

impl Action {
    const fn phase(self) -> Phase {
        match self {
            Self::Write | Self::Check | Self::ReviewPlan => Phase::Planning,
            Self::Library | Self::Prepare | Self::Paint | Self::Take => Phase::Production,
        }
    }
}

/// One step, for a person or as JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Step {
    pub scene: String,
    /// What to do, in a few words.
    pub what: &'static str,
    pub why: String,
    /// What to run, in this order.
    pub run: Vec<String>,
    pub action: Action,
    pub phase: Phase,
    /// Optional compatibility hint for clients that can open a skill.
    pub skill: &'static str,
    /// Whether it costs money. Then a person has to say yes to the price first.
    pub pays: bool,
    /// Whether the lines in `run` wait for one another, or can all be done at once.
    pub at_once: bool,
}

impl Step {
    pub(crate) fn new(
        scene: &str,
        what: &'static str,
        action: Action,
        why: impl Into<String>,
        run: Vec<String>,
    ) -> Self {
        let phase = action.phase();
        let skill = if phase == Phase::Planning { "write-a-scene" } else { "make-a-film" };
        Self { scene: scene.to_owned(), action, phase, what, why: why.into(), run, skill, pays: false, at_once: false }
    }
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
pub(crate) fn work(path: &str) -> PathBuf {
    folder(path).join("work").join(name(path))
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

/// Every step in the scene at `path` that waits for nothing. Nothing is left when each take is as planned.
pub(crate) fn next(scene: &Scene, path: &str, model: Option<&Video>) -> Result<Vec<Step>, Fault> {
    let to = work(path);
    let step = |what, action, why: String, run| Step::new(path, what, action, why, run);
    let found = gate::open(scene);
    if let Some(first) = found.first() {
        let errors = found.iter().filter(|one| one.severity == Severity::Error).count();
        let what = if errors > 0 {
            "the scene cannot be filmed as it is written"
        } else {
            "a picture or a film of it would be money lost"
        };
        let why = format!("{what}: {} at {:.1} s, {}", first.who, first.at, first.message);
        let (what, run) = if first.rule == Rule::NoLight {
            ("say where the light comes from", "look")
        } else {
            ("settle what `check` finds", "check")
        };
        return Ok(vec![step(what, Action::Check, why, vec![format!("underpaint {run} {path}")])]);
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
            format!("underpaint suggest {path} --json"),
            format!("underpaint sheet {path} {}", to.join("sheet.png").display()),
            format!("underpaint animatic {path} {}", to.join("animatic.mp4").display()),
            format!("underpaint agree {path} \"what they said\""),
        ];
        return Ok(vec![step("look at the plan, show it, and get a yes", Action::ReviewPlan, why.to_owned(), run)]);
    }
    let bare: Vec<&str> = scene
        .cast
        .iter()
        .filter(|person| person.image.is_none() && person.face.is_none())
        .map(|person| person.id.as_str())
        .collect();
    if !bare.is_empty() {
        let why = format!(
            "no picture of {}, so every key frame and every take invents another person. All of them can be made at once, and a \
             picture of each place and costume beside them lets no key frame wait for another",
            bare.join(", ")
        );
        let run = vec![format!("underpaint library {path}")];
        let make = step("make or find the pictures of the people", Action::Library, why, run);
        return Ok(vec![Step { pays: true, ..make }]);
    }
    let run = || {
        let model = model.map_or_else(String::new, |model| format!(" --model {}", model.id));
        vec![format!("underpaint prepare {path}{model}")]
    };
    let prepare = |why: &str| step("prepare everything that costs nothing", Action::Prepare, why.to_owned(), run());
    let known = Prepared::read(&to).filter(|one| one.plan == plan);
    let known = known.filter(|one| model.is_none_or(|model| model.id == one.model));
    let Some(prepared) = known else {
        return Ok(vec![prepare(
            "the requests for the pictures and the takes are not written, or are for another plan",
        )]);
    };
    let there = folders(&to.join(FRAMES)).unwrap_or_default();
    let painting = painting::steps(scene, path, &there, &prepared)?;
    let takes = takes::steps(scene, path, &to, &prepared, &painting.good)?;
    match (painting.stale, takes) {
        (true, _) | (_, None) => {
            Ok(vec![prepare("something is new since the last time: a picture, or a word in the scene")])
        }
        (false, Some(takes)) => Ok(painting.steps.into_iter().chain(takes).collect()),
    }
}

/// What `next` is asked with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Options {
    pub json: bool,
    /// Nothing is the one that everything was prepared for.
    pub model: Option<Video>,
}

impl Options {
    pub(crate) fn read(words: &[&str]) -> Result<Self, Fault> {
        let mut options = Self { json: false, model: None };
        let mut words = words.iter();
        while let Some(word) = words.next() {
            match *word {
                "--json" => options.json = true,
                "--model" => options.model = Some(Video::named(words.next().unwrap_or(&""))?),
                _ => return Err(format!("I do not know \"{word}\": --json or --model").into()),
            }
        }
        Ok(options)
    }
}

/// Writes the plan's number into a file, so that a changed plan is seen.
pub(crate) fn packed(scene: &Scene, file: &Path) -> Result<(), Fault> {
    Ok(fs::write(file, fingerprint(scene)? + "\n")?)
}

/// Says everything that can be done now in a scene, or in all scenes of a folder. Every plan is settled before the first money
/// goes into any of them.
pub(crate) fn tell(path: &str, how: &Options, out: &mut impl io::Write) -> Result<(), Fault> {
    let scenes = scenes(path)?;
    let open: Result<Vec<Vec<Step>>, Fault> =
        scenes.par_iter().map(|(path, scene)| next(scene, path, how.model.as_ref())).collect();
    let mut open = open?.concat();
    if scenes.is_empty() {
        let run = vec![format!("underpaint init {path}")];
        open.push(Step::new(path, "write the first scene", Action::Write, "no scene is in this folder", run));
    }
    let planned = |one: &Step| one.phase == Phase::Planning;
    if open.iter().any(planned) {
        open.retain(planned);
    }
    if how.json {
        writeln!(out, "{}", serde_json::to_string_pretty(&open)?)?;
        return Ok(());
    }
    match open.len() {
        0 => writeln!(
            out,
            "every scene has a take that was looked at. Hold the strangers' answers against the plan, and make one film of the \
             takes. Check the final cut against the brief"
        )?,
        1 => {}
        count => writeln!(out, "{count} steps, and none waits for another. Do them at the same time\n")?,
    }
    for step in &open {
        writeln!(out, "{}: {}", step.scene, step.what)?;
        writeln!(out, "  why: {}", step.why)?;
        if step.pays {
            writeln!(out, "  THIS COSTS MONEY. Say the price, and wait until a person says yes")?;
        }
        if step.at_once && step.run.len() > 1 {
            writeln!(out, "  all of these at once:")?;
        }
        for line in &step.run {
            writeln!(out, "  - {line}")?;
        }
        writeln!(out)?;
    }
    if open.iter().filter(|step| step.pays).count() > 1 {
        writeln!(out, "Ask for the price of everything that costs money together, so that a person says yes once")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use block_in_schema::{Scene, from_json};

    use super::{Options, agree, next, packed, tell, work};
    use crate::prepare::{Options as Asked, Prepared};

    fn letter() -> Scene {
        from_json(&fs::read("../../../examples/letter.scene.json").unwrap()).unwrap()
    }

    #[test]
    fn the_steps_follow_one_another_and_the_free_ones_come_first() {
        let folder = std::env::temp_dir().join(format!("underpaint-next-{}", std::process::id()));
        let path = folder.join("letter.scene.json");
        let path = path.to_str().unwrap();
        let mut scene = letter();
        let steps = |scene: &Scene| -> Vec<(&str, bool)> {
            next(scene, path, None).unwrap().iter().map(|one| (one.what, one.pays)).collect()
        };
        let look = scene.look.replace("A tavern, then a ship".to_owned());
        assert_eq!(steps(&scene), [("settle what `check` finds", false)]);
        scene.look = look;
        assert_eq!(steps(&scene), [("look at the plan, show it, and get a yes", false)]);
        agree(&scene, path, "yes, go on", &mut Vec::new()).unwrap();
        assert_eq!(steps(&scene), [("make or find the pictures of the people", true)]);
        // A picture is no other plan. Another lens is.
        scene.cast.iter_mut().for_each(|person| person.image = Some("one.png".to_owned()));
        let prepare = [("prepare everything that costs nothing", false)];
        assert_eq!(steps(&scene), prepare);
        let to = work(path);
        let plan = Prepared::make(&scene, &to, &Asked::default()).unwrap();
        fs::write(to.join("prepared.json"), serde_json::to_string(&plan).unwrap()).unwrap();
        // The plan is known, and nothing is written for it yet.
        assert_eq!(steps(&scene), prepare);
        let turns = plan.turns(&scene, &[]);
        for turn in &turns {
            let frame = to.join(format!("frames/{:.2}-x", turn.second));
            fs::create_dir_all(&frame).unwrap();
            packed(&scene, &frame.join("plan.txt")).unwrap();
        }
        let there = crate::gate::folders(&to.join("frames")).unwrap();
        for take in &plan.takes {
            let pack = plan.folder(&to, *take).join("pack");
            fs::create_dir_all(&pack).unwrap();
            let own = plan.scene(&scene, *take);
            fs::write(pack.join("plan.txt"), plan.mark(&own, &plan.linked(&scene, *take, &there)).unwrap()).unwrap();
        }
        let paint = next(&scene, path, None).unwrap();
        assert_eq!(paint.len(), 1, "{paint:?}");
        let first = turns.iter().filter(|turn| turn.after.is_empty()).count();
        assert!(first < turns.len(), "nothing in this scene waits: {turns:?}");
        // One line is about the upload.
        assert!(paint[0].pays && paint[0].at_once && paint[0].run.len() == first + 1, "{paint:?}");
        scene.shots[0].lens += 1.0;
        assert_eq!(steps(&scene), [("look at the plan, show it, and get a yes", false)]);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_stretch_asks_for_its_scene() {
        let mut out = Vec::new();
        let how = Options { json: false, model: None };
        tell("../../../examples/letter.scene.json@0-5", &how, &mut out).unwrap();
        let said = String::from_utf8(out).unwrap();
        assert!(said.starts_with("../../../examples/letter.scene.json: ") && !said.contains("first scene"), "{said}");
    }
}
