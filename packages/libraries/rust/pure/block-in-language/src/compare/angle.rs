//! Change the camera on a line of dialogue without changing the performance or the edit.
use std::cell::OnceCell;
use std::collections::BTreeSet;

use block_in_facts::{camera, occurrences, seen_of};
use block_in_motion::Stage;
use block_in_schema::{Angle, CameraBase, Scene, Shot, Side, Size};
use serde_json::json;

use super::face::measure;
use crate::{Intent, Report, plans::Plan, speech::Blocked};

/// A full set of cheap probes precedes the more expensive shot and scene checks.
const FINALISTS: usize = 4;

fn reverse(scene: &Scene, index: usize) -> Option<&Shot> {
    let shot = &scene.shots[index];
    [scene.shots.get(index + 1), index.checked_sub(1).and_then(|i| scene.shots.get(i))]
        .into_iter()
        .flatten()
        .find(|other| shot.toward.as_ref() == Some(&other.of) && other.toward.as_ref() == Some(&shot.of))
}

/// Horizontal gaze in the picture. The name of a side alone tells little about a tilted head.
pub(super) fn gaze(stage: &Stage<'_>, shot: &Shot, at: f32) -> Option<f32> {
    let moment = stage.filmed(shot, at);
    let body = moment.people.iter().find(|person| person.id == shot.of)?;
    Some(body.face.dot(camera(stage, shot, at)?.right))
}

fn choices(stage: &Stage<'_>, index: usize, at: f32) -> Vec<Shot> {
    let original = &stage.scene().shots[index];
    let reverse = reverse(stage.scene(), index);
    let other = reverse.and_then(|s| gaze(stage, s, s.from + s.seconds * 0.5));
    let mut ranked = vec![];
    let mut offer = |shot: Shot| {
        if &shot == original || ranked.iter().any(|(_, prior)| prior == &shot) {
            return;
        }
        let seen = seen_of(stage, &shot, at, |_| false);
        let Some(face) = seen.iter().find(|s| s.name == shot.of && s.shows_face(1.0)) else { return };
        let same_way = other.is_some_and(|a| gaze(stage, &shot, at).is_some_and(|b| a * b > 0.04));
        let changes = u8::from(shot.angle != original.angle)
            + u8::from(shot.side != original.side)
            + u8::from(shot.size != original.size)
            + u8::from(shot.lens.to_bits() != original.lens.to_bits());
        let turn = face.face_angle.unwrap_or(180.0).round();
        ranked.push(((same_way, changes, turn), shot));
    };
    let angles = [Angle::EyeLevel, Angle::HighAngle, Angle::LowAngle, Angle::GroundLevel, Angle::Overhead];
    let sides = [Side::Front, Side::FrontLeft, Side::FrontRight, Side::Left, Side::Right];
    for angle in angles {
        for side in sides {
            offer(Shot { angle, side, ..original.clone() });
        }
    }
    // A matching reverse can clear a foreground shoulder that fills the wider single.
    if let Some(reply) = reverse
        && matches!(original.size, Size::Medium | Size::MediumClose)
        && reply.size == Size::Close
    {
        for angle in [original.angle, Angle::HighAngle, Angle::Overhead] {
            for side in [Side::Left, Side::Right] {
                offer(Shot { angle, side, size: reply.size, lens: reply.lens, ..original.clone() });
            }
        }
    }
    ranked.sort_by(|((a, b, c), _), ((x, y, z), _)| (a, b).cmp(&(x, y)).then(c.total_cmp(z)));
    ranked.into_iter().map(|(_, shot)| shot).collect()
}

fn instruction(before: &Shot, after: &Shot, samples: usize) -> String {
    let mut fields = Vec::new();
    if before.angle != after.angle {
        fields.push(format!("angle: {}", json!(after.angle)));
    }
    if before.side != after.side {
        fields.push(format!("side: {}", json!(after.side)));
    }
    if before.size != after.size {
        fields.push(format!("size: {}", json!(after.size)));
    }
    if before.lens.to_bits() != after.lens.to_bits() {
        fields.push(format!("lens: {}", after.lens));
    }
    let id = &before.id;
    let change = fields.join(", ");
    let instruction = if before.side != after.side
        && let Some(target) = &before.toward
    {
        format!(
            "Try {change} on “{id}”. Use a direct cut entry with of: {}, toward: {}.",
            json!(before.of),
            json!(target)
        )
    } else {
        format!("Try {change} on “{id}”.")
    };
    format!("{instruction} The face is clear in all {samples} projected samples of the line.")
}

fn protected(shot: &Shot) -> bool {
    shot.image.is_some()
        || shot.over.is_some()
        || !shot.allow.is_empty()
        || !shot.path.is_empty()
        || shot.rig.as_ref().is_some_and(|r| !matches!(r.base, CameraBase::Subject))
}

/// Prioritise the first obstructed single. The script and the caller's observations stay untouched.
pub(crate) fn repair(stage: &Stage<'_>, intents: &[Intent], line: &Blocked, deep: bool, report: &mut Report) {
    let scene = stage.scene();
    let index = line.visit.index;
    let shot = &scene.shots[index];
    let mut ids = BTreeSet::new();
    if !super::ready(intents, report) {
        return;
    }
    if protected(shot) || occurrences(scene).iter().any(|v| v.repeat) || scene.shots.iter().any(|s| !ids.insert(&s.id))
    {
        super::skipped(
            report,
            format!(
                "Keep {} as authored. Choose an unprotected single in a continuous edit to compare angles.",
                shot.id
            ),
        );
        return;
    }
    let range = line.range;
    let Some(baseline) = measure(stage, line.visit, range, &shot.of) else {
        super::skipped(report, format!("No reliable full-line projection for {}. Keep the shot.", shot.id));
        return;
    };
    let before = if intents.len() == report.observations.len() {
        report.observations.clone()
    } else {
        super::observations(stage, intents)
    };
    let prior = OnceCell::new();
    let mut tried = 0;
    for option in choices(stage, index, range[0].midpoint(range[1])) {
        if tried == FINALISTS {
            break;
        }
        let tighter = option.size != shot.size;
        let family = if tighter { "match-reverse" } else { "clear-angle" };
        if report.alternatives.iter().any(|a| a.id == family) {
            continue;
        }
        let mut candidate = scene.clone();
        candidate.shots[index] = option;
        let trial = stage.refilm(&candidate);
        let Some(reading) = measure(&trial, line.visit, range, &shot.of) else { continue };
        if !reading.clear() {
            continue;
        }
        let current = super::observations(&trial, intents);
        if !super::preserves(&current, &before, intents) {
            continue;
        }
        tried += 1;
        if let Some(reason) = super::objection(stage, &trial, &prior) {
            let view = &candidate.shots[index];
            super::skipped(
                report,
                format!(
                    "{} at {} from {} ({} at {} mm) would {reason}.",
                    shot.id,
                    json!(view.angle),
                    json!(view.side),
                    json!(view.size),
                    view.lens
                ),
            );
            continue;
        }
        let note = &mut report.advice[line.note];
        if report.alternatives.is_empty() {
            note.attempt = instruction(shot, &candidate.shots[index], reading.samples);
        }
        let cost = if tighter {
            "Matching the reverse gives less room to the gesture."
        } else {
            "A new angle changes the background and the apparent direction of the gaze."
        };
        let plan =
            Plan::new(candidate, family, "See the speaker past their arm without changing the performance.", cost);
        report.alternatives.push(super::result(scene, plan, &note.beat, &reading, &baseline));
        if !deep || report.alternatives.len() == 2 {
            return;
        }
    }
    if report.alternatives.is_empty() {
        super::skipped(
            report,
            format!("No tested angle cleared the line in {} while preserving the edit. Inspect the gesture.", shot.id),
        );
    }
}
