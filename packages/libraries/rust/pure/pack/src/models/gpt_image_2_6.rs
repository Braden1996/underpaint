//! GPT Image 2.6, from its published interface in December 2026 and from ten frames.

use super::{Habit, Image};

pub(super) const GPT_IMAGE_2_6: Image = Image {
    id: "gpt_image_2_6",
    name: "GPT Image 2.6",
    words: 300,
    images: 16,
    size: "2k",
    settings: &[("quality", "high")],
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
        Habit {
            says: "It makes people in action much larger than the plan has them. Measure them with `match`.",
            tries: 2,
        },
        Habit { says: "Its action frames look painted. Its close-ups of faces and creatures do not.", tries: 6 },
        Habit { says: "A second pass over its own picture loses the detail of skin and cloth.", tries: 1 },
    ],
};
