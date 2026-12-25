//! Who and what can be seen, and for how long.

use std::iter::successors;

use rayon::prelude::*;
use serde::Serialize;
use underpaint_facts::seen_of;
use underpaint_motion::Stage;
use underpaint_pack::handled;
use underpaint_schema::Shot;

/// Looks at the picture in each second.
const RATE: f32 = 6.0;
/// Below this share of the height of the picture nobody would say that they saw it.
const SPECK: f32 = 0.03;

/// One stretch of a shot in which somebody or something is in the picture, in seconds of the scene's film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sight {
    /// A person or a prop.
    pub of: String,
    pub start: f32,
    pub end: f32,
}

/// Everybody, and every thing that somebody holds or that the scene describes, in the picture during `shot`, which starts at `film`.
pub(crate) fn sights(stage: &Stage<'_>, shot: &Shot, film: f32) -> Vec<Sight> {
    let count = (shot.seconds * RATE).ceil().max(1.0);
    let step = shot.seconds / count;
    let props = &stage.scene().props;
    let handled = handled(stage.scene());
    let told = |id: &str| handled.contains(id) || props.iter().any(|prop| prop.id == id && prop.look.is_some());
    let looks: Vec<f32> = successors(Some(0.0), |look| Some(look + 1.0).filter(|next| *next < count)).collect();
    let pictures: Vec<(f32, Vec<String>)> = looks
        .par_iter()
        .map(|look| {
            // The middle of a step speaks for all of it.
            let there = seen_of(stage, shot, (look + 0.5).mul_add(step, shot.from), told);
            (film + look * step, there.into_iter().filter(|one| one.tall > SPECK).map(|one| one.name).collect())
        })
        .collect();
    let mut found: Vec<Sight> = Vec::new();
    for (start, names) in pictures {
        for of in names {
            let end = start + step;
            match found.iter_mut().rev().find(|sight| sight.of == of) {
                Some(last) if start - last.end < step / 2.0 => last.end = end,
                _ => found.push(Sight { of, start, end }),
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use underpaint_motion::Stage;
    use underpaint_schema::from_json;

    use super::sights;

    #[test]
    fn nobody_is_seen_before_they_come_in() {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let stage = Stage::new(&scene);
        let first = &scene.shots[0];
        let sights = sights(&stage, first, 10.0);
        assert!(sights.iter().any(|sight| sight.of == "wren"), "{sights:?}");
        assert!(!sights.iter().any(|sight| sight.of == "osric"), "{sights:?}");
        let ends = 10.0 + first.seconds + 0.001;
        assert!(sights.iter().all(|sight| sight.start >= 10.0 && sight.start < sight.end && sight.end <= ends));
    }
}
