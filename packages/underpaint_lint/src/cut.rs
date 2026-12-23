//! Two shots in a row cut together.

use underpaint_schema::{Scene, Shot, Side};

use crate::{Finding, Rule, Severity};

/// The least change of lens, as a factor, that makes a cut look meant.
const LENS_CHANGE: f32 = 1.3;
/// Seconds that the story's clock may be out between two shots: about one frame.
const FRAME: f32 = 0.05;

pub(crate) fn check(scene: &Scene) -> Vec<Finding> {
    let pairs = scene.shots.iter().zip(scene.shots.iter().skip(1));
    pairs
        .flat_map(|(before, after)| [crosses(before, after), repeats(before, after), jumps(before, after)])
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

/// -1 on the subject's left, 1 on their right.
const fn hand(side: Side) -> Option<i8> {
    match side {
        Side::FrontRight | Side::Right | Side::BackRight => Some(1),
        Side::FrontLeft | Side::Left | Side::BackLeft => Some(-1),
        Side::Front | Side::Behind => None,
    }
}

fn repeats(before: &Shot, after: &Shot) -> Option<Finding> {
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
