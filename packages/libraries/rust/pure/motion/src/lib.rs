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
#[cfg(test)]
mod alive;
mod attend;
mod body;
mod choose;
mod course;
mod handle;
mod haze;
mod joint;
mod limbs;
mod plant;
mod ride;
mod solid;
mod stage;
mod take;
mod things;
mod time;
mod track;
mod tumble;

pub use body::{Bone, Figure, Loose, Marks, Part};
pub use handle::State;
pub use haze::{Haze, softness};
pub use joint::{bearing_of, forward, right_of, turn_between};
pub use solid::{Guise, Solid};
pub use stage::{Held, Meeting, Moment, Stage};
pub use time::{glide, lerp, smooth};
