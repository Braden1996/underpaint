//! What the camera does, in the words a film crew uses.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::moved::Stand;
use crate::rig::CameraRig;
use crate::stunt::Event;

/// One uninterrupted view, from one cut to the next.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Shot {
    pub id: String,
    /// The scene's clock at the first frame. Two shots of the same seconds give coverage.
    pub from: f32,
    pub seconds: f32,
    /// The person or prop that the shot is about.
    pub of: String,
    /// The person whose shoulder the camera looks over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over: Option<String>,
    pub size: Size,
    #[serde(default)]
    pub angle: Angle,
    /// Where the camera stands. Right is the subject's own right.
    #[serde(default)]
    pub side: Side,
    /// Whoever the subject deals with. `side` then counts from the way to them, wherever the subject looks, so
    /// that every shot of the two stays on one side of the line between them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toward: Option<String>,
    /// Focal length in millimetres, on a 36 mm wide sensor.
    pub lens: f32,
    #[serde(default, rename = "move")]
    pub moves: Vec<Move>,
    /// The way of a camera that no word describes: through a tunnel, out of somebody's eyes, after a dive. It takes the
    /// place of `side`, `angle`, `over`, `toward` and `move`. Two keys or more, in order of `time`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub path: Vec<Stand>,
    /// A base and timed camera movements, exclusive with a nonempty `move` or `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rig: Option<CameraRig>,
    #[serde(default)]
    pub operator: Operator,
    /// Props that are taken away for this shot, as a film crew takes out a wall to make room for
    /// the camera. They still throw their shadow, so the light does not change at the cut.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub without: Vec<String>,
    /// What happens in the shot, in a sentence or two. For the video model, which cannot see
    /// feelings, faces or weather in a clay film.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<String>,
    /// What happens at one moment and belongs to nobody in the cast, in order of `time`. The prompt puts each one between
    /// what people do then.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Event>,
    /// A finished picture of the place as this camera sees it, without people, as a path from the scene file. It keeps
    /// the room the same after a cut. `underpaint plates` draws what to paint it from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Rules this shot may break, by name, each with the reason.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub allow: BTreeMap<String, String>,
}

impl Shot {
    /// Whether this is the original camera controlled by the shot words alone.
    pub const fn automatic(&self) -> bool {
        self.rig.is_none() && self.path.is_empty()
    }
}

/// How much of a person the frame holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Size {
    /// The place, with small people in it.
    Establishing,
    /// The body in its place.
    Wide,
    /// The whole body.
    Full,
    /// From the thighs up.
    #[serde(rename = "medium full")]
    MediumFull,
    /// From the waist up.
    Medium,
    /// From the chest up.
    #[serde(rename = "medium close")]
    MediumClose,
    /// The face.
    Close,
    /// The eyes, or a detail.
    #[serde(rename = "extreme close")]
    ExtremeClose,
}

/// How high the camera stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Angle {
    #[serde(rename = "ground level")]
    GroundLevel,
    #[serde(rename = "low angle")]
    LowAngle,
    #[default]
    #[serde(rename = "eye level")]
    EyeLevel,
    #[serde(rename = "high angle")]
    HighAngle,
    #[serde(rename = "overhead")]
    Overhead,
    #[serde(rename = "dutch")]
    Dutch,
}

/// Where the camera stands around the subject, clockwise from the front.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Side {
    #[default]
    #[serde(rename = "front")]
    Front,
    #[serde(rename = "front right")]
    FrontRight,
    #[serde(rename = "right")]
    Right,
    #[serde(rename = "back right")]
    BackRight,
    #[serde(rename = "behind")]
    Behind,
    #[serde(rename = "back left")]
    BackLeft,
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "front left")]
    FrontLeft,
}

/// One camera move. A shot with no move is held still.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Move {
    #[serde(rename = "push in")]
    PushIn,
    #[serde(rename = "pull out")]
    PullOut,
    #[serde(rename = "orbit left")]
    OrbitLeft,
    #[serde(rename = "orbit right")]
    OrbitRight,
    #[serde(rename = "crane up")]
    CraneUp,
    #[serde(rename = "crane down")]
    CraneDown,
    #[serde(rename = "zoom in")]
    ZoomIn,
    #[serde(rename = "zoom out")]
    ZoomOut,
    #[serde(rename = "dolly zoom")]
    DollyZoom,
    /// Goes ahead of the subject and looks back, along the way that the subject takes: also round corners.
    #[serde(rename = "lead")]
    Lead,
    /// Goes after the subject, along the same way.
    #[serde(rename = "chase")]
    Chase,
}

/// Who holds the camera, and so how it follows a subject that moves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Operator {
    /// Nothing moves but the planned move.
    Locked,
    /// Stands, and turns after the subject.
    #[default]
    Tripod,
    /// Rolls along smoothly.
    Dolly,
    /// Walks along and floats a little.
    Steadicam,
    /// A person holds it.
    Handheld,
}
