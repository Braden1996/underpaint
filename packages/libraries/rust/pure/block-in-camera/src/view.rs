//! One picture's camera, and where things fall in it.

use glam::{Quat, Vec3};

/// A camera at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub eye: Vec3,
    /// To the right of the picture, up in it, and into it. Each has a length of one.
    pub right: Vec3,
    pub up: Vec3,
    pub ahead: Vec3,
    /// Millimetres, on a 36 mm wide sensor.
    pub lens: f32,
    /// Width over height.
    pub aspect: f32,
}

impl View {
    pub fn new(eye: Vec3, at: Vec3, lens: f32, aspect: f32, roll: f32) -> Self {
        let ahead = (at - eye).normalize_or(Vec3::Y);
        let right = ahead.cross(Vec3::Z).normalize_or(Vec3::X);
        let lean = Quat::from_axis_angle(ahead, roll.to_radians());
        let up = right.cross(ahead);
        Self { eye, right: lean * right, up: lean * up, ahead, lens, aspect }
    }

    /// The same camera, turned by degrees across and up.
    #[must_use]
    pub fn turned(self, (across, up): (f32, f32)) -> Self {
        let turn =
            Quat::from_axis_angle(self.up, -across.to_radians()) * Quat::from_axis_angle(self.right, up.to_radians());
        Self { right: turn * self.right, up: turn * self.up, ahead: turn * self.ahead, ..self }
    }

    /// Where a place falls: across from -1 to 1, up from -1 to 1, and metres in front of the camera.
    pub fn project(&self, place: Vec3) -> Vec3 {
        let away = place - self.eye;
        let depth = away.dot(self.ahead);
        let scale = self.lens / 18.0 / depth.max(1e-4);
        Vec3::new(away.dot(self.right) * scale, away.dot(self.up) * scale * self.aspect, depth)
    }

    /// The direction through a place in the picture, for both from -1 to 1.
    pub fn ray(&self, across: f32, up: f32) -> Vec3 {
        let wide = 18.0 / self.lens;
        self.ahead + self.right * (across * wide) + self.up * (up * wide / self.aspect)
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::View;

    #[test]
    fn a_ray_and_a_projection_agree() {
        let view = View::new(Vec3::new(1.0, -4.0, 1.6), Vec3::new(0.0, 0.0, 1.2), 50.0, 2.39, 7.0);
        let there = view.eye + view.ray(0.4, -0.3) * 6.0;
        let seen = view.project(there);
        assert!((seen.x - 0.4).abs() < 1e-3 && (seen.y + 0.3).abs() < 1e-3, "{seen}");
    }
}
