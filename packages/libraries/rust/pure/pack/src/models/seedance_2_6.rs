//! Seedance 2.6, from its published interface in December 2026 and from four takes of one run.

use super::{Habit, SHAPES, Video};

pub(super) const SEEDANCE_2_6: Video = Video {
    id: "seedance_2_6",
    name: "Seedance 2.6",
    // It accepts 15,000 characters. The first two takes had 600 words, and guides ask for four or five beats in 30 seconds.
    words: 600,
    seconds: [4, 30],
    fps: [24, 60],
    pixels: [409_600, 8_295_044],
    images: 30,
    recordings: 10,
    recording: [2.0, 30.0],
    // It has no draft.
    first: "720p",
    shapes: SHAPES,
    habits: &[
        Habit { says: "It keeps to the second at which the words say that a thing happens.", tries: 2 },
        Habit {
            says: "It lands on each key frame and holds it. One with another camera than the guide becomes a leap.",
            tries: 1,
        },
        Habit {
            says: "With 1,000 words it plays the camera, and loses the changes of clothes and what bodies do.",
            tries: 2,
        },
        Habit { says: "It can open with people much larger than the guide has them. `review` measures it.", tries: 1 },
        Habit {
            says: "It can put the clothes of one place on somebody in another place, from the first second on.",
            tries: 2,
        },
        Habit {
            says: "It gives its start image back about 1.5% wider and 3% taller, and up to 4% lighter or darker.",
            tries: 6,
        },
        Habit {
            says: "With five events in four seconds it leaps to its key frames and misses its end image.",
            tries: 1,
        },
        Habit { says: "Without a last line that rules them out, captions can appear.", tries: 0 },
    ],
};
