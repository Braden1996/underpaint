//! Distinguish missing the moment of contact from missing the approach that explains it.
use block_in_facts::{ActionMark, ActionTrack, Occurrence, camera, frame_times, hides, seen_of};
use block_in_motion::Stage;
use block_in_schema::{Action, Angle, Attention, Hand, Rhythm, Scene, Shot, Side, Size, Spot, Viewpoint};
use serde_json::json;

use super::{Context, Proposal};
use crate::{Advice, plans::group};

#[cfg(test)]
mod tests;

struct Exchange<'a> {
    actor: &'a str,
    other: &'a str,
    action: &'a Action,
    at: f32,
}

impl<'a> Exchange<'a> {
    fn partner(&self, shot: &Shot) -> &'a str {
        if shot.of == self.actor { self.other } else { self.actor }
    }
}

fn exchange<'a>(scene: &'a Scene, shot: &Shot, visit: Occurrence) -> Option<Exchange<'a>> {
    scene
        .cast
        .iter()
        .flat_map(|p| {
            p.actions.iter().filter_map(move |action| {
                let (at, end) = action.time();
                if !(visit.from..visit.until).contains(&at) {
                    return None;
                }
                let (Action::Give { to: other, .. }
                | Action::Strike { at: other, .. }
                | Action::Reach { at: other, spot: Spot::Wrist | Spot::Hand, .. }) = action
                else {
                    return None;
                };
                if matches!(action, Action::Reach { .. }) && end - at < 0.25 {
                    return None;
                }
                if (shot.of != p.id && shot.of != *other) || !scene.cast.iter().any(|person| person.id == *other) {
                    return None;
                }
                Some(Exchange { actor: &p.id, other, action, at })
            })
        })
        .min_by(|a, b| a.at.total_cmp(&b.at))
}

fn reserved(scene: &Scene, shot: &Shot, visit: Occurrence, event: Option<&Exchange<'_>>) -> bool {
    !shot.moves.is_empty()
        || shot.toward.as_ref().is_some_and(|id| event.is_none_or(|e| id != e.partner(shot)))
        || scene.film_language.as_ref().is_some_and(|l| {
            let p = &l.preferences;
            matches!(p.attention, Some(Attention::Face | Attention::Detail))
                || p.viewpoint == Some(Viewpoint::Single)
                || p.rhythm == Some(Rhythm::Fragment)
        })
        || scene
            .cast
            .iter()
            .flat_map(|p| &p.actions)
            .any(|a| matches!(a, Action::Say { start, end, .. } if *start < visit.until && *end > visit.from))
}

fn shared(shot: &Shot, other: &str) -> (Shot, String) {
    let edit =
        format!("Try of: [{}, {}] on “{}”. Omit size, side, angle and toward.", json!(shot.of), json!(other), shot.id);
    (group(shot.clone(), other), edit)
}

fn wider(shot: &Shot, size: Size) -> (Shot, String) {
    let edit = format!("Try size: {} on “{}”.", json!(size), shot.id);
    (Shot { size, ..shot.clone() }, edit)
}

fn choices(old: &Shot, event: Option<&Exchange<'_>>) -> Vec<(Shot, String)> {
    let Some(e) = event else {
        // A looser insert may be enough to keep a falling object's impact in frame.
        let mut options = Vec::new();
        if old.size == Size::ExtremeClose {
            options.push(wider(old, Size::Close));
        }
        options.push(wider(old, Size::Wide));
        return options;
    };
    let partner = e.partner(old);
    let side =
        if matches!(old.side, Side::Right | Side::FrontRight | Side::BackRight) { Side::Right } else { Side::Left };
    let shot =
        Shot { size: Size::MediumFull, side, angle: Angle::EyeLevel, toward: Some(partner.to_owned()), ..old.clone() };
    let edit = format!(
        "Try size: \"medium full\", side: {}, toward: {}, angle: \"eye level\" on “{}”.",
        json!(side),
        json!(partner),
        old.id
    );
    vec![(shot, edit), shared(old, partner)]
}

fn tracked<'a>(marks: &'a [ActionMark], event: Option<&Exchange<'_>>, at: f32) -> Option<&'a ActionMark> {
    marks.iter().find(|m| {
        if let Some(e) = event {
            matches!(e.action, Action::Reach { hand, .. } if m.hand == Some(*hand))
                && m.who == e.actor
                && m.with == e.other
                && matches!(m.kind, "hand" | "wrist")
        } else {
            m.time.to_bits() == at.to_bits() && matches!(m.kind, "break" | "tear" | "hit")
        }
    })
}

fn reason(at: f32, kind: &str, actor: &str, other: &str, prop: Option<&str>) -> String {
    let moment = if let Some(item) = prop {
        format!("{actor} passing {item} to {other}")
    } else if matches!(kind, "wrist" | "hand") {
        format!("{actor} reaching for {other}’s {kind}")
    } else if kind == "strike" {
        format!("{actor} striking {other}")
    } else {
        format!("the {kind} where {actor} meets {other}")
    };
    format!("At {at:.2}s the camera misses {moment}.")
}

/// An instant belongs to the nearest scheduled frame of its shot. A sustained
/// grip can only be measured from the first frame inside its active interval.
pub(super) fn physical(cx: &Context<'_>, visit: Occurrence) -> Option<Proposal> {
    let scene = cx.stage.scene();
    let old = &scene.shots[visit.index];
    let event = exchange(scene, old, visit);
    if (event.is_none() && !scene.props.iter().any(|p| p.body.is_some())) || reserved(scene, old, visit, event.as_ref())
    {
        return None;
    }
    let track = ActionTrack::new(cx.stage, std::slice::from_ref(&visit), &old.of, [visit.from, visit.until]);
    let at = event.as_ref().map(|e| e.at).or_else(|| track.events().next())?;
    let grip = event.as_ref().is_some_and(|e| matches!(e.action, Action::Reach { .. }));
    let (index, time) = frame_times(scene, old)
        .map(|offset| visit.from + offset)
        .enumerate()
        .filter(|(_, time)| !grip || *time >= at)
        .min_by(|(_, a), (_, b)| (*a - at).abs().total_cmp(&(*b - at).abs()))?;
    let frame = visit.first + index;
    if !cx.probe() {
        return None;
    }
    let moment = cx.stage.filmed(old, time);
    let marks = track.marks(cx.stage, &moment, frame, time);
    let landmark = tracked(&marks, event.as_ref(), at);
    let mut points = vec![];
    let mut prop = None;
    let palm = |id: &str, hand: Hand| {
        let person = moment.people.iter().find(|p| p.id == id)?;
        Some(person.hands[usize::from(hand == Hand::Right)])
    };
    let (actor, other, kind) = if let Some(e) = &event
        && let Action::Give { hand, prop: item, .. } = e.action
    {
        let giver = cx.stage.held().find(|h| h.who == e.actor && h.prop == item && h.end.to_bits() == at.to_bits())?;
        points.extend([palm(e.actor, giver.hand)?, palm(e.other, *hand)?]);
        prop = Some(item.as_str());
        (e.actor, e.other, "handover")
    } else if let Some(e) = &event
        && let Action::Strike { hand, .. } = e.action
    {
        // The tip of a held weapon needn't be at the palm.
        if cx.stage.held().any(|h| h.who == e.actor && h.hand == *hand && (h.start..h.end).contains(&at)) {
            return None;
        }
        points.push(palm(e.actor, *hand)?);
        (e.actor, e.other, "strike")
    } else {
        let mark = landmark?;
        (mark.who.as_str(), mark.with.as_str(), mark.kind)
    };
    let visible = |shot: &Shot| {
        let view = camera(cx.stage, shot, time)?;
        if let Some(mark) = landmark {
            return Some(mark.in_view(&moment, &view));
        }
        let seen = seen_of(cx.stage, shot, time, |id| Some(id) == prop);
        let target = prop.unwrap_or(other);
        Some(
            seen.iter().any(|s| s.name == target && s.shown > 0.1)
                && points.iter().all(|&point| {
                    let image = view.project(point);
                    image.z > 0.1
                        && image.x.abs() < 1.0
                        && image.y.abs() < 1.0
                        && hides(&moment, actor, view.eye, point).is_none_or(|id| id == other || Some(id) == prop)
                }),
        )
    };
    if visible(old)? {
        return None;
    }
    for (shot, attempt) in choices(old, event.as_ref()) {
        if !cx.probe() {
            return None;
        }
        if !visible(&shot)? {
            continue;
        }
        let measure = |shown| json!({"contact":kind,"who":actor,"with":other,"prop":prop,"contactAt":at,"filmFrame":frame,"inView":shown});
        let note = Advice {
            code: "contact-coverage",
            subject: Some(old.of.clone()),
            beat: old.id.clone(),
            scene_seconds: [visit.from, visit.until],
            evidence: measure(false),
            reason: reason(at, kind, actor, other, prop),
            attempt,
            tradeoff: "Keep the original if the audience should infer the contact from its aftermath.".to_owned(),
        };
        return Some(Proposal {
            shot,
            note,
            gain: "Bring the contact into frame at the same instant.",
            before: measure(false),
            after: measure(true),
        });
    }
    None
}

fn together(cx: &Context<'_>, shot: &Shot, a: &str, b: &str) -> Option<usize> {
    if !cx.probe() {
        return None;
    }
    let count = [0.1_f32, 0.35, 0.65, 0.9]
        .into_iter()
        .filter(|part| {
            let time = part.mul_add(shot.seconds, shot.from);
            let people = seen_of(cx.stage, shot, time, |_| false);
            let position =
                |who: &str| people.iter().find(|p| p.name == who && p.shown > 0.2 && p.tall > 0.12).map(|p| p.across);
            position(a).zip(position(b)).is_some_and(|(x, y)| (x - y).abs() > 0.15)
        })
        .count();
    Some(count)
}

fn distance(stage: &Stage<'_>, event: &Exchange<'_>, time: f32) -> Option<f32> {
    let moment = stage.at(time);
    let place = |id: &str| moment.people.iter().find(|p| p.id == id).map(|p| p.place.truncate());
    Some(place(event.actor)?.distance(place(event.other)?))
}

/// Open up only the approach. The director keeps the cut and framing of the payoff.
pub(super) fn geography(cx: &Context<'_>, visit: Occurrence) -> Option<Proposal> {
    approach(cx, visit).map(|(edit, _)| edit)
}

pub(super) fn approach<'a>(cx: &Context<'a>, visit: Occurrence) -> Option<(Proposal, &'a str)> {
    let scene = cx.stage.scene();
    let old = &scene.shots[visit.index];
    let next = *cx.visits.get(visit.index + 1)?;
    let event = exchange(scene, old, next)?;
    let partner = event.partner(old);
    let payoff = &scene.shots[next.index];
    if old.seconds < 1.0
        || event.at - visit.until > 1.5
        || (payoff.of != old.of && payoff.of != partner)
        || reserved(scene, old, visit, Some(&event))
    {
        return None;
    }
    let pair = scene.cast.iter().filter(|p| p.id == old.of || p.id == partner);
    let moving = pair.flat_map(|p| &p.actions).any(|a| {
        let (start, end) = a.time();
        matches!(a, Action::Walk { .. } | Action::Stunt { .. }) && start < visit.until && end > visit.from
    });
    if !moving {
        return None;
    }
    let start = distance(cx.stage, &event, visit.from)?;
    let end = distance(cx.stage, &event, visit.until)?;
    if start - end < 1.0 || end > 1.8 || together(cx, old, &old.of, partner)? > 0 {
        return None;
    }
    if let Some(previous) = visit.index.checked_sub(1)
        && together(cx, &scene.shots[previous], &old.of, partner)? > 0
    {
        return None;
    }
    // The group rig puts its first subject on screen left. On a reverse,
    // opening up the existing camera keeps the order across the cut.
    let (shot, attempt) = if matches!(old.side, Side::Left | Side::FrontLeft | Side::BackLeft) {
        wider(old, Size::Wide)
    } else {
        shared(old, partner)
    };
    let count = together(cx, &shot, &old.of, partner)?;
    if count < 3 {
        return None;
    }
    let measure = |shared| json!({"pair":[old.of,partner],"metresApart":[start,end],"contactAt":event.at,"together":shared,"samples":4});
    let note = Advice {
        code: "establish-geography",
        subject: Some(old.of.clone()),
        beat: old.id.clone(),
        scene_seconds: [visit.from, visit.until],
        evidence: measure(0),
        reason: format!(
            "{} and {partner} close from {start:.1} m to {end:.1} m before contact at {:.2}s. The approach never shows them clearly together in four samples.",
            old.of, event.at
        ),
        attempt,
        tradeoff: "Seeing both sooner gives away the arrival. Keep the single for surprise.".to_owned(),
    };
    Some((
        Proposal {
            shot,
            note,
            gain: "Show where the two people are before they meet.",
            before: measure(0),
            after: measure(count),
        },
        partner,
    ))
}
