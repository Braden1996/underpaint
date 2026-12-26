//! Which key frames can be painted at once, and which have to wait for another one.
//!
//! An image model that gets no picture of a place or of a costume makes one up. Two frames that both make it up show two places.
//! So the first frame of each is painted alone, and the others get it as a picture. What has an approved picture lets nobody wait.
//! All of it is read from the scene: where the camera is, who is seen, and what they wear.

use std::collections::BTreeMap;

use block_in_facts::seen_of;
use block_in_motion::Stage;
use block_in_schema::{Scene, Shot};

use crate::turning::{around, first, short, worn};
use crate::words::{list, named};

/// Another frame of the film that a picture has to look like.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Like {
    /// "the place, a hotel", "the clothes that Red wears there".
    pub things: Vec<String>,
    pub file: String,
}

impl Like {
    pub(crate) fn told(&self, number: usize) -> String {
        format!(
            "Image {number} is another finished frame of this film. Take from it {}, with the same light, the same materials and \
             every thing that belongs there. Its camera, and what people do in it, are not for this picture.",
            list(&self.things)
        )
    }
}

/// A frame that has to be there first, and what it is needed for.
#[derive(Debug, Clone, PartialEq)]
pub struct After {
    pub second: f32,
    pub things: Vec<String>,
}

/// One frame, and the frames that it waits for.
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    pub second: f32,
    pub after: Vec<After>,
}

/// Something that looks the same in every frame it is in, and has no picture yet.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Bare {
    /// The place of the whole scene.
    Place,
    Scenery(usize),
    /// Somebody in the clothes of this number.
    Outfit(String, usize),
}

impl Bare {
    /// In words that keep two places or two costumes apart, because the middle of a change needs both.
    fn told(&self, scene: &Scene) -> String {
        match self {
            Self::Place => "the place".to_owned(),
            Self::Scenery(index) => scene.scenery[*index]
                .look
                .as_deref()
                .map_or_else(|| "the place".to_owned(), |look| format!("the place, {}", first(&short(look)))),
            Self::Outfit(id, _) => format!("the clothes that {} wears there", named(id)),
        }
    }
}

/// The order for the frames at these seconds of the film. Nobody waits for more than what they share with another frame.
pub fn order(scene: &Scene, seconds: &[f32]) -> Vec<Turn> {
    let stage = Stage::new(scene);
    // What each frame shows, and whether it shows it whole or in the middle of a change.
    let shows: Vec<BTreeMap<Bare, bool>> = seconds.iter().map(|second| bare(&stage, *second)).collect();
    let count = |thing: &Bare| shows.iter().filter(|one| one.contains_key(thing)).count();
    let mut open: Vec<Bare> = shows.iter().flat_map(BTreeMap::keys).filter(|thing| count(thing) > 1).cloned().collect();
    open.sort();
    open.dedup();
    let mut settled_by: BTreeMap<Bare, usize> = BTreeMap::new();
    let mut after: BTreeMap<usize, Vec<After>> = BTreeMap::new();
    // The frame that shows most of what is still open goes first, and of two that show as much the earlier one.
    while let Some(best) = (0..seconds.len()).rev().max_by_key(|index| {
        let (whole, all) = shown(&shows[*index], &open);
        (whole, all)
    }) {
        let (whole, all) = shown(&shows[best], &open);
        if all == 0 {
            break;
        }
        after.entry(best).or_insert_with(|| waits(scene, &shows[best], &settled_by, best, seconds));
        let settled = |thing: &Bare| shows[best].get(thing).is_some_and(|clear| *clear || whole == 0);
        for thing in open.iter().filter(|thing| settled(thing)) {
            settled_by.insert(thing.clone(), best);
        }
        open.retain(|thing| !settled(thing));
    }
    let turns = seconds.iter().enumerate().map(|(index, second)| Turn {
        second: *second,
        after: after.remove(&index).unwrap_or_else(|| waits(scene, &shows[index], &settled_by, index, seconds)),
    });
    turns.collect()
}

/// How many open things a frame shows whole, and how many at all.
fn shown(shows: &BTreeMap<Bare, bool>, open: &[Bare]) -> (usize, usize) {
    let there = || open.iter().filter_map(|thing| shows.get(thing));
    (there().filter(|whole| **whole).count(), there().count())
}

/// The frames that show first what this one shows too.
fn waits(
    scene: &Scene,
    shows: &BTreeMap<Bare, bool>,
    settled: &BTreeMap<Bare, usize>,
    own: usize,
    seconds: &[f32],
) -> Vec<After> {
    let mut all: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for thing in shows.keys() {
        if let Some(index) = settled.get(thing).filter(|index| **index != own) {
            all.entry(*index).or_default().push(thing.told(scene));
        }
    }
    all.into_iter()
        .map(|(index, mut things)| {
            things.dedup();
            After { second: seconds[index], things }
        })
        .collect()
}

/// Everything in a frame that no approved picture shows.
fn bare(stage: &Stage<'_>, second: f32) -> BTreeMap<Bare, bool> {
    let scene = stage.scene();
    let Some((shot, time)) = filmed(scene, second) else { return BTreeMap::new() };
    let mut all = BTreeMap::new();
    if shot.image.is_none() {
        let places = around(scene, time);
        let whole = places.len() < 2;
        let places = places.into_iter().filter(|index| scene.scenery[*index].image.is_none());
        all.extend(places.map(|index| (Bare::Scenery(index), whole)));
        if scene.scenery.is_empty() && scene.image.is_none() {
            all.insert(Bare::Place, true);
        }
    }
    for one in seen_of(stage, shot, time, |_| false).into_iter().filter(|one| one.person && one.shown > 0.05) {
        let Some(person) = scene.cast.iter().find(|person| person.id == one.name) else { continue };
        let numbers = worn(scene, &person.id, time);
        let whole = numbers.len() < 2;
        for outfit in person.worn().filter(|worn| numbers.contains(&worn.number) && worn.image.is_none()) {
            all.insert(Bare::Outfit(person.id.clone(), outfit.number), whole);
        }
    }
    all
}

/// The shot at a second of the film, and the second of the scene.
fn filmed(scene: &Scene, second: f32) -> Option<(&Shot, f32)> {
    let mut start = 0.0;
    for shot in &scene.shots {
        if second < start + shot.seconds {
            return Some((shot, shot.from + second - start));
        }
        start += shot.seconds;
    }
    None
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Scene, from_json};

    use super::order;

    /// Red runs from a station into a hotel, and her suit becomes a gown on the way.
    fn run() -> Scene {
        from_json(
            br#"{ "version": 1, "id": "run", "fps": 24,
              "scenery": [{ "look": "a station", "start": 0, "end": 0 }, { "look": "a hotel", "start": 4, "end": 5 }],
              "cast": [{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "look": "a suit",
                "outfits": [{ "look": "a gown", "start": 4.2, "end": 5 }] }],
              "shots": [{ "id": "runs", "from": 0, "seconds": 10, "of": "red", "size": "full", "lens": 24 }] }"#,
        )
        .unwrap()
    }

    /// The seconds that each frame waits for.
    fn waits(scene: &Scene, seconds: &[f32]) -> Vec<Vec<f32>> {
        order(scene, seconds).iter().map(|turn| turn.after.iter().map(|one| one.second).collect()).collect()
    }

    #[test]
    fn the_first_frame_of_each_place_goes_ahead_and_the_middle_of_a_change_waits_for_both() {
        let turns = order(&run(), &[1.0, 3.0, 4.6, 6.0, 8.0]);
        let seconds = |index: usize| turns[index].after.iter().map(|one| one.second).collect::<Vec<_>>();
        assert!(turns[0].after.is_empty() && turns[3].after.is_empty(), "{turns:?}");
        assert_eq!((seconds(1), seconds(2), seconds(4)), (vec![1.0], vec![1.0, 6.0], vec![6.0]));
        assert_eq!(turns[4].after[0].things, ["the place, a hotel", "the clothes that Red wears there"]);
    }

    #[test]
    fn what_has_a_picture_lets_nobody_wait() {
        let mut scene = run();
        for one in &mut scene.scenery {
            one.image = Some("place.png".to_owned());
        }
        (scene.cast[0].image, scene.cast[0].outfits[0].image) = (Some("suit.png".into()), Some("gown.png".into()));
        assert_eq!(waits(&scene, &[1.0, 3.0, 4.6, 6.0, 8.0]), vec![Vec::<f32>::new(); 5]);
        // Only the gown is missing now, and two frames show nothing of it.
        scene.cast[0].outfits[0].image = None;
        assert_eq!(waits(&scene, &[1.0, 3.0, 4.6, 6.0, 8.0]), [vec![], vec![], vec![6.0], vec![], vec![6.0]]);
    }

    #[test]
    fn what_one_frame_alone_shows_waits_for_nobody() {
        assert_eq!(waits(&run(), &[1.0, 6.0]), vec![Vec::<f32>::new(); 2]);
        assert_eq!(order(&run(), &[]), []);
    }
}
