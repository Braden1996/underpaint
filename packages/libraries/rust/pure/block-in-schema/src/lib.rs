//! The scene: every type an agent can write, and how it is stored.
//!
//! These types are the one source of truth. The JSON Schema, and the TypeScript types that come
//! from it, are printed from here, so an editor, the linter and the renderer cannot disagree.
//!
//! Distances are metres and times are seconds. A place on the ground is `[east, north]`. A
//! bearing is in degrees, clockwise from north.

mod blur;
mod cause;
mod change;
mod detail;
mod direction;
mod expect;
mod language;
mod manner;
mod moved;
mod movie;
mod paint;
mod rig;
mod shot;
mod sound;
mod stage;
mod store;
mod stunt;

pub use blur::Blur;
pub use cause::{Body, Cause, Joint, Pull};
pub use change::{Outfit, Scenery, Turning, Worn};
pub use detail::{Detail, Likeness};
pub use direction::Direction;
pub use expect::{Expect, Way};
pub use language::{
    Attention, Beat, Blend, CameraMotion, FilmLanguage, Genre, Preferences, Profile, Purpose, Rhythm, Variation,
    Viewpoint,
};
pub use manner::{Grip, Hand, Manner, Pace, Pose};
pub use moved::{Build, Key, Stand};
pub use movie::{Entry, Kind, Made, Movie, Own, Placed, Reference, Sequence, Setting, Shows, Style, Version};
pub use paint::{Colour, Cut, Floor, Glow, Head, Light, Material, Shape, Sky, Wears};
pub use rig::{CameraAnchor, CameraBase, CameraCue, CameraEase, CameraHorizon, CameraRig};
pub use shot::{Angle, Move, Operator, Shot, Side, Size};
pub use sound::{Level, Noise, Reader, Sound, Voice};
pub use stage::{Action, Form, Front, Ground, Performer, Prop, Spot};
pub use store::{ReadError, from_json, from_msgpack, to_json, to_msgpack};
pub use stunt::{Event, Stunt};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The version of the scene format that this crate reads and writes.
pub const VERSION: u16 = 1;

/// Optional contact solves. Empty settings leave every original pose untouched.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Motion {
    /// Keep the balls of the named runners' feet planted during recorded stance.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feet: Vec<String>,
    /// Coordinate the running gait, pelvis and arm swing of these performers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stride: Vec<String>,
    /// Preserve the original human stride in each interval of scene seconds around impacts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub protect: Vec<[f32; 2]>,
    /// Fit the four legs of these named beasts to their moving supports.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paws: Vec<String>,
    /// Close small reachable gaps in scripted hand contacts.
    #[serde(default)]
    pub hands: bool,
}

impl Motion {
    const fn empty(&self) -> bool {
        self.feet.is_empty() && self.stride.is_empty() && self.paws.is_empty() && self.protect.is_empty() && !self.hands
    }
}

/// One scene: a stage, the people on it, and the shots that film them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    /// The scene format, always 1 for now.
    pub version: u16,
    /// A short name in kebab-case, used for file names.
    pub id: String,
    /// Frames in each second of the finished film.
    pub fps: u16,
    /// The width and height of the film in pixels. Both are even.
    #[serde(default = "wide_picture")]
    pub picture: [u16; 2],
    /// How the finished film looks: the place, the light and the style. For the video model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// A finished picture of the place and the light, as a path from the scene file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// A finished picture of the sky, when `image` does not show it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sky: Option<String>,
    /// The set of the movie's library that the scene plays in, and its version: "shop" or "shop/night".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The places that the scene goes through without a cut, from the first on. `look` then says only what is true of all.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scenery: Vec<Scenery>,
    #[serde(default)]
    pub light: Light,
    #[serde(default)]
    pub ground: Floor,
    /// Walls, doors, tables and everything else that does not act.
    #[serde(default)]
    pub props: Vec<Prop>,
    /// The people, and what each one does.
    #[serde(default)]
    pub cast: Vec<Performer>,
    /// The shots in the order they are cut together.
    #[serde(default)]
    pub shots: Vec<Shot>,
    /// Optional directing preferences. Dialogue and silent reactions can invite suggestions without a beat.
    #[serde(default, rename = "filmLanguage", skip_serializing_if = "Option::is_none")]
    pub film_language: Option<FilmLanguage>,
    /// What is heard besides the spoken lines.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sounds: Vec<Sound>,
    /// What makes things happen: gravity turns, a wedge is kicked out. A scene that has any is held to it: each thing that
    /// moves then needs a `body`, or a `movedBy` that says what moves it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub causes: Vec<Cause>,
    /// How much the guide film shows of whom, where that is not left to Underpaint.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guide: Vec<Detail>,
    /// Where the guide film goes soft. Ordinary moments need none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blurs: Vec<Blur>,
    /// What must be true when the scene is filmed. `check` proves each one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub expect: Vec<Expect>,
    /// Physical and performance commitments for a directed scene.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub direction: Vec<Direction>,
    /// Optional contact corrections measured by the motion rehearsal.
    #[serde(default, skip_serializing_if = "Motion::empty")]
    pub motion: Motion,
}

const fn wide_picture() -> [u16; 2] {
    [1280, 536]
}
