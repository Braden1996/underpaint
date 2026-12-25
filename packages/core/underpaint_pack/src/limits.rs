//! What a video model accepts. A refusal costs nothing here, and a wrong take costs money.

use underpaint_schema::Scene;

/// The limits of one model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub model: &'static str,
    /// The shortest and the longest film, in whole seconds.
    pub seconds: [u16; 2],
    pub fps: [u16; 2],
    /// Pixels in one frame of a reference film.
    pub pixels: [u32; 2],
    pub images: usize,
    /// Each shape of the finished film, with its width over its height.
    pub shapes: &'static [(&'static str, f32)],
}

/// Seedance 2.5, from its published interface in December 2026.
pub const SEEDANCE_2_5: Limits = Limits {
    model: "seedance_2_5",
    seconds: [4, 30],
    fps: [24, 60],
    pixels: [409_600, 8_295_044],
    images: 30,
    shapes: &[
        ("21:9", 21.0 / 9.0),
        ("16:9", 16.0 / 9.0),
        ("4:3", 4.0 / 3.0),
        ("1:1", 1.0),
        ("3:4", 0.75),
        ("9:16", 9.0 / 16.0),
    ],
};

/// How far the shape of the scene may be from a shape of the model. More would cut people off.
const NEAR: f32 = 0.04;

impl Limits {
    /// The length and the shape to ask for, or everything that does not fit.
    pub(crate) fn fit(&self, scene: &Scene, images: usize) -> Result<(u16, &'static str), Vec<String>> {
        let mut refused = Vec::new();
        let long: f32 = scene.shots.iter().map(|shot| shot.seconds).sum();
        let [least, most] = self.seconds;
        let whole = (least..=most).find(|seconds| (f32::from(*seconds) - long).abs() < 0.02);
        if whole.is_none() {
            let to = (least..most).find(|seconds| f32::from(*seconds) >= long).unwrap_or(most);
            refused.push(format!(
                "the film is {long:.2} s long. The model makes {least} to {most} whole seconds: change the shots to add \
                 up to {to}, or film a part of the scene"
            ));
        }
        let [slow, fast] = self.fps;
        if !(slow..=fast).contains(&scene.fps) {
            refused.push(format!("the film has {} frames a second. The model reads {slow} to {fast}", scene.fps));
        }
        let [width, height] = scene.picture;
        let pixels = u32::from(width) * u32::from(height);
        let [few, many] = self.pixels;
        if !(few..=many).contains(&pixels) {
            refused.push(format!("a frame of {width} by {height} is {pixels} pixels. The model reads {few} to {many}"));
        }
        let shape = f32::from(width) / f32::from(height.max(1));
        let near = self.shapes.iter().find(|(_, wanted)| (shape / wanted - 1.0).abs() < NEAR);
        if near.is_none() {
            let names: Vec<&str> = self.shapes.iter().map(|(name, _)| *name).collect();
            refused.push(format!("{width} by {height} is not a shape that the model makes: {}", names.join(", ")));
        }
        if images > self.images {
            refused.push(format!("the scene names {images} images. The model takes {}", self.images));
        }
        match (whole, near) {
            (Some(seconds), Some((name, _))) if refused.is_empty() => Ok((seconds, name)),
            _ => Err(refused),
        }
    }
}
