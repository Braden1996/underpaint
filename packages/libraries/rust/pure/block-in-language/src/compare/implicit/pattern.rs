//! Compare compositions only when the performance gives a reason to vary or recall one.
#[cfg(test)]
mod tests;

use block_in_facts::{Occurrence, seen_of};
use block_in_schema::{Action, Attention, Operator, Scene, Shot, Size, Variation, Viewpoint};
use serde::Serialize;
use serde_json::json;

use super::{Context, Proposal, available};
use crate::{Advice, observations::round};

/// Height of the subject relative to the picture, position of its visible centre and
/// horizontal turn. A close-up can have a projected body height greater than one.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
struct Frame {
    height_share: f32,
    across: f32,
    up: f32,
    turn: f32,
}

impl Frame {
    fn matches(self, other: Self) -> bool {
        let height = self.height_share.max(other.height_share);
        (self.height_share - other.height_share).abs() < height * 0.18
            && (self.across - other.across).abs() < 0.15
            && (self.up - other.up).abs() < 0.15
            && (self.turn - other.turn).abs() < 15.0
    }

    fn differs(self, other: Self) -> bool {
        let height = self.height_share.max(other.height_share);
        (self.height_share - other.height_share).abs() > height * 0.35 || (self.turn - other.turn).abs() > 30.0
    }
}

fn frame(cx: &Context<'_>, shot: &Shot) -> Option<Frame> {
    if !cx.probe() {
        return None;
    }
    let sample = |portion: f32| {
        let at = shot.seconds.mul_add(portion, shot.from);
        let all = seen_of(cx.stage, shot, at, |id| id == shot.of);
        let one = all.iter().find(|s| s.name == shot.of)?;
        if one.shown < 0.1
            || one.person && !one.shows_face(0.8)
            || all.iter().any(|s| s.name != shot.of && s.person && s.shown > 0.15)
        {
            return None;
        }
        Some(Frame {
            height_share: round(one.tall),
            across: round(one.across),
            up: round(one.up),
            turn: round(one.turned?),
        })
    };
    let middle = sample(0.5)?;
    (middle.matches(sample(0.1)?) && middle.matches(sample(0.9)?)).then_some(middle)
}

fn portrait(shot: &Shot) -> bool {
    shot.moves.is_empty()
        && matches!(shot.operator, Operator::Locked | Operator::Tripod)
        && shot.toward.is_none()
        && shot.seconds >= 0.7
}

fn dialogue(scene: &Scene, from: f32, until: f32) -> bool {
    scene
        .cast
        .iter()
        .flat_map(|p| &p.actions)
        .any(|a| matches!(a, Action::Say { start, end, .. } if *start < until && *end > from))
}

/// A distinctly longer silent performance in a run of similar singles. Keep a regular
/// sequence of portraits intact, and leave returning subjects to the callback check.
pub(super) fn variety(cx: &Context<'_>, visit: Occurrence) -> Option<Proposal> {
    let scene = cx.stage.scene();
    let current = &scene.shots[visit.index];
    let [first, second] = &scene.shots[visit.index.checked_sub(2)?..visit.index] else { return None };
    let prefs = scene.film_language.as_ref().map(|l| &l.preferences);
    let alike = |shot: &Shot| {
        portrait(shot)
            && shot.angle == current.angle
            && shot.side == current.side
            && shot.size == current.size
            && shot.operator == current.operator
    };
    if !portrait(current)
        || !alike(first)
        || !alike(second)
        || first.of == second.of
        || current.seconds < first.seconds.max(second.seconds) * 1.6
        || scene.shots[..visit.index].iter().any(|s| s.of == current.of)
        || prefs.is_some_and(|p| {
            p.viewpoint.is_some_and(|v| v != Viewpoint::Single) || p.attention.is_some_and(|a| a != Attention::Face)
        })
        || !cx.visits[visit.index - 2..visit.index].iter().all(|v| available(scene, *v))
    {
        return None;
    }
    let size = match current.size {
        Size::Full | Size::MediumFull => Size::Medium,
        Size::Medium => Size::MediumClose,
        Size::Wide | Size::Establishing | Size::MediumClose | Size::Close | Size::ExtremeClose => return None,
    };
    let actor = scene.cast.iter().find(|p| p.id == current.of)?;
    let sustained = actor.actions.iter().any(|a| {
        matches!(a, Action::Act { start, end, .. }
        if end.min(visit.until) - start.max(visit.from) >= current.seconds * 0.6)
    });
    let busy = actor.actions.iter().any(|a| {
        let (start, end) = a.time();
        start < visit.until && (start >= visit.from || end > visit.from) && !matches!(a, Action::Act { .. })
    });
    if !sustained
        || busy
        || dialogue(scene, first.from, visit.until)
        || ![first, second].iter().all(|s| scene.cast.iter().any(|p| p.id == s.of))
    {
        return None;
    }
    let before = frame(cx, current)?;
    let a = frame(cx, first)?;
    let b = frame(cx, second)?;
    if !a.matches(b) || !before.matches(a) || !before.matches(b) {
        return None;
    }
    let shot = Shot { size, ..current.clone() };
    let after = frame(cx, &shot)?;
    if after.height_share < before.height_share * 1.3 {
        return None;
    }
    let note = Advice {
        code: "shot-variety",
        beat: current.id.clone(),
        subject: Some(actor.id.clone()),
        scene_seconds: [visit.from, visit.until],
        evidence: json!({"kind":"projected","shots":[first.id,second.id,current.id],
            "seconds":[first.seconds,second.seconds,current.seconds],"frames":[a,b,before],"candidate":after}),
        reason: format!(
            "At {:.2} s, {} gets a longer silent hold in much the same framing as {} and {}.",
            visit.from, actor.id, first.of, second.of
        ),
        attempt: format!(
            "Try size: {} on “{}” to give the longer performance more space in the picture.",
            json!(size),
            current.id
        ),
        tradeoff: "Keep the matching portraits if the audience should weigh everyone equally.".to_owned(),
    };
    Some(Proposal {
        shot,
        note,
        gain: "Bring the longer performance closer.",
        before: json!(before),
        after: json!(after),
    })
}

/// The change must have completed between the views. The prose of a shot supplies no evidence.
fn change(scene: &Scene, previous: &Shot, current: &Shot) -> Option<(&'static str, f32)> {
    let between = |start: f32, end: f32| previous.from + previous.seconds <= start && end <= current.from;
    if let Some(p) = scene.cast.iter().find(|p| p.id == current.of)
        && matches!(previous.size, Size::Full | Size::MediumFull | Size::Medium)
        && let Some(wear) = p.outfits.iter().rev().find(|o| between(o.start, o.end))
    {
        let costume = |at| {
            let outfit = p.worn_at(at);
            let version = outfit.number.checked_sub(1).map_or(&p.is, |i| &p.outfits[i].is);
            (version, outfit.look, outfit.image, outfit.wears)
        };
        if costume(previous.from) != costume(current.from) {
            return Some(("outfit change", wear.end));
        }
    }
    if matches!(previous.size, Size::Wide | Size::Full)
        && let Some(place) = scene.scenery_at(current.from)
        && between(place.start, place.end)
        && let Some(then) = scene.scenery_at(previous.from)
        && (&place.is, &place.look, &place.sky, &place.image) != (&then.is, &then.look, &then.sky, &then.image)
    {
        return Some(("change of setting", place.end));
    }
    scene.cast.iter().flat_map(|p| &p.actions).find_map(|a| {
        let (Action::Open { prop, start, end, .. } | Action::Change { prop, start, end, .. }) = a else { return None };
        (*prop == current.of && between(*start, *end)).then_some(("prop change", *end))
    })
}

pub(super) fn callback(cx: &Context<'_>, visit: Occurrence) -> Option<Proposal> {
    let scene = cx.stage.scene();
    let current = &scene.shots[visit.index];
    if visit.index < 2
        || !portrait(current)
        || scene.film_language.as_ref().is_some_and(|l| {
            let p = &l.preferences;
            p.variation == Some(Variation::Vary)
                || p.attention.is_some()
                || p.viewpoint.is_some_and(|v| v != Viewpoint::Single)
        })
    {
        return None;
    }
    let index = scene.shots[..visit.index].iter().rposition(|s| s.of == current.of)?;
    let prior = &scene.shots[index];
    if index + 1 == visit.index
        || !portrait(prior)
        || prior.operator != current.operator
        || !available(scene, cx.visits[index])
        || prior.size == current.size && prior.angle == current.angle && prior.side == current.side
    {
        return None;
    }
    let (what, when) = change(scene, prior, current)?;
    if dialogue(scene, visit.from, visit.until) || dialogue(scene, prior.from, prior.from + prior.seconds) {
        return None;
    }
    let reference = frame(cx, prior)?;
    let before = frame(cx, current)?;
    if !before.differs(reference) {
        return None;
    }
    let shot = Shot { size: prior.size, side: prior.side, lens: prior.lens, angle: prior.angle, ..current.clone() };
    let after = frame(cx, &shot)?;
    if !after.matches(reference) {
        return None;
    }
    let note = Advice {
        code: "visual-callback",
        beat: current.id.clone(),
        subject: Some(current.of.clone()),
        scene_seconds: [visit.from, visit.until],
        evidence: json!({"kind":"projected","referenceShot":prior.id,"change":what,"changedAt":when,
            "reference":reference,"original":before,"candidate":after}),
        reason: format!(
            "At {:.2} s, {} returns after the {what} at {when:.2} s. The earlier framing would let us compare the two views.",
            visit.from, current.of
        ),
        attempt: format!(
            "Recall “{}” on “{}” with size: {}, side: {}, angle: {}, lens: {}.",
            prior.id,
            current.id,
            json!(shot.size),
            json!(shot.side),
            json!(shot.angle),
            shot.lens
        ),
        tradeoff: "A different composition can make the change feel like a new beginning.".to_owned(),
    };
    Some(Proposal {
        shot,
        note,
        gain: "Make the change easier to compare.",
        before: json!(before),
        after: json!(after),
    })
}
