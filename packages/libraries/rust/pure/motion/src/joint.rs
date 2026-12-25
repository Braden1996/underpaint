//! Bearings, and a limb that bends once.

use glam::{Vec2, Vec3};

/// The direction on the ground of a bearing in degrees, clockwise from north.
pub fn forward(bearing: f32) -> Vec3 {
    let (sin, cos) = libm::sincosf(bearing.to_radians());
    Vec3::new(sin, cos, 0.0)
}

/// The right of somebody who faces this bearing.
pub fn right_of(bearing: f32) -> Vec3 {
    forward(bearing + 90.0)
}

/// The bearing of a direction on the ground.
pub fn bearing_of(way: Vec2) -> f32 {
    libm::atan2f(way.x, way.y).to_degrees()
}

/// The shortest way from one bearing to another, from -180 to 180.
pub fn turn_between(from: f32, to: f32) -> f32 {
    (to - from + 180.0).rem_euclid(360.0) - 180.0
}

/// Where the knee or elbow is, for a limb of two parts that reaches from `root` to `tip`.
pub(crate) fn bend(root: Vec3, tip: Vec3, upper: f32, lower: f32, toward: Vec3) -> Vec3 {
    let reach = tip - root;
    let length = reach.length().clamp((upper - lower).abs() + 1e-3, upper + lower - 1e-4);
    let along = reach.normalize_or(Vec3::NEG_Z);
    let near = lower.mul_add(-lower, upper.mul_add(upper, length * length)) / (2.0 * length);
    let out = near.mul_add(-near, upper * upper).max(0.0).sqrt();
    root + along * near + toward.reject_from_normalized(along).normalize_or(Vec3::Y) * out
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::{bend, turn_between};

    #[test]
    fn a_bend_keeps_both_lengths() {
        let (hip, ankle) = (Vec3::new(0.0, 0.0, 0.9), Vec3::new(0.1, 0.3, 0.1));
        let knee = bend(hip, ankle, 0.45, 0.45, Vec3::Y);
        assert!((knee.distance(hip) - 0.45).abs() < 1e-4);
        assert!((knee.distance(ankle) - 0.45).abs() < 1e-4);
    }

    #[test]
    fn a_turn_takes_the_short_way() {
        assert!((turn_between(350.0, 10.0) - 20.0).abs() < 1e-3);
        assert!((turn_between(10.0, 350.0) + 20.0).abs() < 1e-3);
    }
}
