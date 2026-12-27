//! People walk at a speed a person can walk, and round things instead of through them.

use block_in_motion::{Solid, Stage};
use block_in_schema::{Action, Ground, Pace, Performer, Stunt};
use glam::Vec2;

use crate::{Finding, Rule, Severity};

/// Half the width of a person's shoulders, in metres.
const BODY: f32 = 0.25;
/// A prop lower than this can be stepped over.
const STEP: f32 = 0.2;

/// The height of somebody who rolls or slides, in metres: this much room is enough to go under something.
const LOW: f32 = 0.7;
/// The slowest and the fastest that a body goes over the ground in a stunt.
const STUNT: (f32, f32) = (0.8, 7.0);

/// How far from every recording a way may be. Up to a third is usual, also for a quick turn.
const STRAIN: f32 = 0.9;

/// The slowest and the fastest a pace may be, in metres each second.
const fn limits(pace: Pace) -> (f32, f32) {
    match pace {
        Pace::Stroll => (0.4, 1.0),
        Pace::Walk => (0.9, 1.9),
        Pace::Run => (2.0, 6.5),
        Pace::Sprint => (5.5, 9.5),
    }
}

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    scene.cast.iter().flat_map(|person| walks(stage, person)).collect()
}

fn walks(stage: &Stage<'_>, person: &Performer) -> Vec<Finding> {
    let mut found = Vec::new();
    let mut from = person.at;
    for action in &person.actions {
        let (to, start, end, tall) = if let Action::Walk { to, pace, start, end, .. } = action {
            found.extend(paced(person, from, *to, limits(*pace), (*start, *end)));
            found.extend(forced(stage, person, (*start, *end)));
            (to, start, end, person.height)
        } else if let Action::Stunt { stunt, to, start, end, .. } = action {
            found.extend(paced(person, from, *to, STUNT, (*start, *end)));
            (to, start, end, if *stunt == Stunt::Stumble { person.height } else { LOW })
        } else {
            continue;
        };
        // A door that was opened in time is not in the way.
        let middle = f32::midpoint(*start, *end);
        let held: Vec<&str> =
            stage.held().filter(|held| (held.start..held.end).contains(&middle)).map(|held| held.prop).collect();
        let halfway = stage.at(middle);
        // The way of somebody who is carried is not a way over this ground.
        let props = halfway.props.iter().filter(|_| person.on.is_none());
        // What moves by itself is somewhere else by then. Whether the two really meet is looked at moment by moment.
        let moving = |name: &str| stage.scene().props.iter().any(|prop| prop.id == name && !prop.moves.is_empty());
        let props = props.filter(|prop| !moving(prop.root.as_deref().unwrap_or(&prop.id)));
        for prop in props.filter(|prop| blocks(prop, person, tall) && !held.contains(&prop.id.as_str())) {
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

fn paced(
    person: &Performer,
    from: Ground,
    to: Ground,
    (slow, fast): (f32, f32),
    (start, end): (f32, f32),
) -> Option<Finding> {
    let length = (to[0] - from[0]).hypot(to[1] - from[1]);
    let speed = length / (end - start).max(f32::EPSILON);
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

/// No recorded person goes this way in this time, so the body on the stage would be dragged along.
fn forced(stage: &Stage<'_>, person: &Performer, (start, end): (f32, f32)) -> Option<Finding> {
    let (strain, at) = stage.strain(&person.id, start - 0.3, end + 0.2)?;
    (strain > STRAIN).then(|| Finding {
        rule: Rule::ForcedStep,
        severity: Severity::Warning,
        who: person.id.clone(),
        at,
        measured: Some(strain),
        limit: Some(STRAIN),
        message: format!(
            "nobody starts, turns or stops like this: {strain:.1} at {at:.1} s, and the limit is {STRAIN}"
        ),
        fix: format!("end the walk {:.1} s later, or start it that much earlier", (end - start) * 0.5),
    })
}

fn blocks(prop: &Solid, person: &Performer, tall: f32) -> bool {
    let (low, high) = (prop.centre.z - prop.size.z / 2.0, prop.centre.z + prop.size.z / 2.0);
    low < person.lift + tall && high > person.lift + STEP && !prop.open() && !prop.belongs(&person.id)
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

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::from_json;

    use super::{Rule, check};

    #[test]
    fn elevated_walks_clear_the_deck_and_collide_only_at_their_own_height() {
        let mut scene = from_json(
            br#"{
            "version":1,"id":"deck","fps":24,
            "cast":[{"id":"jo","at":[0,0],"facing":0,"height":1.7,"lift":4,
                "actions":[{"kind":"walk","to":[0,3],"pace":"walk","start":0,"end":2}]}],
            "props":[{"id":"deck","at":[0,1],"lift":3,"size":[6,6,1]},
                {"id":"bar","at":[0,1.5],"size":[2,0.1,1.5]}],
            "shots":[{"id":"go","of":"jo","from":0,"seconds":2,"size":"wide","lens":24}]
        }"#,
        )
        .unwrap();
        let stage = Stage::new(&scene);
        assert_eq!(check(&stage), []);
        assert_eq!(crate::support::check(&stage), []);
        scene.props[1].lift = 4.0;
        let issues = check(&Stage::new(&scene));
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].rule, Rule::WalkThrough);
        assert!(issues[0].message.contains("bar"));
        scene.props.clear();
        let unsupported = crate::support::check(&Stage::new(&scene));
        assert_eq!(unsupported.len(), 1);
        assert_eq!(unsupported[0].rule, Rule::NothingHoldsThem);
    }
}
