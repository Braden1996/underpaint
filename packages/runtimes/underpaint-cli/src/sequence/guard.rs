//! Hard constraints are separate from the ranking. A cheap score is never permission to export.
use block_in_lint::{Finding, Rule, Severity};
use block_in_schema::{Action, Scene};
use serde_json::{Value, json};

use crate::improve::Tape;
use crate::kinematics::{Check, Evidence, Trace};

pub(super) fn n(value: usize) -> f64 {
    f64::from(u32::try_from(value).unwrap_or(u32::MAX))
}

fn loss(trace: &Trace, limit: f32) -> f64 {
    // Pay for both frequency and severity, with a small reward for a reliably quiet stance.
    let sum = trace
        .0
        .values()
        .map(|v| {
            let ratio = f64::from(v / limit).min(8.0);
            0.08 * ratio.min(1.0) + (ratio - 1.0).max(0.0) + if ratio > 1.0 { 1.0 } else { 0.0 }
        })
        .sum::<f64>();
    sum / n(trace.0.len()).max(1.0)
}

pub(super) fn body_cost(evidence: &Evidence) -> f64 {
    evidence
        .0
        .iter()
        .filter(|(k, _)| !matches!(k.check, Check::Roll | Check::Pole))
        .map(|(key, t)| loss(t, key.check.limit()))
        .sum()
}

pub(super) fn physical(old: &Evidence, next: &Evidence, camera: bool) -> Result<(), String> {
    if old.1 != next.1 {
        return Err("simulated interactions changed".into());
    }
    for (key, from) in &old.0 {
        if !camera && matches!(key.check, Check::Roll | Check::Pole) {
            continue;
        }
        let Some(to) = next.0.get(key) else { return Err(format!("lost {:?} samples for {}", key.check, key.who)) };
        let limit = key.check.limit();
        let fail = |detail: &str| {
            format!(
                "{} {:?} in shot {} {detail} ({} to {} flags, {:.3} to {:.3} peak, {} to {} samples)",
                key.who,
                key.check,
                key.shot + 1,
                from.flags(limit),
                to.flags(limit),
                from.peak().1,
                to.peak().1,
                from.0.len(),
                to.0.len()
            )
        };
        // Stance timing can move. Other checks must retain the exact clocks. Roll excludes pole frames.
        match key.check {
            Check::Plant | Check::Slip | Check::Skid | Check::Paw => {
                if to.0.len() * 3 < from.0.len() * 2 {
                    return Err(fail("insufficient stance coverage"));
                }
            }
            Check::Roll => {}
            Check::Contact
            | Check::Drive
            | Check::Floor
            | Check::Pole
            | Check::Snap
            | Check::Dig
            | Check::Sink
            | Check::Flight => {
                if !from.0.keys().eq(to.0.keys()) {
                    return Err(fail("changed sampling"));
                }
            }
        }
        let strict = matches!(key.check, Check::Contact | Check::Drive | Check::Floor | Check::Roll | Check::Pole);
        if strict && to.0.iter().any(|(frame, v)| *v > limit && from.0.get(frame).is_none_or(|old| *old <= limit)) {
            return Err(fail("moved a fault onto a clean frame"));
        }
        if to.flags(limit) > from.flags(limit)
            || to.peak().1 > from.peak().1.max(limit) * (if strict { 1.0 } else { 1.05 }) + 0.001
            || (to.flags(limit) > 0 && loss(to, limit) > loss(from, limit) + 0.002)
        {
            return Err(fail("regressed"));
        }
    }
    for (key, trace) in &next.0 {
        if !old.0.contains_key(key) && trace.flags(key.check.limit()) > 0 {
            return Err(format!("new {:?} risk for {}", key.check, key.who));
        }
    }
    Ok(())
}

/// The recorded-stride warning reports the peak anywhere in the walk (including
/// preparation and follow-through). A better match can move that peak inside this window.
fn same_beat(scene: &Scene, old: &Finding, next: &Finding) -> bool {
    if next.rule != Rule::ForcedStep {
        return (old.at - next.at).abs() <= 0.25;
    }
    scene.cast.iter().filter(|p| p.id == next.who).flat_map(|p| &p.actions).any(|action| {
        let Action::Walk { start, end, .. } = action else { return false };
        let window = (start - 0.3)..=(end + 0.2);
        window.contains(&old.at) && window.contains(&next.at)
    })
}

pub(super) fn findings(scene: &Scene, before: &[Finding], next: &[Finding]) -> Result<(), String> {
    let mut remaining = before.to_vec();
    for item in next.iter().filter(|f| f.severity != Severity::Suggestion) {
        let acceptable = |old: &Finding| {
            old == item
                || (item.severity == Severity::Warning
                    && old.severity == item.severity
                    && old.rule == item.rule
                    && matches!(
                        item.rule,
                        Rule::ForcedStep | Rule::SeemsToFloat | Rule::HardMoment | Rule::CrowdedShot
                    )
                    && old.who == item.who
                    && same_beat(scene, old, item)
                    && old.limit == item.limit
                    && old.measured.zip(item.measured).is_none_or(|(a, b)| b <= a + 0.001))
        };
        let Some(index) = remaining.iter().position(acceptable) else {
            return Err(format!("{} at {:.3} s, {}: {}", item.who, item.at, item.rule.name(), item.message));
        };
        remaining.remove(index);
    }
    Ok(())
}

pub(super) fn summary(tape: &Tape) -> Value {
    let mut risk_frames = vec![];
    let mut flags = 0;
    let mut borders = 0;
    let mut readable = 0;
    for (i, subjects) in tape.iter().enumerate() {
        if subjects.iter().any(|s| !s.risks.is_empty()) {
            risk_frames.push(i);
        }
        for s in subjects {
            flags += s.risks.len();
            borders += usize::from(s.touches_border);
            readable += usize::from(s.visible_pixels >= 8 && s.visible_fraction.is_some_and(|v| v >= 0.25));
        }
    }
    json!({"frames":tape.len(),"flagged_frames":risk_frames,"risks":flags,"border_touches":borders,"readable_samples":readable})
}

pub(super) fn picture(before: &Tape, after: &Tape) -> Result<(), String> {
    if before.len() != after.len() {
        return Err("duration changed".into());
    }
    for (i, (a, b)) in before.iter().zip(after).enumerate() {
        if a.len() != b.len() {
            return Err(format!("subject set changed at {i}"));
        }
        for (was, now) in a.iter().zip(b) {
            if !now.keeps_readable(was) {
                return Err(format!(
                    "{} at frame {i}, {:?} to {:?}, share {:.4} to {:.4}, visible {:.3} to {:.3}",
                    was.name,
                    was.risks,
                    now.risks,
                    was.frame_share,
                    now.frame_share,
                    was.visible_fraction.unwrap_or_default(),
                    now.visible_fraction.unwrap_or_default()
                ));
            }
        }
    }
    Ok(())
}
