//! What stands on the stage, and who acts on it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::paint::{Colour, Glow, Material, Shape, Wears};

/// A place on the ground, `[east, north]`, in metres.
pub type Ground = [f32; 2];

/// A plain form that stands in for a wall, a door, a table or a tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Prop {
    pub id: String,
    /// The middle of its base.
    pub at: Ground,
    /// Width, depth and height. Width is along east and depth along north, until `facing` turns it.
    pub size: [f32; 3],
    /// The bearing that its front points along.
    #[serde(default)]
    pub facing: f32,
    #[serde(default)]
    pub shape: Shape,
    #[serde(default)]
    pub material: Material,
    /// In place of the usual colour of the material.
    #[serde(default, alias = "color", skip_serializing_if = "Option::is_none")]
    pub colour: Option<Colour>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glow: Option<Glow>,
    /// The height of its base above the ground.
    #[serde(default)]
    pub lift: f32,
    /// What it is and how it looks in the finished film. For the video model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// A finished picture of it, as a path from the scene file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

/// One person on the stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Performer {
    pub id: String,
    /// Standing height.
    pub height: f32,
    /// Where they stand when the scene starts.
    pub at: Ground,
    /// The bearing they face when the scene starts.
    pub facing: f32,
    #[serde(default)]
    pub wears: Wears,
    /// Face, hair, build and clothes in the finished film. For the video model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// A finished picture of them, as a path from the scene file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// What they do, in order of `start`.
    #[serde(default)]
    pub actions: Vec<Action>,
}

/// One thing a person does.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Action {
    /// Go to a place in a straight line.
    Walk { to: Ground, pace: Pace, start: f32, end: f32 },
    /// Turn the head, and then the body, to a person or a prop.
    Look { at: String, start: f32 },
    /// Keep a prop in one hand.
    Hold { prop: String, hand: Hand, start: f32, end: f32 },
}

/// How a person goes from place to place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Pace {
    Stroll,
    Walk,
    Run,
}

/// A hand, from the point of view of its owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Hand {
    Left,
    Right,
}
