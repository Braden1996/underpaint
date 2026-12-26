//! How much happens at each moment, and where the guide should go soft because of it.
//!
//! The score goes from 0 to 1 for each person, each thing and the whole picture. An even run is near 0. From it the guide
//! gets its soft shapes, see `fidelity.rs`. A soft shape hides what happens, so the check asks for the words.

mod body;
mod curve;
mod thing;

use std::collections::BTreeMap;

use block_in_camera::View;
use block_in_facts::camera;
use block_in_motion::{Moment, Stage};
use block_in_schema::{Action, Likeness, Scene, Shot};
use glam::Vec3;

use crate::{Finding, Rule, Severity};
use body::{Why, body};
use curve::{RATE, calm, either, ramp, turns};
use thing::things;

/// The score from which on a solid shows too little, and the same for the whole picture, which also carries the place.
const HARD: f32 = 0.5;
const WHOLE: f32 = 0.6;
/// Seconds between two hard moments that are one, and the least that a moment lasts.
const GAP: f32 = 0.5;
const SHORT: f32 = 0.16;
/// Seconds beside a hard moment in which words still belong to it.
const NEAR: f32 = 0.3;
/// The softness from which on a moment is already taken care of.
const SOFT: f32 = 0.3;
/// Degrees in a second that the camera turns or rolls.
const SPIN: (f32, f32) = (60.0, 240.0);

/// One look at a shot.
pub(crate) struct Look {
    pub time: f32,
    pub moment: Moment,
    pub view: View,
    /// Who stays sharp now because the scene says so, with a blur of no amount. No name is the whole picture.
    kept: Vec<String>,
}

impl Look {
    /// Whether a place is in the picture, or this much outside its edges.
    pub(crate) fn shows(&self, place: Vec3, room: f32) -> bool {
        let at = self.view.project(place);
        at.z > 0.2 && at.x.abs() < room && at.y.abs() < room
    }

    /// How soft the scene says the guide is over somebody, over a thing, or for no name over the whole picture. What it keeps
    /// sharp on purpose is settled too.
    pub(crate) fn soft(&self, name: Option<&str>) -> f32 {
        if self.kept.iter().any(|kept| kept == name.unwrap_or_default()) {
            return 1.0;
        }
        let person = self.moment.people.iter().find(|person| Some(person.id.as_str()) == name);
        let block = person.and_then(|person| person.loose).map_or(0.0, |loose| loose.soft);
        let covers = |of: &[String]| name.map_or(of.is_empty(), |name| of.iter().any(|one| one == name));
        self.moment.hazes.iter().filter(|haze| covers(&haze.of)).map(|haze| haze.share).fold(block, f32::max)
    }
}

/// Some seconds that are too much for a solid.
pub(crate) struct Hard {
    pub of: Vec<String>,
    pub from: f32,
    pub to: f32,
    pub peak: f32,
    pub why: &'static str,
    /// Whether people are among it.
    pub bodies: bool,
}

impl Hard {
    /// Whether the pose itself is a guess.
    pub(crate) fn guess(&self) -> bool {
        self.why == Why::Plank.words()
    }

    /// How soft the guide has to be. The whole picture keeps the place, so it never goes as soft as what is in it.
    pub(crate) fn amount(&self) -> f32 {
        if self.of.is_empty() { 0.6 * self.peak } else { 0.6_f32.mul_add(self.peak, 0.3) }
    }

    /// Whether the scene says what happens here. An act of the wrong person says nothing about this one.
    fn told(&self, scene: &Scene, shot: &Shot) -> bool {
        let here = |from: f32, to: f32| from < self.to + NEAR && to > self.from - NEAR;
        let acts = scene.cast.iter().filter(|person| self.of.contains(&person.id)).any(|person| {
            // A run that is told in one line lasts too long to say what happens in one second of it.
            let told = person
                .actions
                .iter()
                .filter(|action| action.told().is_some() && !matches!(action, Action::Walk { .. }));
            told.map(Action::time).any(|(from, to)| here(from, to))
        });
        acts || shot.events.iter().any(|event| here(event.time, event.time))
            || scene.causes.iter().any(|cause| !cause.does.trim().is_empty() && here(cause.at, cause.at))
            || scene.props.iter().any(|prop| self.of.contains(&prop.id) && prop.does.is_some())
            || scene
                .blurs
                .iter()
                .any(|blur| !blur.does.trim().is_empty() && blur.films(Some(&shot.id)) && here(blur.start, blur.end))
    }
}

/// `known` are the findings so far: who already has to be soft is not named twice.
pub(crate) fn check(stage: &Stage<'_>, known: &[Finding]) -> Vec<Finding> {
    let mut found: Vec<Hard> = Vec::new();
    for shot in stage.scene().shots.iter().filter(|shot| !shot.allow.contains_key(Rule::HardMoment.name())) {
        for hard in hard(stage, shot).into_iter().filter(|hard| !hard.told(stage.scene(), shot)) {
            let told = |one: &Finding| {
                one.rule == Rule::CopiedPose
                    && hard.of.contains(&one.who)
                    && hard.from - 1.0 < one.at
                    && one.at < hard.to
            };
            // Another camera on the same seconds has nothing new to say.
            let again = |one: &Hard| one.of == hard.of && one.from.max(hard.from) < one.to.min(hard.to);
            if !known.iter().any(told) && !found.iter().any(again) {
                found.push(hard);
            }
        }
    }
    found.iter().map(suggest).collect()
}

fn suggest(hard: &Hard) -> Finding {
    let Hard { of, from, to, peak, why, bodies } = hard;
    let names = of.iter().map(|name| format!("\"{name}\"")).collect::<Vec<_>>().join(", ");
    let list = if of.is_empty() { String::new() } else { format!("\"of\": [{names}], ") };
    let who = of.first().map_or("the picture", String::as_str);
    let more = if of.len() > 1 { format!(" and {} more", of.len() - 1) } else { String::new() };
    let amount = hard.amount();
    // A soft body has no front: tried with stills, a model turned somebody round to the camera.
    let people = if *bodies { ", which way they face, and where their hands and feet are" } else { "" };
    Finding {
        rule: Rule::HardMoment,
        // A thing that falls keeps its shape. A body does not, and the model films the shape.
        severity: if *bodies { Severity::Warning } else { Severity::Suggestion },
        who: who.to_owned(),
        at: *from,
        measured: Some(*peak),
        limit: Some(if of.is_empty() { WHOLE } else { HARD }),
        message: format!(
            "{who}{more}: {why}. Action score {peak:.2} of 1. The guide goes soft there, and nothing says what happens"
        ),
        fix: format!(
            "say what really happens{people}: in an `act` or an event of these seconds, or in \"blurs\" with {{ {list}\"start\": \
             {from:.1}, \"end\": {to:.1}, \"amount\": {amount:.1}, \"does\": \"...\" }}. An amount of 0 keeps it sharp"
        ),
    }
}

pub(crate) fn hard(stage: &Stage<'_>, shot: &Shot) -> Vec<Hard> {
    let scene = stage.scene();
    let looks = looks(stage, shot);
    let things = things(scene, &looks);
    let downs: Vec<Vec3> = looks.iter().map(|look| stage.pull(look.time)).collect();
    let people: Vec<Vec<(f32, Why)>> = scene
        .cast
        .iter()
        .enumerate()
        .map(|(index, person)| body(person, (index, &scene.cast), &looks, &things, &downs))
        .collect();

    let mut bodies = Vec::new();
    for (person, scores) in scene.cast.iter().zip(&people) {
        let bare = |(look, (score, _)): (&Look, &(f32, Why))| left(look, Some(&person.id), *score);
        let bare: Vec<f32> = looks.iter().zip(scores).map(bare).collect();
        for (from, to, peak) in stretches(&looks, &bare, HARD) {
            let top = looks.iter().zip(scores).filter(|(look, _)| (from..=to).contains(&look.time));
            let why = top.max_by(|a, b| a.1.0.total_cmp(&b.1.0)).map_or("", |(_, (_, why))| why.words());
            bodies.push(Hard { of: vec![person.id.clone()], from, to, peak, why, bodies: true });
        }
    }

    // A wolf is as hard as the hardest part of it.
    let mut wholes: BTreeMap<&str, Vec<f32>> = BTreeMap::new();
    for thing in &things {
        let most = wholes.entry(thing.whole).or_insert_with(|| vec![0.0; looks.len()]);
        most.iter_mut().zip(&thing.score).for_each(|(most, score)| *most = most.max(*score));
    }
    let mut objects = Vec::new();
    for (name, scores) in &wholes {
        let bare: Vec<f32> = looks.iter().zip(scores).map(|(look, score)| left(look, Some(name), *score)).collect();
        for (from, to, peak) in stretches(&looks, &bare, HARD) {
            let why = "it moves too suddenly for a solid";
            objects.push(Hard { of: vec![(*name).to_owned()], from, to, peak, why, bodies: false });
        }
    }

    let loudest = |at: usize| wholes.values().filter_map(|scores| scores.get(at)).copied().fold(0.0, f32::max);
    let all = picture(&looks, &people, loudest);
    let bare: Vec<f32> = looks.iter().zip(&all).map(|(look, score)| left(look, None, *score)).collect();
    let whole = stretches(&looks, &bare, WHOLE).into_iter().map(|(from, to, peak)| Hard {
        of: Vec::new(),
        from,
        to,
        peak,
        why: "everybody, or the camera itself, is turned about at once",
        bodies: !people.is_empty(),
    });
    grouped(bodies).into_iter().chain(grouped(objects)).chain(whole).collect()
}

pub(crate) fn looks(stage: &Stage<'_>, shot: &Shot) -> Vec<Look> {
    let last = shot.from + shot.seconds;
    let times = std::iter::successors(Some(shot.from), |time| Some(time + 1.0 / RATE)).take_while(|time| *time <= last);
    // Whom the scene keeps sharp for the whole shot, and whose pose it wants copied.
    let scene = stage.scene();
    let names = scene.cast.iter().map(|person| &person.id).chain(scene.props.iter().map(|prop| &prop.id));
    let always: Vec<String> = names
        .filter(|name| {
            scene
                .told(name, Some(&shot.id), |one| one.blur)
                .map_or_else(|| scene.likeness(name, Some(&shot.id)) == Some(Likeness::Body), |(blur, _)| blur <= 0.0)
        })
        .cloned()
        .collect();
    let kept = |time: f32| {
        let sharp = stage.scene().blurs.iter().filter(|blur| blur.amount <= 0.0 && blur.films(Some(&shot.id)));
        let sharp = sharp.filter(|blur| (blur.start..=blur.end).contains(&time));
        // A blur without a name is about the whole picture.
        let sharp = sharp.flat_map(|blur| if blur.of.is_empty() { vec![String::new()] } else { blur.of.clone() });
        sharp.chain(always.iter().cloned()).collect()
    };
    times
        .filter_map(|time| {
            Some(Look { time, moment: stage.filmed(shot, time), view: camera(stage, shot, time)?, kept: kept(time) })
        })
        .collect()
}

/// What is left of a score where the guide is soft already.
fn left(look: &Look, name: Option<&str>, score: f32) -> f32 {
    if look.soft(name) > SOFT { 0.0 } else { score }
}

/// The score of the whole picture: a camera that whirls, or everybody at once among things that fly.
fn picture(looks: &[Look], people: &[Vec<(f32, Why)>], loudest: impl Fn(usize) -> f32) -> Vec<f32> {
    let ways = |way: fn(&View) -> Vec3| turns(&looks.iter().map(|look| way(&look.view)).collect::<Vec<_>>());
    let spins = ways(|view| view.ahead).into_iter().zip(ways(|view| view.up)).map(|(one, other)| one.max(other));
    let spins = calm(&spins.collect::<Vec<_>>(), 2);
    let crowd = people.iter().map(|_| 1.0).sum::<f32>().max(1.0);
    let score = |(at, spin): (usize, &f32)| {
        let mean = people.iter().filter_map(|scores| scores.get(at)).map(|(score, _)| score).sum::<f32>() / crowd;
        either(&[0.8 * ramp(*spin, SPIN.0, SPIN.1), mean * 0.5_f32.mul_add(loudest(at), 0.5)])
    };
    spins.iter().enumerate().map(score).collect()
}

/// The seconds from which to which a score is at least this high, and its peak there.
pub(crate) fn stretches(looks: &[Look], scores: &[f32], least: f32) -> Vec<(f32, f32, f32)> {
    let mut found: Vec<(f32, f32, f32)> = Vec::new();
    for (look, score) in looks.iter().zip(scores).filter(|(_, score)| **score >= least) {
        match found.last_mut().filter(|(_, to, _)| look.time - *to < GAP) {
            Some((_, to, peak)) => (*to, *peak) = (look.time, peak.max(*score)),
            None => found.push((look.time, look.time, *score)),
        }
    }
    found.retain(|(from, to, _)| to - from >= SHORT);
    found
}

/// Those that are hard in the same seconds go soft as one group.
fn grouped(all: Vec<Hard>) -> Vec<Hard> {
    let mut groups: Vec<Hard> = Vec::new();
    for one in all {
        let shared = |group: &Hard| {
            let both = one.to.min(group.to) - one.from.max(group.from);
            both > (one.to - one.from).min(group.to - group.from) / 2.0
        };
        match groups.iter_mut().find(|group| shared(group)) {
            Some(group) => {
                if one.peak > group.peak {
                    (group.peak, group.why) = (one.peak, one.why);
                }
                (group.from, group.to) = (group.from.min(one.from), group.to.max(one.to));
                for name in one.of {
                    if !group.of.contains(&name) {
                        group.of.push(name);
                    }
                }
            }
            None => groups.push(one),
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::{Blur, Scene, from_json};

    use super::check;
    use crate::{Finding, Severity};

    /// Somebody who runs through a hall, with more actions, props and blurs.
    fn scene(actions: &str, props: &str) -> Scene {
        let text = format!(
            r#"{{ "version": 1, "id": "hall", "fps": 24, "props": [ {props} ],
            "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "actions": [ {actions} ] }} ],
            "shots": [ {{ "id": "runs", "from": 1.5, "seconds": 3, "of": "red", "size": "full", "lens": 28, "side": "behind", "operator": "steadicam" }} ] }}"#
        );
        from_json(text.as_bytes()).unwrap()
    }

    fn found(scene: &Scene) -> Vec<Finding> {
        check(&Stage::new(scene), &[])
    }

    const RUN: &str = r#"{ "kind": "walk", "to": [0, 30], "pace": "run", "start": 0, "end": 6 }"#;
    const STILL: &str = r#"{ "kind": "act", "does": "waits with a hand on the wall", "start": 0, "end": 4 }"#;

    #[test]
    fn an_even_run_stays_sharp() {
        assert_eq!(found(&scene(RUN, "")), []);
    }

    #[test]
    fn a_duck_on_the_run_goes_soft_and_the_fix_settles_it() {
        let mut scene =
            scene(&format!(r#"{RUN}, {{ "kind": "pose", "pose": "crouch", "start": 2.8, "end": 3.4 }}"#), "");
        let hard = found(&scene);
        assert_eq!(hard.len(), 1, "{hard:?}");
        assert_eq!((hard[0].who.as_str(), hard[0].severity), ("red", Severity::Warning));
        assert!((2.6..3.1).contains(&hard[0].at), "{hard:?}");
        assert!(hard[0].fix.contains("which way they face"), "{hard:?}");

        let does = "ducks under the beam, one hand on the floor".to_owned();
        scene.blurs = vec![Blur {
            of: vec!["red".into()],
            start: hard[0].at,
            end: 3.4,
            ease: 0.5,
            amount: 0.7,
            head: false,
            tall: None,
            shot: None,
            does,
        }];
        assert_eq!(found(&scene), []);

        scene.blurs.clear();
        scene.shots[0].allow.insert("hard-moment".to_owned(), "the duck is the joke".to_owned());
        assert_eq!(found(&scene), []);
    }

    #[test]
    fn a_panel_that_falls_is_hard_and_a_flame_that_flickers_is_not() {
        let thing = |more: &str| {
            format!(
                r#"{{ "id": "panel", "at": [1.5, 0.5], "size": [1, 1, 0.1], "lift": 2.4{more}, "moves": [ {{ "time": 2.5, "lift": 2.4 }},
                {{ "time": 2.8, "lift": 1.8, "tilt": [40, 0] }}, {{ "time": 3.1, "lift": 0, "tilt": [0, 0] }} ] }}"#
            )
        };
        let falls = found(&scene(STILL, &thing("")));
        assert!(falls.iter().any(|one| one.who == "panel"), "{falls:?}");
        let flame = found(&scene(STILL, &thing(r##", "glow": { "colour": "#ff8020", "reach": 3 }"##)));
        assert!(flame.iter().all(|one| one.who != "panel"), "{flame:?}");
    }

    #[test]
    fn a_part_goes_soft_with_the_whole() {
        let props = r#"{ "id": "cart", "at": [1.5, 0.5], "size": [1, 1, 1], "moves": [ { "time": 2.5, "tilt": [0, 0] },
            { "time": 2.8, "tilt": [0, 85] } ] }, { "id": "wheel", "on": "cart", "at": [0, 0.6], "size": [0.8, 0.1, 0.8] }"#;
        let over = found(&scene(STILL, props));
        assert_eq!(over.iter().filter(|one| one.who == "cart").count(), 1, "{over:?}");
        assert!(over.iter().all(|one| !one.fix.contains("wheel")), "{over:?}");
    }
}
