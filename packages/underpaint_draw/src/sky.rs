//! The air: the sky, the sun, and the light that comes from everywhere. All light is linear.

use glam::Vec3;
use underpaint_motion::forward;
use underpaint_schema::{Light, Sky};

/// The light of one scene.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Air {
    /// The way to the sun. Its length is one.
    pub sun: Vec3,
    pub sun_light: Vec3,
    /// The sky overhead, and at the horizon.
    pub top: Vec3,
    pub low: Vec3,
    /// Light on what faces up, and on what faces down.
    pub above: Vec3,
    pub below: Vec3,
    /// The share of light that a metre of air scatters.
    pub haze: f32,
    /// What the eye does in the dark.
    pub exposure: f32,
}

impl Air {
    pub fn new(light: &Light) -> Self {
        let v = Vec3::new;
        let (bearing, height, sun_light, top, low, above, below, exposure) = match light.sky {
            Sky::Day => (
                234.0,
                44.0,
                v(2.5, 2.3, 2.0),
                v(0.2, 0.38, 0.75),
                v(0.72, 0.82, 0.93),
                v(0.5, 0.6, 0.75),
                v(0.26, 0.23, 0.2),
                0.62,
            ),
            Sky::Golden => (
                262.0,
                11.0,
                v(3.6, 1.9, 0.8),
                v(0.2, 0.3, 0.55),
                v(1.1, 0.72, 0.42),
                v(0.36, 0.38, 0.5),
                v(0.24, 0.17, 0.12),
                0.72,
            ),
            Sky::Overcast => (
                200.0,
                60.0,
                Vec3::ZERO,
                v(0.5, 0.55, 0.61),
                v(0.78, 0.8, 0.83),
                v(1.0, 1.05, 1.12),
                v(0.34, 0.33, 0.32),
                0.66,
            ),
            Sky::Dusk => (
                285.0,
                18.0,
                v(0.1, 0.13, 0.24),
                v(0.03, 0.06, 0.16),
                v(0.2, 0.24, 0.38),
                v(0.12, 0.17, 0.3),
                v(0.05, 0.055, 0.08),
                1.35,
            ),
            Sky::Night => (
                150.0,
                38.0,
                v(0.12, 0.16, 0.27),
                v(0.004, 0.008, 0.022),
                v(0.022, 0.034, 0.065),
                v(0.022, 0.032, 0.06),
                v(0.01, 0.012, 0.02),
                2.3,
            ),
        };
        let [bearing, height] = light.sun.unwrap_or([bearing, height]);
        let (up, flat) = libm::sincosf(height.clamp(1.0, 89.0).to_radians());
        let haze = light.haze.clamp(0.0, 1.0);
        Self {
            sun: forward(bearing) * flat + Vec3::Z * up,
            sun_light: sun_light * (1.0 - 0.8 * haze),
            top,
            low,
            above,
            below,
            haze: 0.0025 + 0.11 * haze * haze,
            exposure,
        }
    }

    /// The colour of the sky in one direction. The length of `way` is one.
    pub(crate) fn sky(&self, way: Vec3) -> Vec3 {
        let up = way.z.clamp(0.0, 1.0);
        let share = 1.0 - (1.0 - up) * (1.0 - up) * (1.0 - up);
        // Fog hides the blue.
        let clear = 1.0 - (self.haze * 9.0).min(1.0);
        let toward = way.dot(self.sun).max(0.0);
        let near = toward * toward * toward * toward;
        self.low.lerp(self.top, share * clear) + self.sun_light * (0.1 * near + 0.5 * power(near, 5) * clear)
    }
}

/// Squares a value again and again.
pub(crate) fn power(value: f32, times: u8) -> f32 {
    (0..times).fold(value, |value, _| value * value)
}
