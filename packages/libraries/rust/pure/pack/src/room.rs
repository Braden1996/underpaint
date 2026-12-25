//! What the soft block in the plain guide means.

use underpaint_schema::{Action, Scene, Stunt};

use crate::words::{clock, colour, named};

/// Says for each roll, slide and dive that a shot shows when the solid is a block, and that the body fills only a part of it.
pub(crate) fn rooms(scene: &Scene) -> String {
    let mut lines = Vec::new();
    let mut film = 0.0;
    let mut stumbles = false;
    for shot in &scene.shots {
        let last = shot.from + shot.seconds;
        for (index, person) in scene.cast.iter().enumerate() {
            for action in &person.actions {
                let Action::Stunt { stunt, start, end, .. } = action else { continue };
                if *end <= shot.from || *start >= last {
                    continue;
                }
                let does = match stunt {
                    Stunt::Roll => "rolling over the ground there",
                    Stunt::Slide => "sliding there, feet first, with the feet in its low end",
                    Stunt::Dive => "diving to the ground there",
                    Stunt::Stumble => {
                        stumbles = true;
                        continue;
                    }
                };
                let at = |time: f32| clock((time.clamp(shot.from, last) - shot.from) + film);
                lines.push(format!(
                    " From {} to {} seconds the {} solid softens into a block with faded edges: {} is {does}.",
                    at(*start),
                    at(*end),
                    colour(index),
                    named(&person.id),
                ));
            }
        }
        film += shot.seconds;
    }
    if !lines.is_empty() {
        lines.push(
            " The block is no shape to copy. It marks how much room the move takes, how low it stays and how fast it goes, \
             and the body fills only a part of it, in the way that the words say."
                .to_owned(),
        );
    }
    if stumbles {
        lines.push(
            " Where a solid tips over, it shows only where the body is, and the words say what it does.".to_owned(),
        );
    }
    lines.concat()
}
