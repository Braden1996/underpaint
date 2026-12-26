//! What a shot has to share with the one before it: the room, the light, and the things in people's hands.

use std::collections::BTreeSet;

use block_in_facts::{Behind, Lit, behind, seen};
use block_in_motion::Stage;
use block_in_schema::{Front, Prop, Shot};

use crate::deed::MINE;
use crate::trim::Line;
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

fn wall(stage: &Stage<'_>, shot: &Shot, share: f32) -> Behind {
    behind(stage, shot, shot.seconds.mul_add(share, shot.from))
}

/// Everything that fills the background of some shot, by name.
pub(crate) fn walls(stage: &Stage<'_>) -> BTreeSet<String> {
    let all = stage.scene().shots.iter().flat_map(|shot| wall(stage, shot, 0.5).thirds);
    let high = |name: &String| prop(stage, name).is_some_and(|prop| prop.size[2] > 1.8);
    all.flatten().filter(high).collect()
}

/// When the room is looked at.
#[derive(Clone, Copy)]
pub(crate) enum At {
    /// For the film of a whole shot.
    Middle,
    /// For one picture, after this share of the shot. What moves by itself is told with the people there.
    Share(f32),
}

/// The room as this camera sees it. A model that is not told builds a new one after every cut.
pub(crate) fn setting(stage: &Stage<'_>, shot: &Shot, at: At, image: Option<usize>) -> Vec<Line> {
    let mut lines = Vec::new();
    if let Some(number) = image {
        lines.push(Line::always(format!(
            "Image {number} is the same room from this camera: keep its walls, its things and its light."
        )));
    }
    let (share, still) = match at {
        At::Middle => (0.5, false),
        At::Share(share) => (share, true),
    };
    let behind = wall(stage, shot, share);
    let mut walls: Vec<(String, Vec<&str>)> = Vec::new();
    for (third, side) in behind.thirds.iter().zip(["on the left", "in the middle", "on the right"]) {
        let Some(look) = third.as_deref().and_then(|name| looks(stage, name)) else { continue };
        match walls.iter_mut().find(|(one, _)| *one == look) {
            Some((_, sides)) => sides.push(side),
            None => walls.push((look, vec![side])),
        }
    }
    let told: Vec<String> = walls
        .iter()
        .map(|(look, sides)| match sides.as_slice() {
            [side] if walls.len() > 1 => format!("{side} {look}"),
            _ => look.clone(),
        })
        .collect();
    let walled = !told.is_empty();
    if walled {
        lines.push(Line { weight: MINE - 1, text: format!("Behind them: {}.", told.join("; ")) });
    }
    let mut told = Vec::new();
    let people = visible(stage, shot, share);
    let things = behind.things.iter().filter(|(name, _)| {
        let fits = |prop: &Prop| prop.look.is_some() && prop.size[2] < 1.8 && (prop.does.is_none() || !still);
        prop(stage, name).is_some_and(fits) && *name != shot.of
    });
    for (name, across) in things {
        let near = people.iter().find(|one| (one.across - across).abs() < 0.2);
        let place = near.map_or_else(|| side(*across).to_owned(), |one| format!("right behind {}", named(&one.name)));
        // Nobody knows what "splinter 3" is. Its look says it, and six of them are told once.
        let called = owned(stage.scene(), name);
        let clear = called.split(' ').count() < 3
            && !called.split(' ').any(|word| word.len() < 2 || word.bytes().all(|sign| sign.is_ascii_digit()));
        let what = if clear { format!("the {called}") } else { looks(stage, name).unwrap_or(called) };
        let line = format!("{what} {place}");
        if !told.contains(&line) {
            told.push(line);
        }
    }
    if !told.is_empty() {
        let start = if walled { "Also there" } else { "Behind them" };
        lines.push(Line { weight: MINE - 5, text: format!("{start}: {}.", told.join("; ")) });
    }
    let light = behind.lights.first().filter(|lit| !lit.shown).map(light);
    lines.extend(light.map(|text| Line { weight: MINE - 5, text }));
    lines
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
        let sees = match turned {
            Some(turned) if turned < 75.0 => return Some(format!("The camera sees {mark} of the {name}.")),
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
        Some(format!("{} of the {name} {toward}{sees}.", capital(mark)))
    });
    let lines: Vec<String> = lines.collect();
    (!lines.is_empty()).then(|| lines.join(" "))
}
