//! The frames of a scene that are worth a picture for a video model.
//!
//! The guide film already fixes the camera, the places and the cuts. A picture is worth its price where the guide is
//! silent: hands on a thing, a thing that has changed, a face, and the room as it looks from a new camera. More pictures
//! do not help: models follow three better than nine. docs/key-frames.md has the research behind every number here.

use rayon::prelude::*;
use serde::Serialize;
use underpaint_facts::{Seen, seen};
use underpaint_motion::Stage;
use underpaint_schema::{Action, Shot};

use crate::chance::{Chance, chances};

/// Seconds of film for each picture. A shot has one all the same.
const EACH: f32 = 1.9;
/// Seconds between two pictures of one shot. Below this a model has no time to get from one to the next.
const APART: f32 = 0.8;
/// Seconds after which a model has lost what the last picture told it.
const ALONE: f32 = 5.0;
/// What a picture has to add to the ones that are there.
const ENOUGH: f32 = 0.24;
/// The same for a moment that only a reader needs.
const TELLS: f32 = 0.1;

/// What makes a moment a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A thing has become different. Models get this wrong most of all.
    Change,
    /// A hand meets a thing or a person.
    Contact,
    /// Something happens at one moment: a stunt, a blast, a door that bursts. The guide goes soft there, or shows a solid.
    Event,
    /// The same camera has come to another place, with another light and often with other clothes.
    Place,
    /// A new camera, so a new side of the room.
    Opening,
    /// Somebody or something is seen for the first time.
    Entry,
    /// Somebody answers: the story turns in this face.
    Answer,
    Line,
    Act,
    /// Somebody, or the camera, has come to another place. The guide shows it too, so it counts least.
    Arrival,
}

impl Kind {
    const fn worth(self) -> f32 {
        match self {
            Self::Change => 1.0,
            Self::Contact => 0.95,
            Self::Event => 0.9,
            Self::Place => 0.85,
            Self::Opening => 0.75,
            Self::Entry => 0.6,
            Self::Answer => 0.7,
            Self::Line => 0.5,
            Self::Act => 0.45,
            Self::Arrival => 0.35,
        }
    }
}

/// One moment that has to look right.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Key {
    pub shot: String,
    /// The second of the finished film, and that of the scene.
    pub film: f32,
    pub scene: f32,
    pub kind: Kind,
    /// Why this moment: "Wren hands the letter to Osric".
    pub why: String,
    /// What a picture says here and the guide cannot.
    pub fixes: String,
    /// What it adds to the other keys, from 0 to 1.
    pub worth: f32,
    /// Whether it is worth a picture for a video model. The others are there for a reader.
    pub paint: bool,
    /// Everybody in the picture, from left to right.
    pub people: Vec<String>,
}

/// A chance, with what the camera sees there.
struct Frame<'a> {
    shot: &'a Shot,
    film: f32,
    chance: Chance,
    seen: Vec<Seen>,
    gain: f32,
    paint: bool,
}

/// The moments that tell the story of each shot, in the order of the film. `paint` marks the fewest that say what the
/// guide cannot.
pub fn keys(stage: &Stage<'_>) -> Vec<Key> {
    let shots = &stage.scene().shots;
    let mut left: Vec<Frame<'_>> = shots
        .par_iter()
        .enumerate()
        .flat_map_iter(|(index, shot)| {
            let before: f32 = shots.iter().take(index).map(|shot| shot.seconds).sum();
            chances(stage, shot).into_iter().map(move |chance| Frame {
                shot,
                film: before + chance.time - shot.from,
                seen: seen(stage, shot, chance.time),
                chance,
                gain: 0.0,
                paint: false,
            })
        })
        .collect();
    let places: Vec<(&str, f32)> = left
        .iter()
        .filter(|frame| frame.chance.kind == Kind::Place)
        .map(|frame| (frame.shot.id.as_str(), frame.chance.time))
        .collect();
    let mut kept: Vec<Frame<'_>> = Vec::new();
    let length: f32 = shots.iter().map(|shot| shot.seconds).sum();
    while let Some(best) = next(stage, &places, &left, &kept) {
        let (index, gain) = best;
        let bare = kept.iter().all(|key| key.shot.id != left[index].shot.id);
        let count = f32::from(u16::try_from(kept.len()).unwrap_or(u16::MAX));
        let paint = bare || (gain >= ENOUGH && (count + 1.0) * EACH <= length + EACH / 2.0);
        if !paint && gain < TELLS {
            break;
        }
        let mut key = left.swap_remove(index);
        (key.gain, key.paint) = (gain, paint);
        kept.push(key);
    }
    kept.sort_by(|a, b| a.film.total_cmp(&b.film));
    kept.into_iter().map(told).collect()
}

/// The frame that adds the most. A shot without a picture comes first.
fn next(stage: &Stage<'_>, places: &[(&str, f32)], left: &[Frame<'_>], kept: &[Frame<'_>]) -> Option<(usize, f32)> {
    let gains = left.iter().enumerate().filter_map(|(index, frame)| {
        let beside = kept.iter().filter(|key| key.shot.id == frame.shot.id);
        let news = beside.clone().map(|key| news(stage, places, frame, key)).fold(1.0, f32::min);
        let bare = beside.clone().next().is_none();
        let gain = frame.chance.kind.worth() * frame.chance.weight * news * frame.chance.clear.mul_add(0.5, 0.5);
        (news > 0.0).then_some((index, gain, bare))
    });
    let best = gains.max_by(|a, b| a.2.cmp(&b.2).then(a.1.total_cmp(&b.1)));
    best.map(|(index, gain, _)| (index, gain))
}

/// How much of a frame another one does not show already, from 0 to 1.
fn news(stage: &Stage<'_>, places: &[(&str, f32)], one: &Frame<'_>, other: &Frame<'_>) -> f32 {
    let (from, to) = (one.chance.time.min(other.chance.time), one.chance.time.max(other.chance.time));
    if to - from < APART {
        return 0.0;
    }
    let mut actions = stage.scene().cast.iter().flat_map(|person| &person.actions);
    // After a gift, a blow or a change nothing before it can stand for what comes after.
    let turned = actions.any(|action| {
        let (_, end) = action.time();
        let turns =
            matches!(action, Action::Give { .. } | Action::Strike { .. } | Action::Change { .. } | Action::Open { .. });
        turns && end > from + 0.05 && end <= to + 0.05
    });
    // Nor can the station for the crypt.
    let elsewhere = places.iter().any(|(shot, time)| *shot == one.shot.id && *time > from + 0.05 && *time <= to + 0.05);
    let after = if turned || elsewhere { 0.6 } else { 0.0 };
    ((to - from) / ALONE + after + layout(&one.seen, &other.seen)).min(1.0)
}

/// How different two pictures are: people who come, go, move, grow or turn.
fn layout(one: &[Seen], other: &[Seen]) -> f32 {
    let missing = other.iter().filter(|two| two.person && one.iter().all(|seen| seen.name != two.name)).count();
    let moved = one.iter().filter(|seen| seen.person).map(|seen| {
        other.iter().find(|two| two.name == seen.name).map_or(1.0, |two| {
            let turned = seen.turned.zip(two.turned).map_or(0.0, |(a, b)| (a - b).abs().min(180.0) / 180.0);
            (seen.across - two.across).abs().midpoint((seen.up - two.up).abs())
                + (seen.tall - two.tall).abs()
                + turned / 2.0
        })
    });
    moved.fold(if missing > 0 { 1.0 } else { 0.0 }, f32::max).min(1.0)
}

fn told(frame: Frame<'_>) -> Key {
    Key {
        shot: frame.shot.id.clone(),
        film: frame.film,
        scene: frame.chance.time,
        kind: frame.chance.kind,
        why: frame.chance.why,
        fixes: frame.chance.fixes,
        worth: (frame.gain * 100.0).round() / 100.0,
        paint: frame.paint,
        people: frame.seen.into_iter().filter(|one| one.person).map(|one| one.name).collect(),
    }
}

#[cfg(test)]
mod tests {
    use underpaint_motion::Stage;
    use underpaint_schema::from_json;

    use super::{APART, EACH, Kind, keys};

    #[test]
    fn the_keys_are_few_and_hold_the_gift_and_the_blow() {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let all = keys(&Stage::new(&scene));
        assert!(all.windows(2).all(|two| two[0].film < two[1].film), "{all:?}");
        let keys: Vec<_> = all.iter().filter(|key| key.paint).collect();
        for shot in &scene.shots {
            let of: Vec<_> = keys.iter().filter(|key| key.shot == shot.id).collect();
            assert!(!of.is_empty(), "{} has no picture", shot.id);
            assert!(of.windows(2).all(|two| two[1].scene - two[0].scene >= APART), "{of:?}");
            // An act right at a cut is played on both sides of it.
            assert!(of.iter().all(|key| key.scene > shot.from + 0.1 && key.scene < shot.from + shot.seconds - 0.1));
        }
        let length: f32 = scene.shots.iter().map(|shot| shot.seconds).sum();
        let count = f32::from(u16::try_from(keys.len()).unwrap());
        assert!(keys.len() == scene.shots.len() || count * EACH <= length + EACH, "{keys:?}");
        let contact = |words: &str| keys.iter().any(|key| key.kind == Kind::Contact && key.why.contains(words));
        assert!(contact("hands the letter to Osric") && contact("the blow lands"), "{keys:?}");
    }
}
