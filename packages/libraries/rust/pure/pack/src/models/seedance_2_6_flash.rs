//! Seedance 2.6 Flash, from its published interface in December 2026 and from one take with two spoken lines.

use super::{Habit, SHAPES, Video};

pub(super) const SEEDANCE_2_6_FLASH: Video = Video {
    id: "seedance_2_6_flash",
    name: "Seedance 2.6 Flash",
    // Nobody has tried how many it plays. This is what its larger sister does.
    words: 600,
    seconds: [4, 30],
    fps: [24, 60],
    pixels: [409_600, 8_295_044],
    images: 10,
    recordings: 5,
    recording: [2.0, 30.0],
    first: "720p",
    shapes: SHAPES,
    habits: &[
        Habit {
            says: "It puts a recorded line on the right lips, at the second that the words give, and turns people to each other.",
            tries: 1,
        },
        Habit {
            says: "Without a guide film the camera falls back, and faces get smaller than the words ask.",
            tries: 1,
        },
        Habit {
            says: "It lets things of a reference picture hang in the air when they were in flight there.",
            tries: 1,
        },
    ],
};
