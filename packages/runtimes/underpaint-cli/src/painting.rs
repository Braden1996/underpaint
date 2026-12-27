//! What can be done now for the key frames of one scene. Frames that wait for no other are painted together, and the rest as soon
//! as the ones that they wait for are good.

use std::path::Path;

use block_in_schema::Scene;

use crate::Fault;
use crate::frames::UNSAID;
use crate::gate::{ANSWERS, Folder};
use crate::measured::{is_measured, wrong};
use crate::next::{PLAN, Step};
use crate::prepare::Prepared;
use crate::print::{drawn, fingerprint, says};
use crate::uploads::{REQUEST, complete};

/// Where the key frames of a scene are.
#[derive(Debug, Default)]
pub(crate) struct Painting {
    /// Something has to be prepared again first.
    pub stale: bool,
    pub steps: Vec<Step>,
    /// Seconds of the frames that may go to the video model.
    pub good: Vec<f32>,
}

/// Where one frame is.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Is {
    /// Its request is from another plan, or nobody has measured the picture.
    Stale,
    /// The scene does not say what a body does in it.
    Unsaid,
    Unpainted,
    Wrong(String),
    /// No stranger has seen it.
    Unseen,
    Good,
}

fn state(one: &Folder, plan: &str, film: &str) -> Result<Is, Fault> {
    if one.painted.is_none() {
        return Ok(match () {
            () if says(&one.path.join(PLAN), plan) => Is::Unpainted,
            () if says(&one.path.join(UNSAID), plan) => Is::Unsaid,
            () => Is::Stale,
        });
    }
    if !is_measured(one, film) {
        return Ok(Is::Stale);
    }
    let first = wrong(one)?.into_iter().next();
    Ok(match first {
        _ if one.accepted => Is::Good,
        Some(_) if says(&one.path.join(UNSAID), plan) => Is::Unsaid,
        Some([message, _]) => Is::Wrong(message),
        None if one.answered => Is::Good,
        None => Is::Unseen,
    })
}

/// Everything that can be done now for the frames in the folders `there`.
pub(crate) fn steps(scene: &Scene, path: &str, there: &[Folder], plan: &Prepared) -> Result<Painting, Fault> {
    let (words, film) = (fingerprint(scene)?, drawn(scene)?);
    let long: f32 = scene.shots.iter().map(|shot| shot.seconds).sum();
    let there: Vec<&Folder> = there.iter().filter(|one| one.time < long).collect();
    let states: Result<Vec<Is>, Fault> = there.iter().map(|one| state(one, &words, &film)).collect();
    let states = states?;
    let near = |second: f32, other: f32| (second - other).abs() < 0.006;
    let all: Vec<Folder> = there.iter().copied().cloned().collect();
    let turns = plan.turns(scene, &all);
    let is_there = |second: f32| there.iter().any(|one| near(one.time, second));
    if states.contains(&Is::Stale) || turns.iter().any(|turn| !is_there(turn.second)) {
        return Ok(Painting { stale: true, ..Painting::default() });
    }
    let pick = |is: fn(&Is) -> bool| {
        there.iter().zip(&states).filter(move |(_, state)| is(state)).map(|(one, _)| *one).collect::<Vec<_>>()
    };
    let good: Vec<f32> = pick(|is| *is == Is::Good).iter().map(|one| one.time).collect();
    let has_turn = |one: &&Folder| {
        let turn = turns.iter().find(|turn| near(turn.second, one.time));
        turn.is_none_or(|turn| turn.after.iter().all(|after| good.iter().any(|second| near(*second, after.second))))
    };
    let mut steps = Vec::new();
    let unsaid = pick(|is| *is == Is::Unsaid);
    if !unsaid.is_empty() {
        let why = "a frame shows somebody in the middle of something hard, and nothing says what the body does";
        let mut run: Vec<String> = unsaid
            .iter()
            .map(|one| {
                format!(
                    "write an `act` for {:.2} s: which foot has hold, what the arms do, what pulls or pushes",
                    one.time
                )
            })
            .collect();
        run.push(format!("underpaint prepare {path}"));
        steps.push(Step::new(path, "say what the bodies do", crate::next::Action::Paint, why, run));
    }
    let (now, later): (Vec<&Folder>, Vec<&Folder>) =
        pick(|is| *is == Is::Unpainted).into_iter().partition(|one| has_turn(one));
    if !now.is_empty() {
        let rest = match later.len() {
            0 => String::new(),
            count => format!(". {count} more wait for some of them, because they show the same place or clothes"),
        };
        let why = format!("{} key frames wait for no other{rest}", now.len());
        steps.push(paid(path, "paint the key frames", why, &now));
    }
    let wrong = pick(|is| matches!(is, Is::Wrong(_)));
    if !wrong.is_empty() {
        let told = there.iter().zip(&states).filter_map(|(one, state)| match state {
            Is::Wrong(message) => Some(format!("{:.2} s: {message}", one.time)),
            Is::Stale | Is::Unsaid | Is::Unpainted | Is::Unseen | Is::Good => None,
        });
        let why = format!(
            "{}. A video model that gets such a picture leaps to it. When a person takes one as it is, save what they say in its \
             folder as accepted.md",
            told.collect::<Vec<_>>().join(". ")
        );
        steps.push(paid(path, "paint key frames again", why, &wrong));
    }
    let unseen = pick(|is| *is == Is::Unseen);
    if !unseen.is_empty() {
        let why = "nobody who does not know the script has seen them. Whoever asked for a picture sees in it what they asked for";
        let run = unseen.iter().map(|one| {
            let folder = one.path.display();
            format!("give {folder}/things.png and {folder}/questions.md to a fresh AI, and save its answers as {folder}/{ANSWERS}")
        });
        let ask =
            Step::new(path, "ask strangers what the key frames show", crate::next::Action::Paint, why, run.collect());
        steps.push(Step { at_once: true, ..ask });
    }
    Ok(Painting { stale: false, steps, good })
}

fn paid(path: &str, what: &'static str, why: String, frames: &[&Folder]) -> Step {
    let send = |folder: &Path| {
        let folder = folder.display();
        format!("send {folder}/{REQUEST}, and save the picture as {folder}/painted.png")
    };
    let mut run: Vec<String> = frames.iter().map(|one| send(&one.path)).collect();
    if !frames.iter().all(|one| complete(&one.path)) {
        run.insert(0, "first upload what `upload.json` lists, and tell `underpaint uploaded`".to_owned());
    }
    Step { pays: true, at_once: true, ..Step::new(path, what, crate::next::Action::Paint, why, run) }
}
