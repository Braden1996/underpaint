//! The words for how somebody stands, goes and holds.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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
    /// Tucked under the arm, with the hand around the front of the prop.
    Tuck,
}

/// How a body is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Pose {
    Bow,
    Crouch,
    Kneel,
    Sit,
    /// Astride a saddle or a back, right above the place where they stand, with a leg on each side.
    Ride,
    /// On the back. With nothing to lie on, this is also a fall.
    Lie,
    /// On the front, with the hips on the floor and the chest up. With `on`, the chest is at the edge ahead of them, and
    /// bends down over it as far as a hand has to reach: to haul somebody up.
    Prone,
    /// By both hands from the nearest top edge of `on`, with the body below it and the feet against the wall, if there is
    /// one. A hand that does something else lets go. After it they come up over the edge.
    Hang,
}

/// How a person goes from place to place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Pace {
    Stroll,
    Walk,
    /// A steady run, as for a bus: 2 to 6.5 metres in a second. From somebody who is hunted it looks like a jog.
    Run,
    /// Flat out, for their life: 5.5 to 9.5 metres in a second.
    Sprint,
}

impl Pace {
    /// Whether both feet leave the ground in every step.
    pub const fn runs(self) -> bool {
        matches!(self, Self::Run | Self::Sprint)
    }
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
