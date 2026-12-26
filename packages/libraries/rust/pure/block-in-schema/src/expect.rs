//! What must be true of a scene, so that a machine can say whether it is.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One thing that has to be true. Shots are named by their id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Expect {
    /// Somebody or something can be seen for at least this share of the shot.
    Sees {
        shot: String,
        what: String,
        #[serde(default = "nearly_all")]
        least: f32,
    },
    /// Somebody or something is never in the picture.
    Hides { shot: String, what: String },
    /// The camera sees a face, and not a profile or the back of a head, for most of the shot.
    ShowsFace { shot: String, who: String },
    /// The front of a prop can be read: it is turned to the camera and large enough. For a letter,
    /// a dial or a sign.
    Reads { shot: String, what: String },
    /// In the picture, one is left of the other for the whole shot.
    LeftOf { shot: String, what: String, of: String },
    /// How tall it is in the picture, as a share of the picture's height, in the middle of the shot.
    Fills { shot: String, what: String, least: f32, most: f32 },
    /// Which way it goes in the picture, from the first frame to the last.
    Goes { shot: String, what: String, way: Way },
    /// How high the camera is, in metres above the ground, for the whole shot.
    CameraHeight { shot: String, least: f32, most: f32 },
    /// Two people or props are at most this many metres apart.
    Near { who: String, to: String, within: f32, time: f32 },
    /// The face of somebody points at somebody or something.
    Faces { who: String, to: String, time: f32 },
    /// A prop is in somebody's hand.
    Holds { who: String, prop: String, time: f32 },
    /// A close call: something with a `body` falls or slides past somebody, and the nearest that it comes to their skin is
    /// between these metres. When it is not, `check` works out the second at which its cause has to come.
    Misses {
        what: String,
        who: String,
        #[serde(default = "hair")]
        least: f32,
        #[serde(default = "arm")]
        most: f32,
    },
}

/// A way in the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Way {
    Left,
    Right,
    Nearer,
    Farther,
}

const fn hair() -> f32 {
    0.03
}

const fn arm() -> f32 {
    0.4
}

const fn nearly_all() -> f32 {
    0.9
}

impl Expect {
    /// The shot that it is about, if it is about a shot.
    pub fn shot(&self) -> Option<&str> {
        match self {
            Self::Sees { shot, .. }
            | Self::Hides { shot, .. }
            | Self::ShowsFace { shot, .. }
            | Self::Reads { shot, .. }
            | Self::LeftOf { shot, .. }
            | Self::Fills { shot, .. }
            | Self::Goes { shot, .. }
            | Self::CameraHeight { shot, .. } => Some(shot),
            Self::Near { .. } | Self::Faces { .. } | Self::Holds { .. } | Self::Misses { .. } => None,
        }
    }

    /// Every person and prop that it names.
    pub fn names(&self) -> Vec<&str> {
        match self {
            Self::Sees { what, .. }
            | Self::Hides { what, .. }
            | Self::Reads { what, .. }
            | Self::Fills { what, .. }
            | Self::Goes { what, .. } => {
                vec![what]
            }
            Self::ShowsFace { who, .. } => vec![who],
            Self::LeftOf { what, of, .. } => vec![what, of],
            Self::CameraHeight { .. } => vec![],
            Self::Near { who, to, .. } | Self::Faces { who, to, .. } => vec![who, to],
            Self::Holds { who, prop, .. } => vec![who, prop],
            Self::Misses { what, who, .. } => vec![what, who],
        }
    }
}
