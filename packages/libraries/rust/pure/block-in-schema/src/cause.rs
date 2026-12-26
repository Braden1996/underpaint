//! What makes things happen, and what lets a thing fall, swing or slide by its own weight.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::manner::Hand;

/// One thing that happens, and that other things answer to: gravity turns, somebody kicks a wedge out, a wolf comes
/// through a wall. What waits for it does nothing before it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cause {
    pub id: String,
    /// The scene's clock.
    pub at: f32,
    /// What happens, as a whole sentence: "The floor of the corridor rolls away to the left."
    pub does: String,
    /// The cause that this one follows from. It cannot come before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// The person who does it. They have to be able to reach `of` at that second.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// The person or the prop that it happens to, or that does it by itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
    /// Which way everything falls from then on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gravity: Option<Pull>,
    /// A push that `of` gets, as metres in a second it goes east, north and up. It needs a `body`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push: Option<[f32; 3]>,
    /// The people who notice it. Each of them has to do something about it, and only after it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<String>,
}

/// The way that things fall.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Pull {
    /// East, north and up. `[0, 0, -1]` is as usual, `[1, 0, 0]` makes a wall in the east the floor, and `[0, 0, 0]`
    /// lets everything float. Its length is how strong it is: 1 is that of the earth.
    pub down: [f32; 3],
    /// Seconds in which it gets there.
    #[serde(default)]
    pub over: f32,
}

/// A real weight. The prop then rests, falls, swings and is pushed as physics says, together with all that is `on` it,
/// and needs no `moves`. The guide film shows it a little soft while it falls, so that the video model finds the detail.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Body {
    /// Kilograms. Without it, what a thing of this size and material weighs, hollow as furniture is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<f32>,
    /// The cause that sets it free. Until then nothing moves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// What it hangs from, turns on or slides along.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint: Option<Joint>,
    /// It breaks when it hits something at this speed, in metres in a second: a vase at 2, a chair at 6.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breaks: Option<f32>,
    /// The share of its speed that it bounces back with. Keep it low: the video model bounces things in its own way.
    #[serde(default = "dull")]
    pub bounce: f32,
    /// How well it holds on to what it lies on: ice is 0.05, wood 0.5, rubber 1.
    #[serde(default = "firm")]
    pub grip: f32,
    /// How soft the guide film shows it at its fastest, from 0 to 1.
    #[serde(default = "soft")]
    pub soft: f32,
}

/// What keeps a body from going where it likes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Joint {
    /// It hangs by the middle of its top: a lamp on a chain, a painting on a wire.
    Hang {
        /// Metres from its top to the hook.
        long: f32,
        /// It tears off when it is pulled with this many times its own weight.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        holds: Option<f32>,
    },
    /// It goes only along a line, as a stone door does in its grooves: east, north and up.
    Rail { along: [f32; 3] },
    /// It turns round one of its side edges, as a door does.
    Hinge {
        /// The edge that does not move, as seen from the back of the prop.
        side: Hand,
    },
}

const fn dull() -> f32 {
    0.05
}

const fn firm() -> f32 {
    0.5
}

const fn soft() -> f32 {
    0.45
}

impl Default for Body {
    fn default() -> Self {
        Self { weight: None, until: None, joint: None, breaks: None, bounce: dull(), grip: firm(), soft: soft() }
    }
}

#[cfg(test)]
mod tests {
    use super::Body;

    #[test]
    fn an_empty_body_is_the_usual_one() {
        let read: Body = serde_json::from_str("{}").unwrap();
        assert_eq!(read, Body::default());
        assert!(serde_json::from_str::<Body>(r#"{ "heavy": true }"#).is_err());
    }
}
