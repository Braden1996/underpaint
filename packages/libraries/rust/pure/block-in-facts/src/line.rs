//! What a straight line through the scene meets.

use block_in_motion::{Bone, Moment, Solid};
use glam::Vec3;

/// What a straight line from the camera to a place on the subject goes through first.
pub fn hides<'a>(moment: &'a Moment, subject: &str, from: Vec3, to: Vec3) -> Option<&'a str> {
    // A thing is not hidden by its own parts, nor somebody by what they wear.
    let whole = moment.props.iter().find(|prop| prop.id == subject).and_then(|prop| prop.root.as_deref());
    let whole = whole.unwrap_or(subject);
    // Most things are far from the line, and to know that costs least.
    let near = moment.props.iter().filter(|prop| beside(prop, from, to));
    let others = near.filter(|prop| !prop.away && !prop.open() && !prop.belongs(whole));
    let prop = others.filter(|prop| prop.id != subject).find(|prop| through(prop, from, to));
    let person = moment
        .people
        .iter()
        .find(|person| person.id != subject && person.bones.iter().any(|bone| across(bone, from, to)));
    prop.map(|prop| prop.id.as_str()).or_else(|| person.map(|person| person.id.as_str()))
}

/// A finite sight line, with a little tolerance for the outline of the stand-in.
pub(super) fn across(bone: &Bone, from: Vec3, to: Vec3) -> bool {
    apart(from, to, bone.from, bone.to) < bone.from_radius.min(bone.to_radius) * 0.9
}

/// Whether the ball round a thing touches the line.
fn beside(prop: &Solid, from: Vec3, to: Vec3) -> bool {
    let way = to - from;
    let share = (prop.centre - from).dot(way) / way.length_squared().max(1e-9);
    let gap = from + way * share.clamp(0.0, 1.0) - prop.centre;
    gap.length_squared() <= prop.size.length_squared() / 4.0 + 1e-6
}

fn through(prop: &Solid, from: Vec3, to: Vec3) -> bool {
    let (start, end) = (prop.local(from), prop.local(to));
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

/// The shortest distance between two straight pieces.
pub fn apart(from: Vec3, to: Vec3, other_from: Vec3, other_to: Vec3) -> f32 {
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
