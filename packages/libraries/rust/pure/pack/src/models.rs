//! What each model takes and what it is known for: one file for each model.

mod gpt_image_2_6;
mod nano_banana_3;
mod seedance_2_5;
mod seedance_2_6;
mod seedance_2_6_flash;
mod seedream_5_5;

use serde::Serialize;

pub use nano_banana_3::NANO_BANANA_3;
pub use seedance_2_5::SEEDANCE_2_5;

/// Something that a model does, and how sure that is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Habit {
    pub says: &'static str,
    /// Our own paid tries that showed it. None means that somebody else wrote it.
    pub tries: u8,
}

/// A model that makes a film from the guide.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Video {
    pub id: &'static str,
    pub name: &'static str,
    /// The most words for one clip. What the model accepts is far more than what it plays.
    pub words: usize,
    /// The shortest and the longest film, in whole seconds.
    pub seconds: [u16; 2],
    /// Frames a second of a reference film.
    pub fps: [u16; 2],
    /// Pixels in one frame of a reference film.
    pub pixels: [u32; 2],
    pub images: usize,
    /// The most recordings of lines, and how many seconds each one may have.
    pub recordings: usize,
    pub recording: [f32; 2],
    /// The cheapest size it makes, for a first try.
    pub first: &'static str,
    /// Each shape of the finished film, with its width over its height.
    pub shapes: &'static [(&'static str, f32)],
    pub habits: &'static [Habit],
}

/// A model that paints a key frame.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Image {
    pub id: &'static str,
    pub name: &'static str,
    /// The most words for one picture.
    pub words: usize,
    pub images: usize,
    pub size: &'static str,
    /// What else goes with the request.
    pub settings: &'static [(&'static str, &'static str)],
    pub shapes: &'static [(&'static str, f32)],
    pub habits: &'static [Habit],
}

/// The first one is taken when nobody names a model.
pub const VIDEOS: [Video; 3] = [SEEDANCE_2_5, seedance_2_6::SEEDANCE_2_6, seedance_2_6_flash::SEEDANCE_2_6_FLASH];

/// The first one is taken when nobody names a model.
pub const IMAGES: [Image; 3] = [NANO_BANANA_3, seedream_5_5::SEEDREAM_5_5, gpt_image_2_6::GPT_IMAGE_2_6];

/// What the video models make.
const SHAPES: &[(&str, f32)] = &[
    ("21:9", 21.0 / 9.0),
    ("16:9", 16.0 / 9.0),
    ("4:3", 4.0 / 3.0),
    ("1:1", 1.0),
    ("3:4", 0.75),
    ("9:16", 9.0 / 16.0),
];

/// How far the shape of the scene may be from a shape of the model. More would cut people off.
const NEAR: f32 = 0.04;

/// The shape to ask for, or a sentence that says why there is none.
pub(crate) fn fitting(shapes: &[(&'static str, f32)], [width, height]: [u16; 2]) -> Result<&'static str, String> {
    let shape = f32::from(width) / f32::from(height.max(1));
    let near = shapes.iter().find(|(_, wanted)| (shape / wanted - 1.0).abs() < NEAR);
    near.map(|(name, _)| *name).ok_or_else(|| {
        let names: Vec<&str> = shapes.iter().map(|(name, _)| *name).collect();
        format!("{width} by {height} is not a shape that the model makes: {}", names.join(", "))
    })
}

/// Whether both are one model: people write "Seedance 2.6" and "seedance-2.6".
fn same(id: &str, name: &str) -> bool {
    name.trim().to_lowercase().replace([' ', '-', '.'], "_") == id
}

impl Video {
    pub fn named(name: &str) -> Result<Self, String> {
        let found = VIDEOS.into_iter().find(|model| same(model.id, name));
        found.ok_or_else(|| unknown("video", name, &VIDEOS.map(|model| model.id)))
    }
}

impl Image {
    pub fn named(name: &str) -> Result<Self, String> {
        let found = IMAGES.into_iter().find(|model| same(model.id, name));
        found.ok_or_else(|| unknown("image", name, &IMAGES.map(|model| model.id)))
    }
}

fn unknown(kind: &str, name: &str, all: &[&str]) -> String {
    format!("I know no {kind} model \"{name}\": {}", all.join(", "))
}

#[cfg(test)]
mod tests {
    use super::{Image, Video};

    #[test]
    fn a_model_is_found_as_people_write_it() {
        for name in ["Seedance 2.6", "seedance-2.6", "seedance_2_6"] {
            assert_eq!(Video::named(name).unwrap().id, "seedance_2_6");
        }
        assert!(Image::named("seedance_2_6").unwrap_err().contains("nano_banana_3"));
    }
}
