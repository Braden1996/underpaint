//! How much of each body the guide shows, chosen from the scene alone, so the same scene always gets the same shapes.
//!
//! A video model copies what is sharp. So a body stays a plain solid while it is calm, turns into a soft block of room where
//! more happens than a solid can show, and is soft below the head where a close-up would show the outline of the solid.
//! Somebody who has such moments for most of a shot is a box all through it, and does not change back and forth.
//! Whatever the scene says in `guide` and in `blurs` goes first.

use block_in_facts::hides;
use block_in_motion::Stage;
use block_in_schema::{Action, Blur, Detail, Likeness, Performer, Scene, Shot};
use glam::Vec3;
use serde::Serialize;

use crate::Rule;
use crate::action::{Look, hard, looks, stretches};

/// A head this tall, as a share of the picture, makes a close-up of somebody.
const CLOSE: f32 = 0.28;
/// How soft a body is there. The head on it stays as a form.
const BUST: f32 = 0.8;
/// How far up the block of a guessed pose reaches, for each metre of the person. Whoever hauls, climbs or crawls is bent, and
/// a block with all their length hides whoever is beside them.
const BENT: f32 = 0.55;
/// Seconds in which a form comes and goes.
const EASE: f32 = 0.35;
/// How far outside the picture shoulders may be and still be half seen.
const ROOM: f32 = 1.1;
/// The share of a shot from which on somebody in hard moments is a box for all of it.
const MOSTLY: f32 = 0.5;

/// What the guide shows in place of the plain solid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Form {
    /// A soft block of all the room that a body passes through.
    Block,
    /// The head, and a soft body under it.
    Head,
    /// A thing out of focus.
    Thing,
    /// The whole picture, a little out of focus.
    Picture,
}

/// One choice, with its reason.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Choice {
    pub form: Form,
    pub why: String,
    pub blur: Blur,
}

/// What stands for somebody in one shot, and why.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    pub who: String,
    pub shot: String,
    pub shape: Likeness,
    /// How soft it is all through the shot.
    pub blur: f32,
    /// Whether the scene says the shape, and whether it says the blur. The other is Underpaint's choice.
    pub shape_by_hand: bool,
    pub blur_by_hand: bool,
    /// The seconds of the scene, from and to, in which Underpaint makes them soft by itself.
    pub soft: Vec<[f32; 2]>,
    pub why: String,
}

/// Every place where the guide goes soft, except those that the scene names itself.
pub fn fidelity(scene: &Scene) -> Vec<Choice> {
    settled(scene).0
}

/// The shape of everybody in every shot that sees them.
pub fn shown(scene: &Scene) -> Vec<Shown> {
    settled(scene).1
}

fn settled(scene: &Scene) -> (Vec<Choice>, Vec<Shown>) {
    let stage = Stage::new(scene);
    let (mut choices, mut all) = (Vec::new(), Vec::new());
    for shot in &scene.shots {
        let own = shapes(&stage, shot);
        let there = looks(&stage, shot);
        let seen = |index: usize| {
            let on = |look: &Look| {
                let marks = look.moment.people.get(index).map(|person| person.marks);
                marks.is_some_and(|marks| [marks.crown, marks.waist, marks.feet].iter().any(|at| look.shows(*at, 1.0)))
            };
            there.iter().any(on)
        };
        let people = scene.cast.iter().enumerate().filter(|(index, _)| seen(*index));
        all.extend(people.map(|(_, person)| shape(scene, shot, person, &own)));
        choices.extend(own);
    }
    (choices, all)
}

/// The scene as the guide films it, with everything that was chosen written down in it. The words of a choice are empty.
pub fn guided(scene: &Scene) -> Scene {
    let (choices, all) = settled(scene);
    let mut scene = scene.clone();
    scene.blurs.extend(choices.into_iter().map(|choice| choice.blur));
    let mut guide = Vec::new();
    for shot in &scene.shots {
        let names = scene.cast.iter().map(|person| &person.id).chain(scene.props.iter().map(|prop| &prop.id));
        for name in names {
            let blur = scene.told(name, Some(&shot.id), |one| one.blur).map(|(blur, _)| blur.clamp(0.0, 1.0));
            let one = all.iter().find(|one| one.who == *name && one.shot == shot.id);
            // A blob that nobody asked for may turn into a block for a moment. One with a blur of its own stays a blob.
            let shape = one.filter(|one| one.shape != Likeness::Blob || one.shape_by_hand || blur.is_some());
            if let Some(amount) = blur.filter(|blur| *blur > 0.0) {
                scene.blurs.push(steady(name, shot, amount));
            }
            if shape.is_some() || blur.is_some() {
                guide.push(Detail {
                    of: vec![name.clone()],
                    shot: Some(shot.id.clone()),
                    shape: shape.map(|one| one.shape),
                    // It is among the blurs now. This only keeps anybody from choosing one again.
                    blur: blur.map(|_| 0.0),
                    why: None,
                });
            }
        }
    }
    scene.guide = guide;
    scene
}

/// The same softness from the first to the last frame of a shot.
fn steady(name: &str, shot: &Shot, amount: f32) -> Blur {
    Blur {
        of: vec![name.to_owned()],
        start: shot.from,
        end: shot.from + shot.seconds,
        ease: 0.0,
        amount,
        head: false,
        tall: None,
        shot: Some(shot.id.clone()),
        does: String::new(),
    }
}

/// What stands for somebody in this shot, whose soft moments are known.
fn shape(scene: &Scene, shot: &Shot, person: &Performer, soft: &[Choice]) -> Shown {
    let own = scene.told(&person.id, Some(&shot.id), |one| one.shape);
    let blur = scene.told(&person.id, Some(&shot.id), |one| one.blur);
    let (shape, why) = match own {
        Some((shape, told)) => (shape, told.why.clone().unwrap_or_else(|| "the scene says so".to_owned())),
        None => chosen(shot, person, soft),
    };
    Shown {
        who: person.id.clone(),
        shot: shot.id.clone(),
        shape,
        blur: blur.map_or(0.0, |(blur, _)| blur),
        shape_by_hand: own.is_some(),
        blur_by_hand: blur.is_some(),
        soft: soft
            .iter()
            .filter(|one| one.blur.of.contains(&person.id))
            .map(|one| [one.blur.start, one.blur.end])
            .collect(),
        why,
    }
}

fn chosen(shot: &Shot, person: &Performer, soft: &[Choice]) -> (Likeness, String) {
    let end = shot.from + shot.seconds;
    let of = |form: Form| soft.iter().filter(move |one| one.form == form && one.blur.of.contains(&person.id));
    let hard: f32 = of(Form::Block).map(|one| one.blur.end.min(end) - one.blur.start.max(shot.from)).sum();
    let speaks = person.actions.iter().any(|action| {
        let (from, to) = action.time();
        matches!(action, Action::Say { .. }) && from < end && to > shot.from
    });
    let why = |words: &str| words.to_owned();
    if of(Form::Head).next().is_some() {
        (Likeness::Blob, why("a close-up needs a head that shows where they look"))
    } else if speaks {
        (Likeness::Blob, why("they speak, so the guide has to show which way they face"))
    } else if hard >= MOSTLY * shot.seconds {
        (
            Likeness::Box,
            format!("{:.0}% of the shot is a move that a model must not copy from a body", hard / shot.seconds * 100.0),
        )
    } else if hard > 0.0 {
        (Likeness::Blob, why("calm but for a moment, in which it turns into a soft block"))
    } else {
        (Likeness::Blob, why("nothing here is too fast for a solid with a head"))
    }
}

fn shapes(stage: &Stage<'_>, shot: &Shot) -> Vec<Choice> {
    let soft = |of: Vec<String>, (start, end): (f32, f32), amount: f32, head: bool| Blur {
        of,
        start,
        end,
        ease: EASE,
        amount,
        head,
        tall: None,
        shot: Some(shot.id.clone()),
        does: String::new(),
    };
    let mut found: Vec<Choice> = Vec::new();
    let scene = stage.scene();
    // A blur that somebody chose by hand is all the blur there is. A box has no head, and a body is there to be copied.
    let asks = |name: &String| scene.told(name, Some(&shot.id), |one| one.blur).is_some();
    let likeness = |name: &String| scene.likeness(name, Some(&shot.id));
    let exact = |name: &String| asks(name) || likeness(name) == Some(Likeness::Body);
    for (name, from, to, share) in heads(stage, shot) {
        if exact(&name) || likeness(&name) == Some(Likeness::Box) {
            continue;
        }
        found.push(Choice {
            form: Form::Head,
            why: format!(
                "the head is {:.0}% of the picture, so the outline of the solid would be copied",
                share * 100.0
            ),
            blur: soft(vec![name], (from, to), BUST, true),
        });
    }
    if shot.allow.contains_key(Rule::HardMoment.name()) {
        return found;
    }
    for mut moment in hard(stage, shot) {
        let whole = moment.of.is_empty();
        // A close-up needs the head to show where they look.
        moment.of.retain(|name| {
            let near =
                |one: &Choice| one.blur.of.contains(name) && one.blur.start < moment.to && one.blur.end > moment.from;
            !exact(name) && !found.iter().any(|one| one.form == Form::Head && near(one))
        });
        if moment.of.is_empty() && !whole {
            continue;
        }
        let form = match (whole, moment.bodies) {
            (true, _) => Form::Picture,
            (false, true) => Form::Block,
            (false, false) => Form::Thing,
        };
        let why = format!("{}, action score {:.2} of 1", moment.why, moment.peak);
        let amount = moment.amount();
        let people = scene.cast.iter().filter(|person| moment.of.contains(&person.id));
        let least = people.map(|person| person.height).reduce(f32::min).filter(|_| moment.guess());
        let tall = least.map(|height| BENT * height);
        let blur = soft(moment.of, (moment.from, moment.to), amount, false);
        found.push(Choice { form, why, blur: Blur { tall, ..blur } });
    }
    found
}

/// Whoever is so close that the shoulders of the solid are seen: from when to when, and how large the head gets.
fn heads(stage: &Stage<'_>, shot: &Shot) -> Vec<(String, f32, f32, f32)> {
    let looks = looks(stage, shot);
    let mut found = Vec::new();
    for (index, person) in stage.scene().cast.iter().enumerate() {
        let sizes: Vec<f32> = looks.iter().map(|look| size(look, index)).collect();
        found.extend(
            stretches(&looks, &sizes, CLOSE).into_iter().map(|(from, to, most)| (person.id.clone(), from, to, most)),
        );
    }
    found
}

/// The height of a head as a share of that of the picture, where the shoulders below it are seen and still sharp.
fn size(look: &Look, index: usize) -> f32 {
    let Some(person) = look.moment.people.get(index) else { return 0.0 };
    let marks = &person.marks;
    let seen = [marks.shoulders, marks.eyes].iter().all(|place| look.shows(*place, ROOM));
    if !seen || look.soft(Some(&person.id)) > 0.0 || look.soft(None) > 0.0 {
        return 0.0;
    }
    if hides(&look.moment, &person.id, look.view.eye, marks.shoulders).is_some() {
        return 0.0;
    }
    let place = |of: Vec3| look.view.project(of);
    // Somebody who bends down has a head that is as large as that of somebody who stands.
    let away = place(marks.eyes).z.max(0.1);
    marks.crown.distance(marks.chin) * look.view.lens * look.view.aspect / 36.0 / away
}

#[cfg(test)]
mod tests;
