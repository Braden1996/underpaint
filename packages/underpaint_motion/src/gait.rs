//! Where the feet are. Each foot lands on one place and stays there until it is lifted.

use underpaint_schema::Pace;

use crate::time::{lerp, smooth};
use crate::track::Walk;

/// The share of a stride during which a foot is down, on each side of its landing place.
const DOWN: f32 = 0.3;

/// One foot, along the line of the walk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Step {
    /// Metres from the start of the walk.
    pub along: f32,
    /// Metres above the ground.
    pub lift: f32,
    /// Degrees that the heel is above the toe.
    pub pitch: f32,
}

impl Step {
    pub(crate) const REST: Self = Self { along: 0.0, lift: 0.0, pitch: 0.0 };
}

/// The length of a stride of two steps, so that a whole number of steps fits the walk.
pub(crate) fn stride(walk: &Walk, height: f32) -> f32 {
    let usual = height
        * match walk.pace {
            Pace::Stroll => 0.62,
            Pace::Walk => 0.78,
            Pace::Run => 1.25,
        };
    let steps = (walk.length / (usual / 2.0)).round().max(1.0);
    2.0 * walk.length / steps
}

/// One foot after `done` metres. The feet are half a stride apart.
pub(crate) fn step(foot: usize, done: f32, stride: f32, length: f32) -> Step {
    if length < 0.05 {
        return Step::REST;
    }
    let half = if foot == 0 { 0.0 } else { 0.5 };
    let phase = done / stride - half;
    let count = (phase + DOWN).floor();
    let landing = |n: f32| ((n + half) * stride).clamp(0.0, length);
    let (here, next) = (landing(count), landing(count + 1.0));
    let big = ((next - here) / stride).clamp(0.0, 1.0);
    let since = (phase - count) / DOWN;
    if since <= 1.0 {
        let landed = ((here - landing(count - 1.0)) / stride).clamp(0.0, 1.0);
        let heel = 35.0 * smooth((since - 0.2) / 0.8) * big;
        let toe = -14.0 * smooth((-since - 0.55) / 0.45) * landed;
        return Step { along: here, lift: 0.0, pitch: heel + toe };
    }
    let up = ((count + half + DOWN) * stride).max(0.0);
    let down = ((count + 1.0 + half - DOWN) * stride).min(length);
    let share = ((done - up) / (down - up).max(1e-3)).clamp(0.0, 1.0);
    Step {
        along: lerp(here, next, smooth(share)),
        lift: 0.055 * big * libm::sinf(share * core::f32::consts::PI),
        pitch: lerp(35.0, -14.0, smooth(share)) * big,
    }
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn feet_start_and_end_together() {
        for foot in 0..2 {
            assert!(step(foot, 0.0, 1.4, 7.0).along.abs() < 1e-3);
            assert!((step(foot, 7.0, 1.4, 7.0).along - 7.0).abs() < 1e-3);
        }
    }

    #[test]
    fn a_foot_on_the_ground_does_not_slide() {
        let mut before = step(0, 0.0, 1.4, 7.0);
        for centimetre in 1_u16..700 {
            let now = step(0, f32::from(centimetre) / 100.0, 1.4, 7.0);
            if before.lift <= 0.0 && now.lift <= 0.0 {
                assert!((now.along - before.along).abs() < 1e-4, "at {centimetre} cm");
            }
            before = now;
        }
    }
}
