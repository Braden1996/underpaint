//! Recordings of how a real person stands, walks, turns and runs.
//!
//! The recordings are pieces of the 100STYLE dataset by Ian Mason, Sebastian Starke and Taku
//! Komura, under CC BY 4.0. `people/README.md` says what was changed. `examples/cook.rs` makes
//! `people/people.bank` from the files of the dataset.
//!
//! A frame holds places on the body as shares of the height of the person, seen from the ground
//! under them and from the way they face: right, ahead, up.

mod codec;
mod frame;

use std::sync::LazyLock;

pub use codec::{decode, encode};
pub use frame::{Clip, Frame, Joint, Pose};

/// Frames in each second of a recording.
pub const RATE: f32 = 20.0;

/// Every recording, in one row of frames.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bank {
    pub clips: Vec<Clip>,
    pub frames: Vec<Frame>,
}

/// The recordings that come with Underpaint.
pub fn people() -> &'static Bank {
    static PEOPLE: LazyLock<Bank> = LazyLock::new(|| decode(include_bytes!("../people/people.bank")));
    &PEOPLE
}
