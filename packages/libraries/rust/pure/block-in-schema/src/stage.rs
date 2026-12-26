//! What stands on the stage, and who acts on it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::cause::Body;
use crate::change::Outfit;
use crate::manner::{Hand, Manner, Pace, Pose};
use crate::moved::{Build, Key};
use crate::paint::{Colour, Glow, Material, Shape, Wears};
use crate::sound::Voice;
use crate::stunt::Stunt;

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
    /// How far its top leans, in degrees round the middle of its base: forward along `facing`, and then to its right.
    /// `[90, 0]` lies on its front, and `[180, 0]` hangs down from its base.
    #[serde(default, skip_serializing_if = "level")]
    pub tilt: [f32; 2],
    /// The prop or the person that carries it. `at`, `lift` and `facing` are then measured from the middle of the base
    /// of that prop, or from the `spot` on that person: right, ahead and up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    /// The place on the person that carries it: ears go on the head, a pack goes on the chest. `hand` is the right one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spot: Option<Spot>,
    /// How it moves by itself: a gem that lights, a dial that turns, a ship. In order of `time`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub moves: Vec<Key>,
    /// What moves it when its `moves` do: "its engine", "a spell". Whatever has no such thing falls, and needs a `body`.
    #[serde(default, rename = "movedBy", skip_serializing_if = "Option::is_none")]
    pub moved_by: Option<String>,
    /// Its real weight. Physics then says how it rests, falls, swings and slides.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
    /// Who or what this is in the movie's library, and in which version: "ada" or "ada/travelling". The look and the
    /// picture then come from there, unless they stand here too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is: Option<String>,
    /// What it is and how it looks in the finished film. For the video model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// A finished picture of it, as a path from the scene file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// What only its front has, for a thing with two sides: "the red wax seal". The prompt then says in every shot
    /// which side the camera sees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub front: Option<String>,
    /// What its other side looks like: "blank paper".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back: Option<String>,
    /// How it moves in the finished film: "gallops, with its mane in the wind". For the video model, which does not see it in
    /// the plain guide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub does: Option<String>,
    /// What stands in the plain guide for it and for every prop on it: one solid with a clear front. A model copies the legs
    /// and the wings that it sees. An empty list leaves it out of the guide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guide: Option<Vec<Form>>,
}

/// One form of the plain guide. It goes along with its prop, and is measured from the middle of the base of that prop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Form {
    /// The middle of its base: right and ahead.
    #[serde(default)]
    pub at: Ground,
    #[serde(default)]
    pub lift: f32,
    /// Width, depth and height.
    pub size: [f32; 3],
    #[serde(default)]
    pub shape: Shape,
    /// How far its top leans, in degrees: forward, and then to its right.
    #[serde(default, skip_serializing_if = "level")]
    pub tilt: [f32; 2],
    /// A colour of its own, for something that plays a part: the words then call it by that colour. Without it, it is grey.
    #[serde(default, alias = "color", skip_serializing_if = "Option::is_none")]
    pub colour: Option<Colour>,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde passes every field by reference")]
fn level(tilt: &[f32; 2]) -> bool {
    tilt.iter().all(|degrees| *degrees == 0.0)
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
    /// The prop that carries them for the whole scene: a horse, a ship. `at`, `facing` and every walk are then measured
    /// from the middle of its base, and their feet are level with that base. To ride, sit on a saddle that has the same `on`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    #[serde(default)]
    pub manner: Manner,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<Build>,
    #[serde(default)]
    pub wears: Wears,
    /// Who or what this is in the movie's library, and in which version: "ada" or "ada/travelling". The look and the
    /// picture then come from there, unless they stand here too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is: Option<String>,
    /// Face, hair, build and clothes in the finished film. For the video model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// A finished picture of them, as a path from the scene file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// A finished picture of the face from close by, when `image` shows all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<String>,
    /// Other clothes that they come to wear while the camera runs, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outfits: Vec<Outfit>,
    /// How they speak in the animatic. Without it they get a voice that no other person of the scene has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<Voice>,
    /// What they do, in order of `start`.
    #[serde(default)]
    pub actions: Vec<Action>,
}

/// One thing a person does.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Action {
    /// Go to a place in a straight line.
    Walk {
        to: Ground,
        pace: Pace,
        start: f32,
        end: f32,
        /// How the actor plays it: body, breath, weight and cause. Only the video model reads it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<String>,
    },
    /// Go to a place with the whole body: roll, slide, dive or stumble. It starts from the run or the walk before it.
    Stunt {
        stunt: Stunt,
        to: Ground,
        start: f32,
        end: f32,
        /// How the actor plays it: body, breath, weight and cause. Only the video model reads it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<String>,
    },
    /// Turn the head, and then the body, to a person or a prop.
    Look {
        at: String,
        start: f32,
        /// When the eyes go back to where they were: a glance. Without it, they stay until the next look.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        end: Option<f32>,
        /// How the actor plays it: body, breath, weight and cause. Only the video model reads it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<String>,
    },
    /// Face a bearing, while standing.
    Turn {
        to: f32,
        start: f32,
        /// How the actor plays it: body, breath, weight and cause. Only the video model reads it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<String>,
    },
    /// Keep a prop in one hand. A prop that lies somewhere is picked up at `start`, and falls at `end`.
    Hold {
        prop: String,
        hand: Hand,
        #[serde(default)]
        grip: Grip,
        /// Where its front points. A gift keeps its place in the air: what faced the giver faces away from the taker.
        #[serde(default)]
        front: Front,
        start: f32,
        end: f32,
        /// How the actor plays it: body, breath, weight and cause. Only the video model reads it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<String>,
    },
    /// Put a hand on somebody or something. The hand is there from `start` to `end`.
    Reach {
        at: String,
        #[serde(default)]
        spot: Spot,
        hand: Hand,
        start: f32,
        end: f32,
        /// How the actor plays it: body, breath, weight and cause. Only the video model reads it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<String>,
    },
    /// Hand over a prop that this person holds. Both hands are on it at `start`.
    Give {
        prop: String,
        to: String,
        /// The hand that takes it.
        #[serde(default)]
        hand: Hand,
        start: f32,
        /// How the actor plays it: body, breath, weight and cause. Only the video model reads it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<String>,
    },
    /// Do something to a prop that this person holds, so that it is different from then on: turn it over, open it,
    /// light it, break it. Every later shot is told how it looks now.
    Change {
        prop: String,
        /// What the hands do, as a sentence without the name: "breaks the seal with a thumb and unfolds the letter".
        does: String,
        /// Where its front points when it is done. Without it, nothing turns.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        front: Option<Front>,
        /// How it looks from then on: "open, creased in three, the broken seal at its edge". It takes the place of
        /// `front` and `back` of the prop.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        look: Option<String>,
        start: f32,
        end: f32,
    },
    /// Hit somebody or something, with the hand or with what it holds. It lands at `start`.
    Strike {
        at: String,
        #[serde(default)]
        spot: Spot,
        hand: Hand,
        start: f32,
        /// How the actor plays it: body, breath, weight and cause. Only the video model reads it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<String>,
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
        /// How the actor plays it: body, breath, weight and cause. Only the video model reads it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<String>,
    },
    /// Take a pose at `start`, and leave it at `end`.
    Pose {
        pose: Pose,
        /// The prop to sit, ride or lie on.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on: Option<String>,
        start: f32,
        end: f32,
        /// How the actor plays it: body, breath, weight and cause. Only the video model reads it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<String>,
    },
    /// Speak a line.
    Say {
        line: String,
        /// The person that it is said to. They are turned to while it is said.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<String>,
        /// A recording of the line, by its path from the scene. It goes with the request, so that the lips and the voice in the
        /// film are those of the recording.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file: Option<String>,
        start: f32,
        end: f32,
        /// How the actor plays it: body, breath, weight and cause. Only the video model reads it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<String>,
    },
    /// Act: what an actor does that the grey stage does not show, as a sentence without the name. "wipes both
    /// palms on the apron". Only the video model and the review read it.
    Act { does: String, start: f32, end: f32 },
}

impl Action {
    /// The second at which it starts, and the one at which it ends. A thing that is done at once has one of them.
    pub const fn time(&self) -> (f32, f32) {
        match self {
            Self::Walk { start, end, .. }
            | Self::Stunt { start, end, .. }
            | Self::Hold { start, end, .. }
            | Self::Reach { start, end, .. }
            | Self::Open { start, end, .. }
            | Self::Change { start, end, .. }
            | Self::Pose { start, end, .. }
            | Self::Say { start, end, .. }
            | Self::Act { start, end, .. } => (*start, *end),
            Self::Look { start, .. }
            | Self::Turn { start, .. }
            | Self::Give { start, .. }
            | Self::Strike { start, .. } => (*start, *start),
        }
    }

    /// What the actor is told about it.
    pub fn told(&self) -> Option<&str> {
        match self {
            Self::Act { does, .. } | Self::Change { does, .. } => Some(does),
            Self::Walk { how, .. }
            | Self::Stunt { how, .. }
            | Self::Look { how, .. }
            | Self::Turn { how, .. }
            | Self::Hold { how, .. }
            | Self::Reach { how, .. }
            | Self::Give { how, .. }
            | Self::Strike { how, .. }
            | Self::Open { how, .. }
            | Self::Pose { how, .. }
            | Self::Say { how, .. } => how.as_deref(),
        }
    }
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
    /// By its middle, in front of the hand: a shield, a book.
    Middle,
}

/// Where the front of a held prop points.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Front {
    /// Away from whoever holds it, so that others see it.
    #[default]
    Away,
    /// To the eyes of whoever holds it.
    Holder,
}

impl Front {
    #[must_use]
    pub const fn turned(self) -> Self {
        match self {
            Self::Away => Self::Holder,
            Self::Holder => Self::Away,
        }
    }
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
    /// Closes the hand round the nearer wrist. When two people do this to each other, each holds the wrist of the other.
    Wrist,
}
