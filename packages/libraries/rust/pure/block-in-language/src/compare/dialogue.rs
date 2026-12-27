//! A listener's action carries across a cut on the first word of an addressed line.
//! Compare a later picture cut. The audio and the performance keep their original times.
use std::cell::OnceCell;

use block_in_facts::{Occurrence, frame_times, occurrences};
use block_in_motion::Stage;
use block_in_schema::{Action, Attention, Direction, Operator, Rhythm, Scene, Variation, Viewpoint};
use serde_json::json;

use super::{face::measure, reaction};
use crate::{
    Advice, Intent, Report,
    plans::{Plan, recut_constraint},
};

const COST: &str = "You hear the first words offscreen. Cut on the line if identifying the speaker matters more.";

#[derive(Clone, Copy)]
struct Join {
    index: usize,
    cut: f32,
    end: f32,
}

/// A picture cut can move only between two uninterrupted, unprotected static singles.
fn find(scene: &Scene, index: usize) -> Option<Join> {
    let pair = scene.shots.get(index..=index + 1)?;
    let (first, reply) = (&pair[0], &pair[1]);
    let at = reply.from;
    let until = reply.from + reply.seconds;
    if first.of == reply.of
        || first.seconds < 0.7
        || reply.seconds < 1.2
        || first.toward.as_ref().is_some_and(|id| *id != reply.of)
        || reply.toward.as_ref().is_some_and(|id| *id != first.of)
        || pair.iter().any(|s| {
            !s.moves.is_empty()
                || s.over.is_some()
                || !matches!(s.operator, Operator::Locked | Operator::Tripod)
                || recut_constraint(scene, s).is_some()
                || scene.expect.iter().any(|e| e.shot() == Some(&s.id))
        })
        || scene.film_language.as_ref().is_some_and(|l| {
            let p = &l.preferences;
            p.attention.is_some_and(|a| a != Attention::Face)
                || p.viewpoint.is_some_and(|v| v != Viewpoint::Single)
                || p.variation == Some(Variation::Repeat)
                || matches!(p.rhythm, Some(Rhythm::Accelerate | Rhythm::Fragment | Rhythm::Hold))
                || l.beats.iter().any(|b| b.from < until && b.until > first.from)
        })
    {
        return None;
    }
    let hear = scene.cast.iter().find(|p| p.id == first.of)?;
    let say = scene.cast.iter().find(|p| p.id == reply.of)?;
    let line = say.actions.iter().find(|a| {
        matches!(a, Action::Say {to:Some(to), start, ..}
        if to == &hear.id && (*start-at).abs() <= 0.15)
    })?;
    let end = line.time().1.min(until);
    let response = hear.actions.iter().find(|a| {
        matches!(a, Action::Act {start,end:stop,..}
        if *start <= at - 0.15 && *stop >= at + 0.45 && *stop <= end - 0.7)
    })?;
    let cut = response.time().1;
    if cut - at > 2.5 {
        return None;
    }
    // Never move across a second performance, a contact or a timed promise.
    let overlaps = |start, stop| if start < at { stop > at } else { start < cut };
    let other = scene.cast.iter().flat_map(|p| &p.actions).any(|a| {
        let (start, stop) = a.time();
        overlaps(start, stop) && !std::ptr::eq(a, response) && !std::ptr::eq(a, line)
    });
    if other
        || scene.causes.iter().any(|c| (at..cut).contains(&c.at))
        || scene.direction.iter().any(|d| match d {
            Direction::OnCamera { who } => *who == say.id,
            Direction::Carry { start, end, .. } | Direction::Support { start, end, .. } => overlaps(*start, *end),
            Direction::Assist { .. }
            | Direction::Fixed { .. }
            | Direction::Cast { .. }
            | Direction::RunThrough { .. } => false,
        })
    {
        return None;
    }
    Some(Join { index, cut, end })
}

fn shift(scene: &Scene, join: Join) -> Option<Scene> {
    let mut trial = scene.clone();
    let range = join.index..=join.index + 1;
    let [a, b] = &mut trial.shots[range.clone()] else { return None };
    a.seconds = reaction::duration(a.from, join.cut);
    b.seconds = reaction::duration(join.cut, b.from + b.seconds);
    b.from = join.cut;
    let times = |s: &Scene| {
        s.shots[range.clone()]
            .iter()
            .flat_map(|shot| frame_times(s, shot).map(move |t| shot.from + t))
            .collect::<Vec<_>>()
    };
    let (old, new) = (times(scene), times(&trial));
    let tolerance = 0.5 / f32::from(scene.fps.max(1));
    (old.len() == new.len() && old.iter().zip(new).all(|(a, b)| (a - b).abs() <= tolerance)).then_some(trial)
}

/// Recognise the precise displacement for the per-frame verifier, including all commitments.
pub fn dialogue_shift(original: &Scene, candidate: &Scene) -> Option<usize> {
    if original.shots.len() != candidate.shots.len() {
        return None;
    }
    let index =
        original.shots.iter().zip(&candidate.shots).position(|(a, b)| a.seconds.to_bits() != b.seconds.to_bits())?;
    let join = find(original, index)?;
    (reaction::cue::continuous(original, &occurrences(original)) && shift(original, join)? == *candidate)
        .then_some(index)
}

pub(super) fn review(stage: &Stage<'_>, visits: &[Occurrence], intents: &[Intent], report: &mut Report) {
    // A poor view at one join need not prevent a useful hold at the next.
    for join in visits.iter().filter_map(|v| find(stage.scene(), v.index)).take(3) {
        compare(stage, visits, intents, report, join);
        if !report.alternatives.is_empty() {
            break;
        }
    }
}

fn compare(stage: &Stage<'_>, visits: &[Occurrence], intents: &[Intent], report: &mut Report, join: Join) {
    let scene = stage.scene();
    let index = join.index;
    let first = &scene.shots[index];
    let reply = &scene.shots[index + 1];
    let (listener, speaker) = (&first.of, &reply.of);
    let cut = join.cut;
    let span = [reply.from, cut];
    let Some(before) = measure(stage, visits[index + 1], span, listener) else { return };
    if before.clear_samples * 2 >= before.samples {
        return;
    }
    let Some(candidate) = shift(scene, join) else { return };
    let trial = stage.refilm(&candidate);
    let times = occurrences(&candidate);
    let Some(after) = measure(&trial, times[index], span, listener) else { return };
    if !after.clear()
        || !measure(&trial, times[index + 1], [cut, join.end], speaker).is_some_and(|r| r.clear())
        || !super::preserves(&super::observations(&trial, intents), &report.observations, intents)
    {
        return;
    }
    if let Some(reason) = super::objection(stage, &trial, &OnceCell::new()) {
        super::skipped(report, format!("Holding on {listener} until {cut} s would {reason}."));
        return;
    }
    let note = Advice {
        code: "listener-hold",
        beat: first.id.clone(),
        subject: Some(listener.clone()),
        scene_seconds: span,
        evidence: json!({"kind":"projected","speaker":speaker,"original":before,"candidate":after}),
        reason: format!(
            "At {} s the picture cuts to {speaker} as they start speaking. {listener}'s response lasts until {cut} s.",
            reply.from
        ),
        attempt: format!(
            "On “{}” set until: {cut}. Start “{}” there and keep its end at {} s. Leave the line where it is.",
            first.id,
            reply.id,
            reply.from + reply.seconds
        ),
        tradeoff: COST.to_owned(),
    };
    let plan = Plan::new(candidate, note.code, "Let the listener finish the response under the first words.", COST);
    report.alternatives.push(super::result(scene, plan, &note.beat, &after, &before));
    report.advice.push(note);
}
