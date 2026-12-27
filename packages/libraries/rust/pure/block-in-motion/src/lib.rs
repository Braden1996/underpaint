//! Where everybody is, and how they stand, at any second.
//!
//! Everything here is a pure function of the scene and the time. Any frame can be asked for
//! first, and the answer never depends on the frames before it.
//!
//! Standing, walking, turning and running come from recordings of a real person. The row of
//! recorded moments that goes the way of the scene best is found once, when a [`Stage`] is
//! made. A foot that carries weight then stays where it is, and what the hands do is worked out
//! on top.

mod act;
mod active;
#[cfg(test)]
mod alive;
mod attend;
mod body;
mod choose;
mod course;
mod drag;
mod falls;
mod grasp;
mod handle;
mod haze;
mod hold;
mod impact;
mod joint;
mod limbs;
mod locomotion;
mod paws;
mod plant;
mod reach;
mod refilm;
mod ride;
mod solid;
mod sprint;
mod stage;
mod stance;
mod support;
mod take;
mod things;
mod time;
mod track;
mod tumble;

pub use active::{load_windows, needs_support};
pub use block_in_physics::{Kind, VERSION as PHYSICS};
pub use body::{Bone, Figure, Loose, Marks, Part};
pub use falls::whole as weighed;
pub use grasp::ContactGap;
pub use handle::State;
pub use haze::{Haze, softness};
pub use hold::Hung;
pub use impact::{Impact, Step};
pub use joint::{bearing_of, forward, right_of, turn_between};
pub use paws::Paw;
pub use ride::same_floor;
pub use solid::{Guise, Solid};
pub use stage::{Held, Meeting, Moment, Stage};
pub use stance::Footfall;
pub use support::{Load, Support};
pub use time::{glide, lerp, smooth};
