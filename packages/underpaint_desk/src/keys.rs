//! The moments of a scene that a storyboard has to show.

use serde::Serialize;
use underpaint_facts::seen;
use underpaint_motion::Stage;
use underpaint_pack::{Deed, deeds};
use underpaint_schema::{Action, Performer, Scene, Shot};

/// The most pictures for one shot. A model that gets more hurries from pose to pose.
const MOST: usize = 4;
/// Seconds between two moments that look different.
const APART: f32 = 0.7;
/// The share of a line after which the mouth is open and the face has turned.
const SPOKEN: f32 = 0.35;

/// One moment that has to look right.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Key {
    pub shot: String,
    /// The second of the finished film, and that of the scene.
    pub film: f32,
    pub scene: f32,
    /// Why this moment: "Wren hands the letter to Osric".
    pub why: String,
    /// Everybody in the picture, from left to right.
    pub people: Vec<String>,
}

/// A moment that could be a key, and how much is lost without it.
struct Chance {
    time: f32,
    worth: u8,
    why: String,
}

/// The key frames of the whole film: how each shot opens, and then what changes in it.
pub fn keys(stage: &Stage<'_>) -> Vec<Key> {
    let mut film = 0.0;
    let mut keys = Vec::new();
    for shot in &stage.scene().shots {
        for chance in chosen(chances(stage, shot)) {
            let people = seen(stage, shot, chance.time).into_iter().filter(|one| one.person).map(|one| one.name);
            keys.push(Key {
                shot: shot.id.clone(),
                film: film + chance.time - shot.from,
                scene: chance.time,
                why: chance.why,
                people: people.collect(),
            });
        }
        film += shot.seconds;
    }
    keys
}

fn chances(stage: &Stage<'_>, shot: &Shot) -> Vec<Chance> {
    let scene = stage.scene();
    let told = deeds(stage, shot);
    // The very first frame is often blurred in a finished film.
    // A gift or a blow just after it says more, and takes its place.
    let opens = shot.seconds.mul_add(0.02, shot.from);
    let mut all = vec![Chance { time: opens, worth: 3, why: opening(&told, opens) }];
    let last = shot.seconds.mul_add(0.98, shot.from);
    for (person, action) in acts(scene) {
        let Some((time, worth)) = moment(action) else { continue };
        if !(shot.from..=last).contains(&time) {
            continue;
        }
        // What nobody sees has no words, and needs no picture.
        let start = action.time().0;
        let deed = told.iter().filter(|deed| (deed.start - start).abs() < 0.01 && same(&deed.who, &person.id));
        let deed = deed.max_by_key(|deed| deed.does.len());
        all.extend(deed.map(|deed| Chance { time, worth, why: format!("{} {}", deed.who, deed.does) }));
    }
    all
}

/// Whether a name in a sentence is that of a person in the scene.
fn same(named: &str, id: &str) -> bool {
    named.to_lowercase() == id.replace('-', " ").to_lowercase()
}

fn acts(scene: &Scene) -> impl Iterator<Item = (&Performer, &Action)> {
    scene.cast.iter().flat_map(|person| person.actions.iter().map(move |action| (person, action)))
}

/// The second at which an action looks most like itself, and what the picture is worth.
fn moment(action: &Action) -> Option<(f32, u8)> {
    let (start, end) = action.time();
    match action {
        // Both hands are on it, the blow lands, or the thing has just become different.
        Action::Give { .. } | Action::Strike { .. } => Some((start, 4)),
        Action::Change { .. } | Action::Open { .. } => Some((end, 4)),
        Action::Say { .. } => Some(((end - start).mul_add(SPOKEN, start), 2)),
        Action::Act { .. } | Action::Reach { .. } => Some((start.midpoint(end), 1)),
        Action::Pose { .. } => Some((start + 0.5, 1)),
        Action::Walk { .. } | Action::Look { .. } | Action::Turn { .. } | Action::Hold { .. } => None,
    }
}

fn opening(told: &[Deed], time: f32) -> String {
    let now = |deed: &&Deed| deed.start <= time && deed.end.is_none_or(|end| end > time);
    let words: Vec<String> = told.iter().filter(now).map(|deed| format!("{} {}", deed.who, deed.does)).collect();
    if words.is_empty() { "The shot opens".to_owned() } else { format!("The shot opens: {}", words.join(". ")) }
}

/// The best few, no two of them near each other, in the order of the film.
fn chosen(mut all: Vec<Chance>) -> Vec<Chance> {
    all.sort_by(|a, b| b.worth.cmp(&a.worth).then(a.time.total_cmp(&b.time)));
    let mut kept: Vec<Chance> = Vec::new();
    for chance in all {
        if kept.len() < MOST && kept.iter().all(|one| (one.time - chance.time).abs() >= APART) {
            kept.push(chance);
        }
    }
    kept.sort_by(|a, b| a.time.total_cmp(&b.time));
    kept
}

#[cfg(test)]
mod tests {
    use underpaint_motion::Stage;
    use underpaint_schema::from_json;

    use super::{APART, MOST, keys};

    #[test]
    fn a_storyboard_shows_the_gift_the_blow_and_how_every_shot_starts() {
        let scene = from_json(&std::fs::read("../../examples/letter.scene.json").unwrap()).unwrap();
        let keys = keys(&Stage::new(&scene));
        for shot in &scene.shots {
            let of: Vec<_> = keys.iter().filter(|key| key.shot == shot.id).collect();
            assert!((1..=MOST).contains(&of.len()), "{}: {of:?}", shot.id);
            assert!(of[0].scene < shot.from + 0.02 * shot.seconds + APART, "{of:?}");
            assert!(of.windows(2).all(|two| two[1].scene - two[0].scene >= APART), "{of:?}");
        }
        assert!(keys.iter().any(|key| key.why.contains("hands the letter to Osric")), "{keys:?}");
        assert!(keys.iter().any(|key| key.shot == "blow" && key.people.len() == 2), "{keys:?}");
        assert!(keys.windows(2).all(|two| two[0].film < two[1].film));
    }
}
