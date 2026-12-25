//! Two shots in a row cut together.

use underpaint_facts::seen;
use underpaint_motion::Stage;
use underpaint_schema::{Shot, Side};

use crate::{Finding, Rule, Severity};

/// The least change of lens, as a factor, that makes a cut look meant.
const LENS_CHANGE: f32 = 1.3;
/// Seconds that the story's clock may be out between two shots: about one frame.
const FRAME: f32 = 0.05;
/// How far apart two people are in the picture, from -1 to 1, before a viewer says who is on the left.
const APART: f32 = 0.05;

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let pairs = scene.shots.iter().zip(scene.shots.iter().skip(1));
    pairs
        .flat_map(|(before, after)| {
            [
                crosses(before, after)
                    .filter(|_| before.path.is_empty() && after.path.is_empty())
                    .or_else(|| swaps(stage, before, after)),
                repeats(before, after),
                jumps(before, after),
            ]
        })
        .flatten()
        .collect()
}

fn finding(rule: Rule, shot: &Shot, message: String, fix: String) -> Option<Finding> {
    (!shot.allow.contains_key(rule.name())).then(|| Finding {
        rule,
        severity: Severity::Warning,
        who: shot.id.clone(),
        at: shot.from,
        measured: None,
        limit: None,
        message,
        fix,
    })
}

/// Two people who face each other have opposite rights. A camera that stays on one side of them
/// is therefore on the left of one and on the right of the other.
fn crosses(before: &Shot, after: &Shot) -> Option<Finding> {
    let reverse = before.over.as_ref() == Some(&after.of) && after.over.as_ref() == Some(&before.of);
    let same = hand(before.side).is_some_and(|side| hand(after.side) == Some(side));
    (reverse && same).then(|| {
        let message = format!("the cut from \"{}\" crosses the line, so the two people swap places", before.id);
        finding(Rule::CrossesLine, after, message, "put the camera on the subject's other side".to_owned())
    })?
}

/// The same fault, measured: two people who are in both pictures at the cut, and change sides.
fn swaps(stage: &Stage<'_>, before: &Shot, after: &Shot) -> Option<Finding> {
    let end = before.from + before.seconds;
    if (after.from - end).abs() > FRAME {
        return None;
    }
    let (last, first) = (seen(stage, before, end - FRAME), seen(stage, after, after.from));
    let place = |name: &str| first.iter().find(|one| one.person && one.name == name).map(|one| one.across);
    let people: Vec<_> = last.iter().filter(|one| one.person).collect();
    let pairs = people
        .iter()
        .enumerate()
        .flat_map(|(index, left)| people.iter().skip(index + 1).map(move |right| (left, right)));
    let (left, right) = pairs.into_iter().find(|(left, right)| {
        // `seen` goes from left to right.
        let now = place(&left.name).zip(place(&right.name)).map_or(0.0, |(left, right)| left - right);
        right.across - left.across > APART && now > APART
    })?;
    let message = format!(
        "{} is left of {} at the end of \"{}\" and right of them after the cut",
        left.name, right.name, before.id
    );
    finding(Rule::CrossesLine, after, message, "put the camera on the other side of the line between them".to_owned())
}

/// -1 on the subject's left, 1 on their right.
const fn hand(side: Side) -> Option<i8> {
    match side {
        Side::FrontRight | Side::Right | Side::BackRight => Some(1),
        Side::FrontLeft | Side::Left | Side::BackLeft => Some(-1),
        Side::Front | Side::Behind => None,
    }
}

fn repeats(before: &Shot, after: &Shot) -> Option<Finding> {
    if !before.path.is_empty() || !after.path.is_empty() {
        return None;
    }
    let ratio = (before.lens / after.lens).max(after.lens / before.lens);
    let alike = before.of == after.of && before.size == after.size && before.side == after.side;
    (alike && before.angle == after.angle && ratio < LENS_CHANGE).then(|| {
        let message = format!("\"{}\" looks almost the same, so the cut looks like a mistake", before.id);
        finding(Rule::JumpCut, after, message, "change the size, or move the camera round the subject".to_owned())
    })?
}

fn jumps(before: &Shot, after: &Shot) -> Option<Finding> {
    let expected = before.from + before.seconds;
    ((after.from - expected).abs() > FRAME).then(|| {
        let message = format!("the clock goes from {expected:.1} s to {:.1} s at the cut", after.from);
        finding(Rule::TimeJump, after, message, format!("start at {expected:.1} s, or allow it with a reason"))
    })?
}
