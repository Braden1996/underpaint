//! What a shot has to share with the one before it: the room, the light, and the things in people's hands.

use std::collections::BTreeSet;

use underpaint_facts::{Behind, Lit, behind, seen};
use underpaint_motion::Stage;
use underpaint_schema::{Front, Prop, Shot};

use crate::words::{capital, named, owned, plain, visible};

/// Metres that a light has to be to one side before a viewer says so.
const ASIDE: f32 = 0.5;

/// "a tall clock", for the middle of a sentence. A name keeps its capital.
pub(crate) fn article(look: &str) -> String {
    let first = ["A ", "An ", "The ", "Two ", "Some "].into_iter().find(|word| look.starts_with(word));
    first.map_or_else(|| look.to_owned(), |word| look.replacen(word, &word.to_lowercase(), 1))
}

fn prop<'a>(stage: &Stage<'a>, name: &str) -> Option<&'a Prop> {
    stage.scene().props.iter().find(|prop| prop.id == name)
}

/// The look of a prop, for the middle of a sentence.
fn looks(stage: &Stage<'_>, name: &str) -> Option<String> {
    let look = article(prop(stage, name)?.look.as_deref()?.trim().trim_end_matches('.'));
    let mut letters = look.chars();
    letters.next().map(|first| first.to_lowercase().chain(letters).collect())
}

fn middle(stage: &Stage<'_>, shot: &Shot) -> Behind {
    behind(stage, shot, shot.seconds.mul_add(0.5, shot.from))
}

/// Everything that fills the background of some shot, by name.
pub(crate) fn walls(stage: &Stage<'_>) -> BTreeSet<String> {
    let all = stage.scene().shots.iter().flat_map(|shot| middle(stage, shot).thirds);
    let high = |name: &String| prop(stage, name).is_some_and(|prop| prop.size[2] > 1.8);
    all.flatten().filter(high).collect()
}

/// The room as this camera sees it. A model that is not told builds a new one after every cut.
pub(crate) fn setting(stage: &Stage<'_>, shot: &Shot, image: Option<usize>) -> Option<String> {
    let mut lines = Vec::new();
    if let Some(number) = image {
        lines.push(format!(
            "Image {number} is the same room from this camera: keep its walls, its things and its light."
        ));
    }
    let behind = middle(stage, shot);
    let mut walls: Vec<(String, Vec<&str>)> = Vec::new();
    for (third, side) in behind.thirds.iter().zip(["on the left", "in the middle", "on the right"]) {
        let Some(look) = third.as_deref().and_then(|name| looks(stage, name)) else { continue };
        match walls.iter_mut().find(|(one, _)| *one == look) {
            Some((_, sides)) => sides.push(side),
            None => walls.push((look, vec![side])),
        }
    }
    let mut told: Vec<String> = walls
        .iter()
        .map(|(look, sides)| match sides.as_slice() {
            [side] if walls.len() > 1 => format!("{side} {look}"),
            _ => look.clone(),
        })
        .collect();
    let people = visible(stage, shot, 0.5);
    let things = behind.things.iter().filter(|(name, _)| {
        prop(stage, name).is_some_and(|prop| prop.look.is_some() && prop.size[2] < 1.8) && *name != shot.of
    });
    told.extend(things.map(|(name, across)| {
        let near = people.iter().find(|one| (one.across - across).abs() < 0.2);
        let place = near.map_or_else(|| side(*across).to_owned(), |one| format!("right behind {}", named(&one.name)));
        format!("the {} {place}", owned(stage.scene(), name))
    }));
    if !told.is_empty() {
        lines.push(format!("Behind them: {}.", told.join("; ")));
    }
    lines.extend(behind.lights.first().filter(|lit| !lit.shown).map(light));
    (!lines.is_empty()).then(|| lines.join(" "))
}

const fn side(across: f32) -> &'static str {
    match across {
        across if across < -0.2 => "on the left",
        across if across > 0.2 => "on the right",
        _ => "in the middle",
    }
}

/// From where a lamp that is not in the picture shines.
fn light(lit: &Lit) -> String {
    let across = match lit.right {
        right if right < -ASIDE => Some("the left"),
        right if right > ASIDE => Some("the right"),
        _ => None,
    };
    let along = match lit.ahead {
        ahead if ahead > ASIDE => Some("behind them"),
        ahead if ahead < -ASIDE => Some("the side of the camera"),
        _ => None,
    };
    let from = match (across, along) {
        (Some(across), Some(along)) => format!("{across} and {along}"),
        (Some(one), None) | (None, Some(one)) => one.to_owned(),
        (None, None) => "close to them".to_owned(),
    };
    format!("The light of the {}, outside the picture, comes from {from}.", plain(&lit.name))
}

/// How the things in people's hands are when the shot starts: which side the camera sees, and what was done to them.
pub(crate) fn states(stage: &Stage<'_>, shot: &Shot) -> Option<String> {
    let start = shot.from + 0.05;
    let people = visible(stage, shot, 0.05);
    let lines = stage.scene().props.iter().filter_map(|prop| {
        let now = stage.state(&prop.id, start);
        let (who, front) = now.held?;
        if !people.iter().any(|one| one.name == who) {
            return None;
        }
        let name = plain(&prop.id);
        if let Some(look) = now.look {
            return Some(format!("The {name} in the hand of {} is {}.", named(who), look.trim_end_matches('.')));
        }
        let mark = prop.front.as_deref()?;
        let holder = named(who);
        let turned = seen(stage, shot, start).into_iter().find(|one| one.name == prop.id).and_then(|one| one.turned);
        let camera = match turned {
            Some(turned) if turned < 75.0 => format!(", and the camera sees {mark}"),
            Some(turned) if turned > 105.0 => {
                let back = prop.back.as_deref().unwrap_or("only its back");
                format!(", and the camera sees {back}")
            }
            _ => String::new(),
        };
        let toward = match front {
            Front::Holder => format!("faces {holder}"),
            Front::Away => format!("faces away from {holder}"),
        };
        Some(format!("{} of the {name} {toward}{camera}.", capital(mark)))
    });
    let lines: Vec<String> = lines.collect();
    (!lines.is_empty()).then(|| lines.join(" "))
}
