//! What a body does at speed, and what happens to nobody in particular.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A move with the whole body, from one place to another. The plain guide shows how low and how far it goes, and the
/// words say how a person does it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Stunt {
    /// Sideways over one shoulder and along the ground, and up again: under a door that comes down.
    Roll,
    /// On one hip, with a leg ahead and a hand behind.
    Slide,
    /// Headlong, through the air and onto both hands.
    Dive,
    /// A foot catches, the body pitches forward, and the next steps save it.
    Stumble,
}

/// Something that happens at one moment of a shot and belongs to nobody in the cast: a door bursts, a wolf hits a wall.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Event {
    /// The scene's clock.
    pub time: f32,
    /// What happens and what causes it, as a whole sentence: "The wolf comes out too fast to turn and takes the far
    /// wall with its shoulder."
    pub what: String,
}
