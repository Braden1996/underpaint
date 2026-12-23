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
    /// How they carry themselves when they stand and walk.
    #[serde(default)]
    pub manner: Manner,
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
    /// Face a bearing, while standing.
    Turn { to: f32, start: f32 },
    /// Keep a prop in one hand. A prop that lies somewhere is picked up at `start`, and falls at `end`.
    Hold {
        prop: String,
        hand: Hand,
        #[serde(default)]
        grip: Grip,
        start: f32,
        end: f32,
    },
    /// Put a hand on somebody or something. The hand is there from `start` to `end`.
    Reach {
        at: String,
        #[serde(default)]
        spot: Spot,
        hand: Hand,
        start: f32,
        end: f32,
    },
    /// Hand over a prop that this person holds. Both hands are on it at `start`.
    Give {
        prop: String,
        to: String,
        /// The hand that takes it.
        #[serde(default)]
        hand: Hand,
        start: f32,
    },
    /// Hit somebody or something, with the hand or with what it holds. It lands at `start`.
    Strike {
        at: String,
        #[serde(default)]
        spot: Spot,
        hand: Hand,
        start: f32,
    },
    /// Swing a door or a lid round its side edge. The hand is on it at `start`.
    Open {
        prop: String,
        hand: Hand,
        /// The edge that does not move, as seen from the back of the prop.
        hinge: Hand,
        /// How far it turns, clockwise from above.
        degrees: f32,
        start: f32,
        end: f32,
    },
    /// Take a pose at `start`, and leave it at `end`.
    Pose {
        pose: Pose,
        /// The prop to sit on.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on: Option<String>,
        start: f32,
        end: f32,
    },
    /// Speak a line.
    Say { line: String, start: f32, end: f32 },
}

/// How a hand keeps a prop.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Grip {
    /// It hangs under the hand: a lantern, a bucket, a bag.
    #[default]
    Hang,
    /// It points away from the hand by its base: a sword, a gun, a wand.
    Point,
    /// It stands upright: a staff, a torch, a cup.
    Upright,
}

/// The place on somebody that a hand goes to. A thing is touched at its nearest place.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Spot {
    Head,
    /// The nearer shoulder.
    Shoulder,
    #[default]
    Chest,
    Waist,
    /// The nearer hand.
    Hand,
}

/// How a body is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Pose {
    Bow,
    Crouch,
    Kneel,
    Sit,
    /// On the back. With nothing to lie on, this is also a fall.
    Lie,
}

/// How a person goes from place to place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Pace {
    Stroll,
    Walk,
    Run,
}

/// How somebody stands and walks. Each one is a recording of a real person.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Manner {
    #[default]
    Plain,
    /// Broad and slow, with the arms held off a big body.
    Heavy,
    /// Bent forward, with quick steps.
    Hurried,
    /// Bent, with short and careful steps.
    Old,
    /// The chest out and the head high.
    Proud,
    /// The head down and the arms loose.
    Sad,
    Angry,
    /// Unsteady, also when standing.
    Drunk,
    /// Spares the left leg.
    Limping,
}

/// A hand, from the point of view of its owner.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Hand {
    Left,
    #[default]
    Right,
}
