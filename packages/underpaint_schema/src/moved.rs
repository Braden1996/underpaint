//! Things and cameras that move by themselves, second by second.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::stage::Ground;

/// Where a prop is at one second. It goes smoothly from one to the next, and what a key does not say goes on between
/// the keys that say it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Key {
    /// The scene's clock.
    pub time: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Ground>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lift: Option<f32>,
    /// Bearings are not cut at 360: from 0 to 720 it turns round twice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facing: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tilt: Option<[f32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<[f32; 3]>,
    /// The share of its glow that it gives: 0 is out, and 1 is all of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shine: Option<f32>,
}

/// Where a camera is at one second, and what it looks at. Places are `[east, north, up]`, in metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stand {
    /// The scene's clock.
    pub time: f32,
    pub eye: [f32; 3],
    /// The place in the middle of the picture.
    pub at: [f32; 3],
    /// Without it, the lens of the shot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lens: Option<f32>,
    /// Degrees that the camera leans clockwise, as it sees the picture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll: Option<f32>,
}

/// How somebody is built, for a gnome, a goblin or an ogre.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Build {
    /// The size of the head: 1.8 is a gnome. The height stays the same, so a big head stands on a short body.
    #[serde(default = "usual")]
    pub head: f32,
    /// The breadth of the body and the limbs.
    #[serde(default = "usual")]
    pub wide: f32,
}

const fn usual() -> f32 {
    1.0
}

impl Default for Build {
    fn default() -> Self {
        Self { head: 1.0, wide: 1.0 }
    }
}
