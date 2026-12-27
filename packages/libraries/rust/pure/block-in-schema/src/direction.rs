//! Staging commitments. These describe intent that cannot be inferred from geometry alone.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The camera and the model must see the same performance. Times are on the scene clock.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Direction {
    /// Keep the dimensions fixed, and bound travel in metres per second, including through a cut.
    Fixed { what: String, speed: f32 },
    /// A person must keep running right up to this cause.
    RunThrough { who: String, cause: String },
    /// The helper keeps a palm within 4 cm of a wrist throughout the grip spanning the end of this hang.
    Assist { who: String, by: String, edge: String },
    /// The waist stays above this surface throughout the interval.
    Support { who: String, on: String, start: f32, end: f32 },
    /// The centre of a prop follows the carrier until release. Distance in metres from the chest.
    Carry { who: String, what: String, start: f32, end: f32, distance: f32 },
    /// The speaker must be visible even for a line with no recording.
    OnCamera { who: String },
    /// Require a named person at a particular standing height in metres.
    Cast { who: String, height: f32 },
}
