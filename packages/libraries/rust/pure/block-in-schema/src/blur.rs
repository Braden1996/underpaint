//! Where the guide film goes soft, because more happens there than a grey solid can show.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Seconds in which some things, or the whole picture, are out of focus in the guide film. A video model copies what is
/// sharp and works out what is soft, so this is for the moments with the most action. The animatic stays sharp.
///
/// Several can overlap: two people as one group, the things that fall round them as another, and a little of the
/// whole picture over both.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Blur {
    /// The people and props that go soft together, as one group. A prop takes along what is on it. Without any name it
    /// is the whole picture.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub of: Vec<String>,
    /// The scene's clock. It is at its softest from `start` to `end`.
    pub start: f32,
    pub end: f32,
    /// Seconds in which it comes before `start`, and goes after `end`.
    #[serde(default = "half")]
    pub ease: f32,
    /// How soft, from 0 to 1. At 1 a person is a block of room without a pose. 0 keeps them sharp where Underpaint would
    /// choose a soft shape by itself, and `does` then says why.
    #[serde(default = "most")]
    pub amount: f32,
    /// Whether the head keeps its form, with a soft edge, and only the body melts. For a close-up, where a sharp body is
    /// filmed with the outline of the solid. Underpaint chooses it there by itself.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub head: bool,
    /// The most metres that a body reaches up from its lowest place, for somebody who scrambles, crawls or goes down
    /// on their knees where the solid stands upright.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tall: Option<f32>,
    /// The one shot that it is for, by its name. Without it, every shot that films these seconds is soft.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot: Option<String>,
    /// What really happens there. The prompt says it, because the film no longer shows it: "the corridor turns on its
    /// side, and they run on along the wall, feet on the wallpaper".
    pub does: String,
}

const fn half() -> f32 {
    0.5
}

const fn most() -> f32 {
    0.8
}

impl Blur {
    /// Whether it counts in this shot, or for no shot at all, on the stage.
    pub fn films(&self, shot: Option<&str>) -> bool {
        self.shot.is_none() || self.shot.as_deref() == shot
    }

    /// The seconds at which it begins to come and has gone.
    pub fn span(&self) -> (f32, f32) {
        (self.start - self.ease.max(0.0), self.end + self.ease.max(0.0))
    }
}
