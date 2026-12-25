//! What a video model accepts. A refusal costs nothing here, and a wrong take costs money.

use underpaint_schema::Scene;

use crate::models::{Video, fitting};

impl Video {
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
        let near = fitting(self.shapes, scene.picture);
        if let Err(why) = &near {
            refused.push(why.clone());
        }
        if images > self.images {
            refused.push(format!("the scene names {images} images. The model takes {}", self.images));
        }
        match (whole, near) {
            (Some(seconds), Ok(name)) if refused.is_empty() => Ok((seconds, name)),
            _ => Err(refused),
        }
    }
}
