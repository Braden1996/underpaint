//! The camera has room to stand, and sees what the shot is about.

use glam::Vec3;
use underpaint_camera::view;
use underpaint_motion::{Bone, Moment, Solid, Stage, forward, right_of};
use underpaint_schema::{Scene, Shot, Side, Size};

use crate::{Finding, Rule, Severity};

/// Moments of a shot that are looked at, spread over its length.
const LOOKS: u8 = 12;
/// The share of a shot during which the subject may be hidden.
const LOST: f32 = 0.34;
/// The room that a camera needs round it, in metres.
const ROOM: f32 = 0.15;

/// Every side, from the front and going round to the right.
const SIDES: [(Side, &str); 8] = [
    (Side::Front, "front"),
    (Side::FrontRight, "front right"),
    (Side::Right, "right"),
    (Side::BackRight, "back right"),
    (Side::Behind, "behind"),
    (Side::BackLeft, "back left"),
    (Side::Left, "left"),
    (Side::FrontLeft, "front left"),
];

/// What goes wrong in one shot, and the second at which it starts.
#[derive(Default)]
struct Sight {
    /// The name of what the camera is in.
    inside: Option<(String, f32)>,
    /// The name of what is in the way, and the share of the shot that it hides.
    hidden: Option<(String, f32)>,
    lost: f32,
}

pub(crate) fn check(scene: &Scene) -> Vec<Finding> {
    let stage = Stage::new(scene);
    let moments = |shot: &Shot| -> Vec<(f32, Moment)> {
        let times = (0..LOOKS).map(|look| shot.from + shot.seconds * (f32::from(look) + 0.5) / f32::from(LOOKS));
        times.map(|time| (time, stage.at(time))).collect()
    };
    scene.shots.iter().flat_map(|shot| judge(&stage, shot, &moments(shot))).collect()
}

fn judge(stage: &Stage<'_>, shot: &Shot, moments: &[(f32, Moment)]) -> Vec<Finding> {
    let sight = look(stage, shot, moments);
    let fix = || {
        clear_side(stage, shot, moments).map_or_else(
            || "try a longer lens, or move the subject into the open".to_owned(),
            |side| format!("film it from \"{side}\""),
        )
    };
    let mut found = Vec::new();
    if let Some((name, at)) = sight.inside {
        found.extend(finding(Rule::CameraBlocked, shot, at, format!("the camera is inside \"{name}\""), fix));
        // What hides the subject is then the same thing, and one fix settles both.
        return found;
    }
    if let Some((name, at)) = sight.hidden
        && sight.lost > LOST
    {
        let message = format!("\"{name}\" hides {} for {:.0}% of the shot", shot.of, sight.lost * 100.0);
        found.extend(finding(Rule::HiddenSubject, shot, at, message, fix).map(|finding| Finding {
            measured: Some(sight.lost),
            limit: Some(LOST),
            ..finding
        }));
    }
    found
}

fn finding(rule: Rule, shot: &Shot, at: f32, message: String, fix: impl Fn() -> String) -> Option<Finding> {
    (!shot.allow.contains_key(rule.name())).then(|| Finding {
        rule,
        severity: Severity::Error,
        who: shot.id.clone(),
        at,
        measured: None,
        limit: None,
        message,
        fix: fix(),
    })
}

/// The side nearest to the one asked for that has nothing in the way.
fn clear_side(stage: &Stage<'_>, shot: &Shot, moments: &[(f32, Moment)]) -> Option<&'static str> {
    let now = SIDES.iter().position(|(side, _)| *side == shot.side)?;
    [1, 7, 2, 6, 3, 5, 4].into_iter().find_map(|step| {
        let (side, name) = SIDES[(now + step) % SIDES.len()];
        let sight = look(stage, &Shot { side, ..shot.clone() }, moments);
        (sight.inside.is_none() && sight.lost <= LOST).then_some(name)
    })
}

fn look(stage: &Stage<'_>, shot: &Shot, moments: &[(f32, Moment)]) -> Sight {
    let [width, height] = stage.scene().picture;
    let mut sight = Sight::default();
    for (time, moment) in moments {
        let Some(camera) = view(stage, shot, *time, f32::from(width) / f32::from(height.max(1))) else { break };
        if sight.inside.is_none() {
            sight.inside = around(moment, camera.eye).map(|name| (name, *time));
        }
        let targets = targets(moment, shot);
        let blocks: Vec<&str> = targets.iter().filter_map(|to| between(moment, &shot.of, camera.eye, *to)).collect();
        if let Some(name) = blocks.first()
            && blocks.len() * 2 > targets.len()
        {
            sight.lost += 1.0 / f32::from(LOOKS);
            sight.hidden.get_or_insert_with(|| ((*name).to_owned(), *time));
        }
    }
    sight
}

/// The places on the subject that a viewer has to see.
fn targets(moment: &Moment, shot: &Shot) -> Vec<Vec3> {
    if let Some(person) = moment.people.iter().find(|person| person.id == shot.of) {
        let marks = &person.marks;
        return match shot.size {
            Size::ExtremeClose | Size::Close => vec![marks.eyes, marks.chin, marks.brow],
            Size::MediumClose | Size::Medium => vec![marks.eyes, marks.chin, marks.chest],
            Size::MediumFull | Size::Full | Size::Wide | Size::Establishing => {
                vec![marks.eyes, marks.chest, marks.waist]
            }
        };
    }
    let thing = moment.props.iter().find(|prop| prop.id == shot.of);
    thing.map_or_else(Vec::new, |prop| [-0.3, 0.0, 0.3].map(|up| prop.centre + Vec3::Z * (up * prop.size.z)).to_vec())
}

fn around(moment: &Moment, eye: Vec3) -> Option<String> {
    let prop = moment.props.iter().find(|prop| {
        let near = local(prop, eye).abs() - prop.size / 2.0;
        near.max_element() < ROOM
    });
    let person = moment.people.iter().find(|person| {
        person.bones.iter().any(|bone| to_bone(eye, bone) < bone.from_radius.max(bone.to_radius) + ROOM)
    });
    prop.map(|prop| prop.id.clone()).or_else(|| person.map(|person| person.id.clone()))
}

/// What a straight line from the camera to a place on the subject goes through first.
fn between<'a>(moment: &'a Moment, subject: &str, from: Vec3, to: Vec3) -> Option<&'a str> {
    let prop = moment.props.iter().find(|prop| prop.id != subject && through(prop, from, to));
    let person = moment.people.iter().find(|person| {
        person.id != subject
            && person.bones.iter().any(|bone| {
                let gap = apart(from, to, bone.from, bone.to);
                gap < bone.from_radius.min(bone.to_radius) * 0.9
            })
    });
    prop.map(|prop| prop.id.as_str()).or_else(|| person.map(|person| person.id.as_str()))
}

/// A place as seen from the middle of a prop: across, along and up.
fn local(prop: &Solid, place: Vec3) -> Vec3 {
    let away = place - prop.centre;
    Vec3::new(away.dot(right_of(prop.facing)), away.dot(forward(prop.facing)), away.z)
}

fn through(prop: &Solid, from: Vec3, to: Vec3) -> bool {
    let (start, end) = (local(prop, from), local(prop, to));
    let half = prop.size / 2.0;
    let (mut first, mut last) = (0.0_f32, 1.0_f32);
    for axis in 0..3 {
        let step = end[axis] - start[axis];
        if step.abs() < 1e-6 {
            if start[axis].abs() > half[axis] {
                return false;
            }
            continue;
        }
        let (a, b) = ((-half[axis] - start[axis]) / step, (half[axis] - start[axis]) / step);
        first = first.max(a.min(b));
        last = last.min(a.max(b));
    }
    first < last
}

fn to_bone(place: Vec3, bone: &Bone) -> f32 {
    apart(place, place, bone.from, bone.to)
}

/// The shortest distance between two straight pieces.
fn apart(from: Vec3, to: Vec3, other_from: Vec3, other_to: Vec3) -> f32 {
    let (way, other) = (to - from, other_to - other_from);
    let gap = from - other_from;
    let share = |over: f32, under: f32| if under > 1e-9 { (over / under).clamp(0.0, 1.0) } else { 0.0 };
    let (long, both, other_long) = (way.length_squared(), way.dot(other), other.length_squared());
    let along = share(both * other.dot(gap) - other_long * way.dot(gap), way.cross(other).length_squared());
    let across = share(both * along + other.dot(gap), other_long);
    let along = share(both * across - way.dot(gap), long);
    (gap + way * along - other * across).length()
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::apart;

    #[test]
    fn the_gap_between_two_lines() {
        let gap = apart(Vec3::ZERO, Vec3::X * 2.0, Vec3::new(1.0, -1.0, 0.5), Vec3::new(1.0, 1.0, 0.5));
        assert!((gap - 0.5).abs() < 1e-5);
        let past = apart(Vec3::ZERO, Vec3::X, Vec3::new(3.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 0.0));
        assert!((past - 2.0).abs() < 1e-5);
    }
}
