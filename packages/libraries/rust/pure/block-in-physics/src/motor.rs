//! A critically damped motor that drives a mass toward a moving reference pose.
//! Work in offsets from the reference, with gravity on the reference already balanced.

use glam::Vec3;

/// Displacement in metres and velocity in metres per second relative to the target.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Motor {
    pub offset: Vec3,
    pub velocity: Vec3,
}

impl Motor {
    /// Solve x'' + 2ω x' + ω² x = a for a constant external acceleration over this interval.
    /// The exact step allows arbitrary seek times without advancing the simulation frame by frame.
    #[must_use]
    pub fn advance(self, seconds: f32, omega: f32, acceleration: Vec3) -> Self {
        if seconds <= 0.0 || omega <= 0.0 {
            return self;
        }
        let equilibrium = acceleration / (omega * omega);
        let distance = self.offset - equilibrium;
        let slope = self.velocity + distance * omega;
        let decay = libm::expf(-omega * seconds);
        Self {
            offset: equilibrium + (distance + slope * seconds) * decay,
            velocity: (self.velocity - slope * (omega * seconds)) * decay,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Motor, Vec3};

    #[test]
    fn a_motor_yields_under_a_load_then_recovers_without_a_frame_clock() {
        let motor = Motor { velocity: Vec3::X, ..Motor::default() };
        let pull = Vec3::NEG_Z * 10.0;
        let direct = motor.advance(0.2, 10.0, pull);
        let steps = (0..12).fold(motor, |m, _| m.advance(1.0 / 60.0, 10.0, pull));
        assert!(direct.offset.distance(steps.offset) < 1e-6);
        assert!(direct.velocity.distance(steps.velocity) < 1e-5);
        assert!(direct.offset.x > 0.0 && direct.offset.z < 0.0);
        let held = direct.advance(2.0, 10.0, pull);
        assert!(held.offset.distance(Vec3::NEG_Z * 0.1) < 1e-6);
        let released = held.advance(2.0, 10.0, Vec3::ZERO);
        assert!(released.offset.length() < 1e-6);
    }
}
