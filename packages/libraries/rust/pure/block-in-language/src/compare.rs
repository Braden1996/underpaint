//! Compare complete proposed edits. Hard requirements are never traded against a profile.
pub(super) mod angle;
pub(super) mod dialogue;
mod face;
pub(super) mod implicit;
pub(super) mod reaction;

use std::cell::OnceCell;
use std::collections::BTreeSet;

use block_in_facts::{occurrences, project};
use block_in_lint::{Finding, Severity, lint_staged};
use block_in_motion::Stage;
use block_in_schema::{
    Attention, CameraMotion, Expect, Preferences, Purpose, Rhythm, Scene, Shot, Variation, Viewpoint,
};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    Intent, Observation, Report, catalogue,
    observations::{ProjectionStats, observe},
    plans::{Plan, generate},
};

#[derive(Debug, Serialize)]
pub struct Alternative {
    pub id: String,
    pub gain: String,
    pub cost: String,
    pub evidence: Value,
    pub operation: Value,
    #[serde(skip)]
    pub scene: Scene,
}

#[derive(Debug, Default, Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
struct Rank {
    intention: u64,
    lost: u64,
    rhythm: u64,
    style: u64,
    genre: u64,
}

fn quarter(x: f32) -> u64 {
    [0.125, 0.375, 0.625, 0.875].iter().map(|t| u64::from(x >= *t)).sum()
}

fn beat_rank(
    intent: &Intent,
    o: &Observation,
    p: &ProjectionStats,
    old: &Observation,
    previous: Option<[u8; 4]>,
) -> Rank {
    let b = &intent.beat;
    let wants = &b.preferences;
    let axes = o.axes(p);
    let [near, speed, _, shared] = axes;
    let (style, genre) = catalogue::preferences(wants, axes);
    let missing = 4 - quarter(p.visible_share);
    let face = 4 - quarter(p.face_share);
    let cut = u64::from(!o.cuts.is_empty());
    let target = match wants.attention {
        Some(Attention::Face) => face,
        Some(Attention::Withhold) => quarter(p.visible_share),
        Some(Attention::Detail) => u64::from(4 - near),
        Some(Attention::Space) => u64::from(near),
        Some(Attention::Action) => {
            let lost = o.contacts.iter().filter(|c| c.missed()).count();
            missing + u64::from(near.saturating_sub(2)) + 4 * u64::try_from(lost).unwrap_or_default()
        }
        None => 0,
    };
    let point = match wants.viewpoint {
        Some(Viewpoint::Single) => 4 - quarter(p.single_share),
        Some(Viewpoint::Shared) => u64::from(4 - shared),
        Some(Viewpoint::Subjective) => 4 - quarter(p.mounted_share),
        Some(Viewpoint::Observer) => u64::from(near.saturating_sub(1)),
        None => 0,
    };
    let motion = match wants.motion {
        Some(CameraMotion::Still) => u64::from(speed),
        Some(CameraMotion::Drift) => u64::from(speed.abs_diff(1)),
        Some(CameraMotion::Surge) => u64::from(4 - speed),
        Some(CameraMotion::Follow) => missing + u64::from(p.subject_travel > 0.1 && p.travel_metres < 0.05),
        None => 0,
    };
    let middle = b.from.midpoint(b.until);
    let first = o.cuts.iter().filter(|t| **t < middle).count();
    let second = o.cuts.len() - first;
    let rhythm = match wants.rhythm {
        Some(Rhythm::Hold) => 4 * cut,
        Some(Rhythm::Fragment) => 4 * (1 - cut),
        Some(Rhythm::Settle) => u64::from(second > first) + u64::from(p.second_half_speed > p.first_half_speed + 0.3),
        Some(Rhythm::Accelerate) => u64::from(second <= first && p.second_half_speed <= p.first_half_speed + 0.3),
        Some(Rhythm::Steady) => u64::from(first.abs_diff(second) > 1),
        None => 0,
    };
    let variation = match (previous, wants.variation) {
        (Some(prior), Some(Variation::Vary)) => u64::from(prior == axes),
        (Some(prior), Some(Variation::Repeat)) => u64::from(prior != axes),
        _ => 0,
    };
    let lost = if wants.attention == Some(Attention::Withhold) {
        0
    } else {
        let listener = p.listener_share.map_or(0, |x| 4 - quarter(x));
        match b.purpose {
            Some(Purpose::Reaction) if wants.attention.is_none() => face,
            Some(Purpose::Exchange) => missing + listener,
            Some(Purpose::Settling) if wants.motion.is_none() => u64::from(speed),
            _ => missing,
        }
    };
    Rank {
        intention: target + point + motion + rhythm + variation,
        lost,
        rhythm: u64::from(o.cuts.len().abs_diff(old.cuts.len()) > 0 && wants.rhythm.is_none()),
        style: u64::from(style),
        genre: u64::from(genre),
    }
}

fn evaluate(intents: &[Intent], current: &[Observation], reference: &[Observation]) -> Option<Rank> {
    let mut total = Rank::default();
    let mut previous = None;
    for ((intent, o), old) in intents.iter().zip(current).zip(reference) {
        let p = o.projected.as_ref()?;
        let rank = beat_rank(intent, o, p, old, previous);
        previous = Some(o.axes(p));
        // Milliseconds keep ranks independent of floating point summation order.
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "duration is nonnegative and capped at a minute for this preference"
        )]
        let duration = (o.seconds() * 1000.0).round().clamp(1.0, 60000.0) as u64;
        total.intention += duration * rank.intention;
        total.lost += duration * rank.lost;
        total.rhythm += duration * rank.rhythm;
        total.style += duration * rank.style;
        total.genre += duration * rank.genre;
    }
    Some(total)
}

fn observations(stage: &Stage<'_>, intents: &[Intent]) -> Vec<Observation> {
    let visits = occurrences(stage.scene());
    intents.iter().map(|intent| observe(stage, &visits, intent)).collect()
}

/// A split inherits any guide entries local to the original shot, in their original order.
fn result(source: &Scene, plan: Plan, beat: &str, evidence: &impl Serialize, baseline: &impl Serialize) -> Alternative {
    let before = &source.shots;
    let after = &plan.scene.shots;
    let same = |shot: &&Shot, other: &[Shot]| other.contains(shot);
    let replace = before.iter().filter(|s| !same(s, after)).collect::<Vec<_>>();
    let with = after.iter().filter(|s| !same(s, before)).collect::<Vec<_>>();
    let mut operation = json!({"kind":"replaceShots","before":replace,"after":with,
        "order":after.iter().map(|s|&s.id).collect::<Vec<_>>()});
    if plan.scene.guide.len() > source.guide.len() {
        operation["appendGuide"] = json!(&plan.scene.guide[source.guide.len()..]);
    }
    Alternative {
        id: plan.family.to_owned(),
        gain: plan.gain.to_owned(),
        cost: plan.cost,
        evidence: json!({"kind":"projected","beat":beat,"original":baseline,"candidate":evidence}),
        operation,
        scene: plan.scene,
    }
}

/// Compare improvements by role and composition. A nearly identical lens change is never a new treatment.
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq)]
struct Treatment {
    subjects: Vec<String>,
    axes: [u8; 4],
    roles: [u64; 3],
    missed: usize,
    cuts: Vec<u32>,
}

fn distinction(o: &Observation) -> Option<Treatment> {
    let p = o.projected.as_ref()?;
    Some(Treatment {
        subjects: o.subjects.clone(),
        axes: o.axes(p),
        roles: [p.face_share, p.single_share, p.listener_share.unwrap_or_default()].map(quarter),
        missed: o.contacts.iter().filter(|c| c.missed()).count(),
        cuts: o.cuts.iter().map(|t| t.to_bits()).collect(),
    })
}

fn supports(family: &str, current: &Observation) -> bool {
    let Some(p) = &current.projected else { return false };
    match family {
        "shared" => p.shared_share >= 0.5,
        "single" => p.single_share >= 0.5,
        "detail" => p.visible_share >= 0.5,
        "follow" | "lead" => p.subject_travel > 0.1 && p.travel_metres > 0.05,
        _ => true,
    }
}

fn preserves(current: &[Observation], before: &[Observation], intents: &[Intent]) -> bool {
    current.iter().zip(before).zip(intents).all(|((new, old), i)| {
        let Some((p, q)) = new.projected.as_ref().zip(old.projected.as_ref()) else {
            return false;
        };
        let wants = &i.beat.preferences;
        if !old.contacts.iter().all(|c| c.kept(&new.contacts)) {
            return false;
        }
        if wants.attention == Some(Attention::Withhold) && p.visible_share > q.visible_share {
            return false;
        }
        if wants.rhythm == Some(Rhythm::Hold) && new.cuts.len() > old.cuts.len() {
            return false;
        }
        let new_rank = beat_rank(i, new, p, old, None);
        let old_rank = beat_rank(i, old, q, old, None);
        new_rank.intention <= old_rank.intention && new_rank.lost <= old_rank.lost
    })
}

fn skipped(report: &mut Report, reason: String) {
    if report.skipped.len() < 8 && !report.skipped.contains(&reason) {
        report.skipped.push(reason);
    }
}

fn promised_faces(scene: &Scene, stage: &Stage<'_>) -> bool {
    let trial = stage.scene();
    let times = occurrences(trial);
    scene.expect.iter().all(|promise| {
        let Expect::ShowsFace { shot, who } = promise else { return true };
        let Some(old) = scene.shots.iter().find(|s| &s.id == shot) else {
            return false;
        };
        let Some(index) = trial.shots.iter().position(|s| &s.id == shot) else {
            return false;
        };
        if old == &trial.shots[index] {
            return true;
        }
        let Some(samples) = project(stage, times[index], [old.from, old.from + old.seconds], |_| false) else {
            return false;
        };
        samples
            .iter()
            .filter(|frame| frame.seen.iter().any(|s| s.name == *who && s.shown >= 0.25 && s.shows_face(0.7)))
            .map(|frame| frame.weight)
            .sum::<f32>()
            >= old.seconds * 0.6
    })
}

fn ready(intents: &[Intent], report: &mut Report) -> bool {
    if intents.len() > 24 || intents.iter().any(|i| !i.conflicts.is_empty()) {
        skipped(
            report,
            "Keep the authored edit. The active intentions conflict or exceed the comparison budget.".to_owned(),
        );
        return false;
    }
    true
}

fn objection(original: &Stage<'_>, trial: &Stage<'_>, prior: &OnceCell<Vec<Finding>>) -> Option<String> {
    if !promised_faces(original.scene(), trial) {
        return Some("risk a required face in its original interval".to_owned());
    }
    lint_staged(trial)
        .iter()
        .find(|f| {
            f.severity == Severity::Error
                || (f.severity == Severity::Warning && !prior.get_or_init(|| lint_staged(original)).contains(f))
        })
        .map(|f| format!("introduce {} for {} at {:.2} s", f.rule.name(), f.who, f.at))
}

pub(super) fn explore(stage: &Stage<'_>, intents: &[Intent], index: usize, deep: bool, report: &mut Report) {
    let scene = stage.scene();
    let intent = &intents[index];
    let b = &intent.beat;
    if !ready(intents, report) {
        return;
    }
    if b.preferences == Preferences::default() && b.purpose.is_none() {
        return;
    }
    let plans = generate(scene, b, deep, &mut report.skipped);
    if plans.is_empty() {
        return;
    }
    let before = if intents.len() == report.observations.len() {
        report.observations.clone()
    } else {
        observations(stage, intents)
    };
    let Some(rank) = evaluate(intents, &before, &before) else {
        skipped(
            report,
            "Some beats lack coverage evidence. Inspect the continuous edit before comparing changes.".to_owned(),
        );
        return;
    };
    let frames = |s: &Scene| occurrences(s).iter().map(|v| v.frames).sum::<usize>();
    let expected = frames(scene);
    let mut ranked = vec![];
    for (order, plan) in plans.into_iter().enumerate() {
        if frames(&plan.scene) != expected {
            skipped(report, format!("{} would alter the frame count after each cut is rounded.", plan.family));
            continue;
        }
        let current = observations(&stage.refilm(&plan.scene), intents);
        let Some(candidate) = evaluate(intents, &current, &before) else { continue };
        if b.preferences.rhythm == Some(Rhythm::Hold) && !current[index].cuts.is_empty() {
            continue;
        }
        if candidate >= rank || candidate.lost > rank.lost {
            continue;
        }
        if !supports(plan.family, &current[index]) || !preserves(&current, &before, intents) {
            continue;
        }
        if distinction(&before[index]) != distinction(&current[index]) {
            ranked.push((candidate, order, plan, current[index].clone()));
        }
    }
    if ranked.is_empty() {
        if deep {
            skipped(report, "Keep the original. No distinct comparison improved the marked beats.".to_owned());
        }
        return;
    }
    ranked.sort_by_key(|(score, n, _, _)| (*score, *n));
    let prior = OnceCell::new();
    let mut seen = BTreeSet::new();
    let mut treatments = BTreeSet::new();
    for (_, _, plan, observed) in ranked {
        let treatment = distinction(&observed);
        if seen.contains(plan.family) || treatments.contains(&treatment) {
            continue;
        }
        if let Some(reason) = objection(stage, &stage.refilm(&plan.scene), &prior) {
            skipped(report, format!("{} would {reason}.", plan.family));
            continue;
        }
        seen.insert(plan.family);
        treatments.insert(treatment);
        report.alternatives.push(result(scene, plan, &b.id, &observed, &before[index]));
        if !deep || report.alternatives.len() >= 2 {
            break;
        }
    }
}
