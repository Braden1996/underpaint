//! Seedance 2.5, from its published interface in December 2026 and from our own takes.

use super::{Habit, SHAPES, Video};

pub const SEEDANCE_2_5: Video = Video {
    id: "seedance_2_5",
    name: "Seedance 2.5",
    // Published guides name 170 to 340 for several shots, and 320 worked in our own takes.
    words: 400,
    seconds: [4, 30],
    fps: [24, 60],
    pixels: [409_600, 8_295_044],
    images: 30,
    recordings: 10,
    recording: [2.0, 30.0],
    // The cheap draft. A finished draft can be made again at full size.
    first: "480p",
    shapes: SHAPES,
    habits: &[
        Habit { says: "It films measurements when the words hold measurements.", tries: 1 },
        Habit { says: "It starts a held shot on the hands and tilts up to the face when nobody forbids it.", tries: 1 },
        Habit { says: "It swaps two people at a cut when the words do not say who is on which side.", tries: 1 },
    ],
};
