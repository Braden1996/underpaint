//! People walk at a speed a person can walk, and round things instead of through them.

use glam::Vec2;
use underpaint_motion::{Moment, Solid, Stage};
use underpaint_schema::{Action, Ground, Pace, Performer, Scene};

use crate::{Finding, Rule, Severity};

/// Half the width of a person's shoulders, in metres.
const BODY: f32 = 0.25;
/// A prop lower than this can be stepped over.
const STEP: f32 = 0.2;

/// The slowest and the fastest a pace may be, in metres each second.
const fn limits(pace: Pace) -> (f32, f32) {
    match pace {
        Pace::Stroll => (0.4, 1.0),
        Pace::Walk => (0.9, 1.9),
        Pace::Run => (2.0, 6.5),
    }
}

pub(crate) fn check(scene: &Scene) -> Vec<Finding> {
    let stage = Stage::new(scene);
    scene.cast.iter().flat_map(|person| walks(&stage, person)).collect()
}

fn walks(stage: &Stage<'_>, person: &Performer) -> Vec<Finding> {
    let mut found = Vec::new();
    let mut from = person.at;
    for action in &person.actions {
        let Action::Walk { to, pace, start, end } = action else { continue };
        found.extend(paced(person, from, *to, *pace, (*start, *end)));
        // A door that was opened in time is not in the way.
        let halfway = stage.at(f32::midpoint(*start, *end));
        for prop in halfway.props.iter().filter(|prop| blocks(prop, person) && !in_a_hand(prop, &halfway)) {
            if let Some(share) = entry(prop, from.into(), Vec2::from(*to)) {
                found.push(Finding {
                    rule: Rule::WalkThrough,
                    severity: Severity::Error,
                    who: person.id.clone(),
                    at: (end - start).mul_add(share, *start),
                    measured: None,
                    limit: None,
                    message: format!("{} walks into \"{}\"", person.id, prop.id),
                    fix: format!("stop before it, or add a walk that goes round \"{}\"", prop.id),
                });
            }
        }
        from = *to;
    }
    found
}

fn paced(person: &Performer, from: Ground, to: Ground, pace: Pace, (start, end): (f32, f32)) -> Option<Finding> {
    let length = (to[0] - from[0]).hypot(to[1] - from[1]);
    let speed = length / (end - start).max(f32::EPSILON);
    let (slow, fast) = limits(pace);
    if (slow..=fast).contains(&speed) {
        return None;
    }
    let limit = if speed > fast { fast } else { slow };
    let usual = f32::midpoint(slow, fast);
    Some(Finding {
        rule: Rule::WalkPace,
        severity: Severity::Warning,
        who: person.id.clone(),
        at: start,
        measured: Some(speed),
        limit: Some(limit),
        message: format!("{length:.1} m in {:.1} s is {speed:.1} m/s, and the limit here is {limit:.1}", end - start),
        fix: format!("end the walk at {:.1} s, or choose another pace", start + length / usual),
    })
}

fn in_a_hand(prop: &Solid, moment: &Moment) -> bool {
    let reach = prop.size.max_element() / 2.0 + 0.12;
    prop.size.max_element() < 2.5
        && moment.people.iter().flat_map(|person| person.hands).any(|hand| {
            let away = prop.local(hand).abs() - prop.size / 2.0;
            hand.distance(prop.centre) < reach && away.max_element() < 0.09
        })
}

fn blocks(prop: &Solid, person: &Performer) -> bool {
    let (low, high) = (prop.centre.z - prop.size.z / 2.0, prop.centre.z + prop.size.z / 2.0);
    low < person.height && high > STEP
}

/// How far along a walk a person first touches a prop, from 0 to 1.
fn entry(prop: &Solid, from: Vec2, to: Vec2) -> Option<f32> {
    let (mut first, mut last) = (0.0_f32, 1.0_f32);
    let local = |place: Vec2| prop.local(place.extend(prop.centre.z)).truncate();
    let (from, to) = (local(from), local(to));
    for axis in 0..2 {
        let half = prop.size[axis] / 2.0 + BODY;
        let (near, far) = (-half - from[axis], half - from[axis]);
        let step = to[axis] - from[axis];
        if step.abs() < f32::EPSILON {
            if near > 0.0 || far < 0.0 {
                return None;
            }
        } else {
            first = first.max((near / step).min(far / step));
            last = last.min((near / step).max(far / step));
        }
    }
    (first < last).then_some(first)
}
