//! Free travel after a pull ends, in the plane of the supporting surface.

use glam::Vec2;

/// A sharp change of pose can overstate the speed at release. Limit it to a brisk pull.
const MAX_SPEED: f32 = 2.0;
/// Friction on an ordinary surface, as a fraction of the normal force.
const GRIP: f32 = 0.5;

/// Displacement in metres after release. Velocity is in metres per second relative
/// to the support. Gravity is the magnitude of the pull in metres per second squared.
/// Integrate only until rest, so a later sample can never reverse the slide.
#[must_use]
pub fn slide(velocity: Vec2, seconds: f32, gravity: f32) -> Vec2 {
    let speed = velocity.length();
    if seconds <= 0.0 || speed <= 0.0 {
        return Vec2::ZERO;
    }
    let start = speed.min(MAX_SPEED);
    let drag = GRIP * gravity.max(0.0);
    let time = if drag > 0.0 { seconds.min(start / drag) } else { seconds };
    let distance = time * (start - 0.5 * drag * time);
    velocity * (distance / speed)
}

#[cfg(test)]
mod tests {
    use super::{Vec2, slide};

    #[test]
    fn a_pull_coasts_in_its_own_direction_and_stops_without_reversing() {
        let direction = Vec2::new(-0.6, 0.8);
        let at = |time| slide(direction * 2.0, time, 10.0);
        assert_eq!(at(-1.0), Vec2::ZERO);
        assert_eq!(at(0.0), Vec2::ZERO);
        assert!(at(0.2).distance(direction * 0.3) < 1e-6);
        assert!(at(0.4).distance(direction * 0.4) < 1e-6);
        assert_eq!(at(4.0), at(0.4));
        assert!(slide(direction, 4.0, 10.0).distance(direction * 0.1) < 1e-6);
    }

    #[test]
    fn a_pose_jump_cannot_launch_someone_and_weightlessness_preserves_speed() {
        assert_eq!(slide(Vec2::ZERO, 1.0, 0.0), Vec2::ZERO);
        assert_eq!(slide(Vec2::Y * 30.0, 0.5, 0.0), Vec2::Y);
        assert_eq!(slide(Vec2::X * 0.75, 2.0, 0.0), Vec2::X * 1.5);
        assert!(slide(Vec2::X, 1.0, 5.0).distance(Vec2::X * 0.2) < 1e-6);
    }
}
