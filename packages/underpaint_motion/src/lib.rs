//! Where everybody is, and how they stand, at any second.
//!
//! Everything here is a pure function of the scene and the time. Any frame can be asked for
//! first, and the answer never depends on the frames before it.
//!
//! The walk is computed and not recorded. Feet stay where they land and legs reach them, so
//! nobody slides. It is meant for planning a shot, and recorded movement will replace it.

mod act;
mod body;
mod gait;
mod joint;
mod limbs;
mod solid;
mod stage;
mod time;
mod track;

pub use body::{Bone, Figure, Marks, Part};
pub use joint::{bearing_of, forward, right_of, turn_between};
pub use solid::Solid;
pub use stage::{Held, Meeting, Moment, Stage};
pub use time::{lerp, smooth};
