//! Clothes and places that become others while the camera runs. A video model that gets only the two ends leaps between them,
//! so the picture halfway is worth more than either.

use underpaint_pack::named;

use crate::chance::{Chance, Look, Moment};
use crate::keys::Kind;

/// The middle of every change in a shot, and the first frame in which it is done.
pub(crate) fn turnings(look: &Look<'_>) -> Vec<Chance> {
    let scene = look.stage.scene();
    let inside = |time: f32| time > look.shot.from && time < look.shot.from + look.shot.seconds;
    let mut all = Vec::new();
    for person in &scene.cast {
        for one in person.outfits.iter().filter(|one| inside(one.start.midpoint(one.end))) {
            let moment = |time: f32, fixes: &str| Moment {
                time,
                kind: Kind::Change,
                about: vec![person.id.as_str()],
                fixes: fixes.to_owned(),
                room: [(one.end - one.start) * 0.15, (one.end - one.start) * 0.15],
            };
            let who = named(&person.id);
            let half = moment(one.start.midpoint(one.end), "Both outfits, with the border between them");
            all.push(look.best(half, format!("Half of {who}'s clothes have changed")));
            if inside(one.end) {
                let done = moment(one.end, "The new clothes, whole");
                all.push(Chance { weight: 0.7, ..look.best(done, format!("{who} wears the new clothes")) });
            }
        }
    }
    for one in scene.scenery.iter().filter(|one| one.end > one.start && inside(one.start.midpoint(one.end))) {
        let moment = Moment {
            time: one.start.midpoint(one.end),
            kind: Kind::Place,
            about: Vec::new(),
            fixes: "Both places, with the border between them".to_owned(),
            room: [(one.end - one.start) * 0.2, (one.end - one.start) * 0.2],
        };
        all.push(look.best(moment, "One place gives way to the next".to_owned()));
    }
    all
}
