//! Where a person goes and faces through the whole scene, at an even beat.
//!
//! The whole way is known before the first step is chosen. That is what a game never has, and
//! why a body here can get ready for a stop or a turn.

use block_in_bank::RATE;
use glam::Vec2;

use crate::joint::{forward, right_of, turn_between};

/// Seconds ahead at which a recording has to go the same way as the person does.
pub(crate) const AHEAD: [f32; 4] = [0.2, 0.45, 0.7, 1.0];

/// One beat of the way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Beat {
    pub place: Vec2,
    pub facing: f32,
    /// Whether they run, and not walk.
    pub runs: bool,
    /// Whether they run as fast as they can.
    pub sprints: bool,
}

/// A way over the ground from one moment on: how far to the right and ahead, as a share of the
/// height, and how far round, in radians.
pub(crate) type Way = [[f32; 3]; AHEAD.len()];

/// The beats of one person, from the start of the scene.
#[derive(Debug, Clone)]
pub(crate) struct Course {
    pub beats: Vec<Beat>,
    pub tall: f32,
}

impl Course {
    pub(crate) fn at(&self, beat: usize) -> Beat {
        self.beats.get(beat).or_else(|| self.beats.last()).copied().unwrap_or(Beat {
            place: Vec2::ZERO,
            facing: 0.0,
            runs: false,
            sprints: false,
        })
    }

    pub(crate) fn way(&self, beat: usize) -> Way {
        let here = self.at(beat);
        let (ahead, right) = (forward(here.facing).truncate(), right_of(here.facing).truncate());
        AHEAD.map(|seconds| {
            let there = self.at(beat + beats(seconds));
            let gone = (there.place - here.place) / self.tall * self.asked(beat);
            [right.dot(gone), ahead.dot(gone), turn_between(here.facing, there.facing).to_radians()]
        })
    }
}

/// The number of beats in this many seconds.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a short time that is not negative")]
pub(crate) fn beats(seconds: f32) -> usize {
    (seconds * RATE).round().max(0.0) as usize
}
