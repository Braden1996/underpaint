//! Let a shared view establish the cause before offering a cut to a silent response.
pub(super) mod cue;
#[cfg(test)]
mod tests;

use std::cell::OnceCell;

use block_in_facts::{Occurrence, frame_times, occurrences, project};
use block_in_motion::Stage;
use block_in_schema::{Angle, Scene, Shot, Side, Size};
use serde_json::json;

use self::cue::{Cue, Trigger};
use super::face::{Reading, measure};
use crate::{Advice, Intent, Report, observations::round, plans::Plan};

const COST: &str = "The close-up leaves the shared view. Keep the group if the other reactions matter more.";

/// Keep the lens when possible. A shorter focal length lets the camera stand clear of a wall.
fn views(original: &Shot) -> impl Iterator<Item = (Side, f32)> {
    let mut lenses = vec![original.lens];
    lenses.extend([24.0, 18.0].into_iter().filter(|lens| *lens < original.lens));
    [Side::Front, Side::FrontLeft, Side::FrontRight]
        .into_iter()
        .flat_map(move |side| lenses.clone().into_iter().map(move |lens| (side, lens)))
}

/// Match `cut()` on the SDK's millisecond clock. Preserve finer timings in raw scene files.
pub(super) fn duration(from: f32, until: f32) -> f32 {
    let seconds = until - from;
    if [from, until].iter().all(|t| round(*t).to_bits() == t.to_bits()) { round(seconds) } else { seconds }
}

fn split(scene: &Scene, cue: Cue<'_>, side: Side, lens: f32) -> Option<Scene> {
    let index = cue.visit.index;
    let mut next = scene.clone();
    let setup = &mut next.shots[index];
    let id = format!("{}-reaction", setup.id);
    if scene.shots.iter().any(|s| s.id == id) {
        return None;
    }
    setup.seconds = duration(setup.from, cue.cut);
    let reaction = Shot {
        id,
        from: cue.cut,
        seconds: duration(cue.cut, cue.visit.until),
        of: cue.who.to_owned(),
        toward: Some(cue.toward.to_owned()),
        rig: None,
        angle: Angle::EyeLevel,
        size: Size::Close,
        side,
        lens,
        story: None,
        ..setup.clone()
    };
    if frame_times(scene, setup).count() + frame_times(scene, &reaction).count() != cue.visit.frames {
        return None;
    }
    for rule in scene.guide.iter().filter(|g| g.shot.as_ref() == Some(&setup.id)) {
        let mut copy = rule.clone();
        copy.shot = Some(reaction.id.clone());
        next.guide.push(copy);
    }
    next.shots.insert(index + 1, reaction);
    Some(next)
}

/// Recognise only the complete group-to-single edit for native preview. Reconstruct every
/// field, including guide inheritance, from the original scene rather than trusting a label.
pub fn reaction_split(original: &Scene, candidate: &Scene) -> Option<usize> {
    if candidate.shots.len() != original.shots.len() + 1 {
        return None;
    }
    let index = original.shots.iter().zip(&candidate.shots).position(|(a, b)| a != b)?;
    let visits = occurrences(original);
    let single = &candidate.shots[index + 1];
    if !cue::continuous(original, &visits)
        || !views(&original.shots[index]).any(|(s, l)| s == single.side && l.to_bits() == single.lens.to_bits())
    {
        return None;
    }
    let cue = cue::find(original, visits[index])?;
    let expected = split(original, cue, single.side, single.lens)?;
    (expected == *candidate).then_some(index)
}

fn established(stage: &Stage<'_>, visit: Occurrence, cue: Cue<'_>) -> bool {
    let range = [(cue.cut - 0.8).max(visit.from), cue.cut];
    let Some(points) = project(stage, visit, range, |id| id == cue.toward) else { return false };
    let together = points
        .iter()
        .filter(|p| [cue.who, cue.toward].iter().all(|name| p.seen.iter().any(|s| s.name == *name && s.shown > 0.1)));
    together.map(|p| p.weight).sum::<f32>() >= 0.4
}

fn note(cue: Cue<'_>, original: &Shot, close: &Shot, inherited: bool, before: &Reading, after: &Reading) -> Advice {
    let who = cue.who;
    let target = cue.toward;
    let cut = cue.cut;
    let cause = match cue.trigger {
        Trigger::Look => format!("{who} looks at {target}"),
        Trigger::Listener => format!("{target} finishes speaking to {who}"),
        Trigger::Event => format!("{who} reacts to an event involving {target}"),
    };
    let lens = close.lens;
    let mut attempt = format!(
        "End “{}” at {cut} s. Try {{ id: {}, of: {}, toward: {}, until: {}, size: \"close\", side: {}, lens: {lens}, operator: {} }}.",
        original.id,
        json!(close.id),
        json!(who),
        json!(target),
        cue.visit.until,
        json!(close.side),
        json!(close.operator)
    );
    if inherited {
        attempt.push_str(" Give the new shot the same guide settings.");
    }
    Advice {
        code: "reaction-close-up",
        beat: original.id.clone(),
        subject: Some(who.to_owned()),
        scene_seconds: [cut, cue.visit.until],
        evidence: json!({"kind":"projected", "shot": original.id, "trigger":cue.trigger,
            "toward":target, "cut":round(cut), "original":before, "candidate":after}),
        reason: format!(
            "At {cut} s, {cause}. The silent response continues in a group shot. A close-up would give {who}'s face more of the frame."
        ),
        attempt,
        tradeoff: COST.to_owned(),
    }
}

pub(crate) fn review(stage: &Stage<'_>, visits: &[Occurrence], intents: &[Intent], report: &mut Report) {
    let scene = stage.scene();
    let Some(cue) = visits.iter().find_map(|v| cue::find(scene, *v)) else { return };
    if !established(stage, cue.visit, cue) {
        return;
    }
    let index = cue.visit.index;
    let shot = &scene.shots[index];
    let range = [cue.cut, cue.visit.until];
    let Some(before) = measure(stage, cue.visit, range, cue.who) else { return };
    if before.head_height_share >= 0.25 {
        return;
    }
    // A new join can change fitted feet. Solve the new schedule once for every lens and side.
    let Some(base) = split(scene, cue, Side::Front, shot.lens) else { return };
    let solved = stage.refilm(&base);
    let times = occurrences(&base);
    if !established(&solved, times[index], cue) {
        return;
    }
    let prior = OnceCell::new();
    let mut finalists = 0;
    for (side, lens) in views(shot) {
        let mut candidate = base.clone();
        let close = &mut candidate.shots[index + 1];
        close.side = side;
        close.lens = lens;
        let trial = solved.refilm(&candidate);
        if let Some(issue) = block_in_lint::check_view(&trial, &candidate.shots[index + 1]).first() {
            super::skipped(
                report,
                format!(
                    "A close-up of {} from {} at {lens} mm fails {} at {:.2} s. {}",
                    cue.who,
                    json!(side),
                    issue.rule.name(),
                    issue.at,
                    issue.message
                ),
            );
            continue;
        }
        let Some(after) = measure(&trial, times[index + 1], range, cue.who) else { continue };
        if !after.clear() || after.head_height_share < (2.0 * before.head_height_share).max(0.25) {
            continue;
        }
        if !super::preserves(&super::observations(&trial, intents), &report.observations, intents) {
            continue;
        }
        if let Some(reason) = super::objection(stage, &trial, &prior) {
            super::skipped(
                report,
                format!("A close-up of {} from {} at {lens} mm would {reason}.", cue.who, json!(side)),
            );
            finalists += 1;
            if finalists == 4 {
                break;
            }
            continue;
        }
        report.advice.push(note(
            cue,
            shot,
            &candidate.shots[index + 1],
            candidate.guide != scene.guide,
            &before,
            &after,
        ));
        let plan = Plan::new(candidate, "reaction", "See the response after the shared setup.", COST);
        report.alternatives.push(super::result(scene, plan, &shot.id, &after, &before));
        return;
    }
}
