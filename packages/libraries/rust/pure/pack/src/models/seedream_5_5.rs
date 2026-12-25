//! Seedream 5.5, from its published interface in December 2026 and from sixteen frames.

use super::{Habit, Image};

pub(super) const SEEDREAM_5_5: Image = Image {
    id: "seedream_5_5",
    name: "Seedream 5.5",
    words: 300,
    images: 10,
    size: "2k",
    settings: &[],
    shapes: &[
        ("21:9", 21.0 / 9.0),
        ("16:9", 16.0 / 9.0),
        ("3:2", 1.5),
        ("4:3", 4.0 / 3.0),
        ("1:1", 1.0),
        ("3:4", 0.75),
        ("2:3", 2.0 / 3.0),
        ("9:16", 9.0 / 16.0),
    ],
    habits: &[
        Habit { says: "It has the best light of a film of the image models that we tried.", tries: 5 },
        Habit { says: "It softens hands that move, also when nobody asks for it.", tries: 1 },
        Habit { says: "It keeps a tilted room, and may tilt the whole camera with it.", tries: 1 },
        Habit { says: "It moved the camera of the plan in four frames of nine. `match` measures it.", tries: 9 },
    ],
};
