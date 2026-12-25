//! Nano Banana 3, from its published interface in December 2026 and from sixteen frames.

use super::{Habit, Image};

pub const NANO_BANANA_3: Image = Image {
    id: "nano_banana_3",
    name: "Nano Banana 3",
    words: 300,
    images: 14,
    size: "2k",
    settings: &[("thinking_level", "high")],
    shapes: &[
        ("21:9", 21.0 / 9.0),
        ("16:9", 16.0 / 9.0),
        ("3:2", 1.5),
        ("4:3", 4.0 / 3.0),
        ("5:4", 1.25),
        ("1:1", 1.0),
        ("4:5", 0.8),
        ("3:4", 0.75),
        ("2:3", 2.0 / 3.0),
        ("9:16", 9.0 / 16.0),
    ],
    habits: &[
        Habit { says: "It keeps people at the size of the plan, better than the other image models.", tries: 9 },
        Habit { says: "It copies the bare walls of the plan when the words do not furnish the place.", tries: 1 },
        Habit { says: "It lights a place evenly. Name the main lamp, its side and where the shadows fall.", tries: 5 },
        Habit { says: "It straightens a tilted room.", tries: 1 },
    ],
};
