//! People walk at a speed a person can walk, and round things instead of through them.

use glam::Vec2;
use underpaint_motion::{forward, right_of};
use underpaint_schema::{Action, Ground, Pace, Performer, Prop, Scene};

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
    scene.cast.iter().flat_map(|person| walks(scene, person)).collect()
}

fn walks(scene: &Scene, person: &Performer) -> Vec<Finding> {
    let mut found = Vec::new();
    let mut from = person.at;
    for action in &person.actions {
        let Action::Walk { to, pace, start, end } = action else { continue };
        found.extend(paced(person, from, *to, *pace, (*start, *end)));
        let held = carried(person);
        for prop in scene.props.iter().filter(|prop| blocks(prop, person) && !held.contains(&prop.id.as_str())) {
            if let Some(share) = entry(prop, from, *to) {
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

fn carried(person: &Performer) -> Vec<&str> {
    let held = person.actions.iter().filter_map(|action| match action {
        Action::Hold { prop, .. } => Some(prop.as_str()),
        Action::Walk { .. } | Action::Look { .. } => None,
    });
    held.collect()
}

fn blocks(prop: &Prop, person: &Performer) -> bool {
    prop.lift < person.height && prop.lift + prop.size[2] > STEP
}

/// How far along a walk a person first touches a prop, from 0 to 1.
fn entry(prop: &Prop, from: Ground, to: Ground) -> Option<f32> {
    let (mut first, mut last) = (0.0_f32, 1.0_f32);
    let (right, ahead) = (right_of(prop.facing).truncate(), forward(prop.facing).truncate());
    let local = |place: Ground| {
        let away = Vec2::from(place) - Vec2::from(prop.at);
        Vec2::new(away.dot(right), away.dot(ahead))
    };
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
