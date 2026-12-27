//! Only treat a look as a cue when the performance and its framing agree on a target.
#[cfg(test)]
mod tests;

use block_in_facts::{Occurrence, Projection, project, seen_of};
use block_in_schema::{Action, Attention, Performer, Scene, Shot, Side, Size, Viewpoint};
use serde_json::json;

use super::super::angle::gaze;
use super::{Context, Proposal};
use crate::Advice;

/// A face must read on both sides of a cut. Project actual head direction so two
/// cameras on identically named sides need not imply two identical screen looks.
fn bearing(cx: &Context<'_>, shot: &Shot, at: f32) -> Option<f32> {
    let read = seen_of(cx.stage, shot, at, |_| false).iter().any(|s| s.name == shot.of && s.shows_face(0.8));
    read.then(|| gaze(cx.stage, shot, at))?.filter(|x| x.abs() > 0.22)
}

fn facing(cx: &Context<'_>, shot: &Shot, other: &str, cut: f32, toward: f32) -> Option<f32> {
    if shot.seconds < 0.8 || !cx.probe() {
        return None;
    }
    // `toward` supplies a camera axis. Check the actors' actual head bearings too.
    let moment = cx.stage.filmed(shot, cut + toward * 0.2);
    let actor = |name: &str| moment.people.iter().find(|p| p.id == name);
    let (a, b) = (actor(&shot.of)?, actor(other)?);
    if a.face.dot((b.marks.eyes - a.marks.eyes).normalize_or_zero()) <= 0.8 {
        return None;
    }
    let near = bearing(cx, shot, cut + toward * 0.08)?;
    let far = bearing(cx, shot, cut + toward * 0.4)?;
    (near * far > 0.0).then(|| near.midpoint(far))
}

fn partners(scene: &Scene, shot: &Shot, other: &str, at: f32) -> bool {
    let Some(person) = scene.cast.iter().find(|p| p.id == shot.of) else { return false };
    let looks = person.actions.iter().filter_map(|a| {
        let Action::Look { at: name, start, end, .. } = a else { return None };
        (*start <= at && end.is_none_or(|t| t > at)).then_some((*start, name))
    });
    let addressed = person.actions.iter().any(
        |a| matches!(a, Action::Say { to: Some(name), start, end, .. } if name == other && *start <= at && *end > at),
    );
    looks
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or_else(|| shot.toward.as_deref() == Some(other) || addressed, |(_, name)| name == other)
}

fn reverse(cx: &Context<'_>, visit: Occurrence) -> Option<Proposal> {
    let scene = cx.stage.scene();
    let first = scene.shots.get(visit.index.checked_sub(1)?)?;
    let current = &scene.shots[visit.index];
    let cut = current.from;
    if first.of == current.of
        || first.seconds.min(current.seconds) < 0.8
        || !first.moves.is_empty()
        || !first.automatic()
        || !first.allow.is_empty()
        || first.image.is_some()
        || first.over.is_some()
        || !partners(scene, first, &current.of, cut - 0.2)
        || !partners(scene, current, &first.of, cut + 0.2)
    {
        return None;
    }
    let side = match current.side {
        Side::FrontLeft => Side::FrontRight,
        Side::FrontRight => Side::FrontLeft,
        Side::Right => Side::Left,
        Side::Left => Side::Right,
        Side::Front | Side::BackRight | Side::BackLeft | Side::Behind => return None,
    };
    let lead = facing(cx, first, &current.of, cut, -1.0)?;
    let old = facing(cx, current, &first.of, cut, 1.0)?;
    if old * lead < 0.0 {
        return None;
    }
    let shot = Shot { side, ..current.clone() };
    let new = facing(cx, &shot, &first.of, cut, 1.0)?;
    if new * lead >= 0.0 {
        return None;
    }
    // Avoid fixing one join by losing the next.
    if let Some(next) = scene.shots.get(visit.index + 1)
        && next.of == first.of
        && partners(scene, next, &shot.of, visit.until + 0.2)
        && facing(cx, &shot, &next.of, visit.until, -1.0)? * facing(cx, next, &shot.of, visit.until, 1.0)? >= 0.0
    {
        return None;
    }
    let from = &first.of;
    let who = &shot.of;
    let id = &shot.id;
    let direction = if lead > 0.0 { "right" } else { "left" };
    let note = Advice {
        code: "eyeline-match",
        beat: id.clone(),
        subject: Some(who.clone()),
        scene_seconds: [cut - 0.4, cut + 0.4],
        evidence: json!({"kind":"projected","cut":cut,"from":first.id,"to":id,"screenDirection":direction}),
        reason: format!(
            "At {cut:.2} s, {from} and {who} both look screen {direction} across the cut although they face one another."
        ),
        attempt: format!("Try side: {} on “{id}” to make their looks meet across the cut.", json!(side)),
        tradeoff: "Keep both looks going the same way for a deliberate visual rhyme.".to_owned(),
    };
    Some(Proposal {
        shot,
        note,
        gain: "Let the two faces look towards each other across the cut.",
        before: json!({"horizontalGaze":[lead, old]}),
        after: json!({"horizontalGaze":[lead, new]}),
    })
}

/// The actor turns to a stationary detail and stays with it. Ignore quick glances,
/// carried props, interrupted looks and the moving targets of physical action.
fn held(scene: &Scene, visit: Occurrence) -> Option<(&Performer, &str, f32)> {
    let shot = &scene.shots[visit.index];
    let person = scene.cast.iter().find(|p| p.id == shot.of)?;
    let mut looks = person.actions.iter().filter_map(|a| {
        let Action::Look { at, start, end, .. } = a else { return None };
        (visit.from..visit.until).contains(start).then_some((at, *start, *end))
    });
    let (at, start, end) = looks.next()?;
    if looks.next().is_some()
        || start - visit.from < 0.5
        || end.is_some_and(|t| t < visit.until)
        || visit.until - start < 0.5
        || shot.toward.as_ref().is_some_and(|name| name != at)
    {
        return None;
    }
    let target = scene.props.iter().find(|p| p.id == *at)?;
    let handled = scene.cast.iter().flat_map(|p| &p.actions).any(|action| {
        matches!(action,
        Action::Hold { prop, .. } | Action::Open { prop, .. } | Action::Change { prop, .. }
        | Action::Give { prop, .. } | Action::Reach { at: prop, .. } | Action::Strike { at: prop, .. }
            if prop == at)
    });
    if target.on.is_some()
        || target.body.is_some()
        || !target.moves.is_empty()
        || handled
        || target.size.iter().any(|v| *v > 1.0)
    {
        return None;
    }
    Some((person, at, start))
}

fn view(cx: &Context<'_>, visit: Occurrence, shot: &Shot, target: &str) -> Option<Vec<Projection>> {
    if !cx.probe() {
        return None;
    }
    let range = [visit.from, visit.until];
    let about = |name: &str| name == target;
    if &cx.stage.scene().shots[visit.index] == shot {
        return project(cx.stage, visit, range, about);
    }
    let mut candidate = cx.stage.scene().clone();
    candidate.shots[visit.index] = shot.clone();
    project(&cx.stage.refilm(&candidate), visit, range, about)
}

fn reads(point: &Projection, target: &str) -> bool {
    point.seen.iter().any(|s| s.name == target && s.shown >= 0.3 && s.tall >= 0.05)
}

fn clear(points: &[Projection], who: &str) -> bool {
    points.iter().all(|p| p.seen.iter().any(|s| s.name == who && s.shows_face(0.8)))
}

fn prior(cx: &Context<'_>, visit: Occurrence, target: &str) -> Option<bool> {
    // Evidence gets too thin to infer a first appearance in a long sequence.
    if visit.index > 5 {
        return None;
    }
    for &earlier in &cx.visits[..visit.index] {
        let shot = &cx.stage.scene().shots[earlier.index];
        if shot.of == target || view(cx, earlier, shot, target)?.iter().any(|p| reads(p, target)) {
            return Some(true);
        }
    }
    Some(false)
}

fn sides(shot: &Shot) -> impl Iterator<Item = Shot> + '_ {
    [Side::FrontLeft, Side::FrontRight, Side::Front]
        .into_iter()
        .filter(|side| *side != shot.side)
        .map(|side| Shot { side, ..shot.clone() })
}

fn missing(cx: &Context<'_>, visit: Occurrence) -> Option<Proposal> {
    let scene = cx.stage.scene();
    let shot = &scene.shots[visit.index];
    if !matches!(shot.size, Size::Medium | Size::MediumFull | Size::Full)
        || scene
            .film_language
            .as_ref()
            .is_some_and(|l| l.preferences.attention.is_some() || l.preferences.viewpoint == Some(Viewpoint::Single))
    {
        return None;
    }
    let (person, target, start) = held(scene, visit)?;
    let who = &shot.of;
    let id = &shot.id;
    if visit.until - start < 1.0
        || !person.actions.iter().any(|a| matches!(a, Action::Act {start:t, end, ..} if (start..=start+0.6).contains(t) && end.min(visit.until) - t >= 0.7))
        || scene.shots.iter().any(|s| s.of == target || s.rig.as_ref().is_some_and(|r| r.partners().iter().any(|p| p == target)))
    {
        return None;
    }
    let points = view(cx, visit, shot, target)?;
    if points.iter().any(|p| reads(p, target)) || prior(cx, visit, target)? {
        return None;
    }
    for candidate in sides(shot) {
        let trial = view(cx, visit, &candidate, target)?;
        if !clear(&trial, who) || !trial.iter().all(|p| reads(p, target)) {
            continue;
        }
        let at = start.midpoint(visit.until);
        let point = trial.iter().find(|p| p.scene_time >= at)?;
        let x = |name: &str| point.seen.iter().find(|s| s.name == name).map(|s| s.across);
        let between = x(target)? - x(who)?;
        if between.abs() < 0.15 || gaze(cx.stage, &candidate, point.scene_time)? * between < 0.04 {
            continue;
        }
        let note = Advice {
            code: "eyeline-target",
            beat: id.clone(),
            subject: Some(who.clone()),
            scene_seconds: [start, visit.until],
            evidence: json!({"kind":"projected","target":target,"lookAt":start,"shot":id}),
            reason: format!(
                "At {start:.2} s, {who} looks at {target} and reacts. The target is hard to see throughout “{id}”."
            ),
            attempt: format!(
                "Try side: {} on “{id}” to show {target} in the direction of the look.",
                json!(candidate.side)
            ),
            tradeoff: "Leaving the object off screen can build curiosity.".to_owned(),
        };
        return Some(Proposal {
            shot: candidate,
            note,
            gain: "Connect the look with its object in one view.",
            before: json!({"target":target,"samples":points.len(),"visibleSamples":0}),
            after: json!({"target":target,"samples":trial.len(),"visibleSamples":trial.len()}),
        });
    }
    None
}

pub(super) fn eyeline(cx: &Context<'_>, visit: Occurrence) -> Option<Proposal> {
    let scene = cx.stage.scene();
    let shot = &scene.shots[visit.index];
    if !shot.moves.is_empty()
        || scene.film_language.as_ref().is_some_and(|l| {
            matches!(l.preferences.attention, Some(Attention::Withhold | Attention::Action | Attention::Space))
                || matches!(l.preferences.viewpoint, Some(Viewpoint::Shared | Viewpoint::Subjective))
        })
    {
        return None;
    }
    reverse(cx, visit).or_else(|| missing(cx, visit))
}

pub(super) fn reveal(cx: &Context<'_>, visit: Occurrence) -> Option<Proposal> {
    let scene = cx.stage.scene();
    let shot = &scene.shots[visit.index];
    let insert = scene.shots.get(visit.index + 1)?;
    if !shot.moves.is_empty()
        || !matches!(insert.size, Size::Close | Size::ExtremeClose)
        || !insert.allow.is_empty()
        || insert.image.is_some()
        || scene.film_language.as_ref().is_some_and(|l| {
            l.preferences.attention.is_some_and(|a| a != Attention::Face)
                || matches!(l.preferences.viewpoint, Some(Viewpoint::Shared | Viewpoint::Subjective))
        })
    {
        return None;
    }
    let (_, target, start) = held(scene, visit)?;
    if insert.of != target || visit.until - start > 1.5 {
        return None;
    }
    let setup = view(cx, visit, shot, target)?;
    let mut glimpses = setup.iter().filter(|p| p.scene_time < start && reads(p, target));
    let first = glimpses.next()?.scene_time;
    let count = 1 + glimpses.count();
    if count < 2 || prior(cx, visit, target)? {
        return None;
    }
    let next = view(cx, cx.visits[visit.index + 1], insert, target)?;
    if !next.iter().all(|p| reads(p, target)) {
        return None;
    }
    let who = &shot.of;
    let id = &shot.id;
    for candidate in sides(shot) {
        let trial = view(cx, visit, &candidate, target)?;
        if !clear(&trial, who) || trial.iter().any(|p| p.seen.iter().any(|s| s.name == target)) {
            continue;
        }
        let note = Advice {
            code: "reveal-glimpse",
            beat: id.clone(),
            subject: Some(target.to_owned()),
            scene_seconds: [first, visit.until],
            evidence: json!({"kind":"projected","shot":id,"firstTime":first,"lookAt":start,"insert":insert.id}),
            reason: format!(
                "{target} is visible at {first:.2} s, before {who} looks at it at {start:.2} s and the cut to “{}”.",
                insert.id
            ),
            attempt: format!(
                "Try side: {} on “{id}” to save {target} for the insert at {:.2} s.",
                json!(candidate.side),
                visit.until
            ),
            tradeoff: "An earlier glimpse lets the audience know more than the character.".to_owned(),
        };
        return Some(Proposal {
            shot: candidate,
            note,
            gain: "Let the look motivate the first clear view of the detail.",
            before: json!({"target":target,"samples":setup.len(),"visibleBeforeLook":count}),
            after: json!({"target":target,"samples":trial.len(),"visibleBeforeLook":0}),
        });
    }
    None
}
