//! Clothes and places that become others while the camera runs, and places about which too little is said.
//!
//! Both were paid for in one film. A gown was there from one frame to the next, because only the words "then a hotel" said
//! that anything changes. And its corridors came out bare, because four words described them.

use std::collections::BTreeSet;

use underpaint_facts::{behind, seen};
use underpaint_motion::Stage;
use underpaint_schema::{Action, Scene, Shot, Size};

use crate::{Finding, Rule, Severity};

/// Seconds that a viewer needs to follow a change. A model needs them to film it.
const FOLLOW: f32 = 0.6;
/// The same for a place, which may come through a door.
const PASS: f32 = 0.3;
/// Seconds between two looks at a place, and the shortest shot that shows one.
const STEP: f32 = 1.5;
/// Words that carry something, and what one described thing in the picture counts beside them.
const WORDS: usize = 24;
const THING: usize = 5;
/// Words with which a description says that it is only true for a while.
const LATER: [&str; 9] = [
    ", then ",
    " and then ",
    " turns into ",
    " turn into ",
    " becomes ",
    " become ",
    " changes into ",
    " morphs into ",
    " transforms ",
];
const CLOTHES: [&str; 12] =
    ["clothes", "suit", "gown", "dress", "coat", "uniform", "jacket", "costume", "outfit", "robe", "cloak", "armour"];

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let mut found = told(stage.scene());
    found.extend(hasty(stage));
    found.extend(thin(stage));
    found
}

fn finding(rule: Rule, (who, at): (&str, f32), message: String, fix: &str) -> Finding {
    let (who, fix) = (who.to_owned(), fix.to_owned());
    Finding { rule, severity: Severity::Warning, who, at, measured: None, limit: None, message, fix }
}

fn later(words: &str) -> Option<&'static str> {
    let words = format!(" {} ", words.to_lowercase());
    LATER.into_iter().find(|word| words.contains(word)).map(|word| word.trim_matches([' ', ',']))
}

/// Changes that stand only in words, where nothing can be asked for by the second.
fn told(scene: &Scene) -> Vec<Finding> {
    let mut found = Vec::new();
    if scene.shots.iter().any(|shot| shot.allow.contains_key(Rule::ChangesInWords.name())) {
        return found;
    }
    if scene.scenery.is_empty()
        && let Some(word) = scene.look.as_deref().and_then(later)
    {
        let message = format!("the look of the place says \"{word}\", and nothing says at which second");
        let fix = "write each place under \"scenery\" with its own look, start and end, and leave in \"look\" what is \
                   true of all of them. Each place then gets its own words and pictures at its own time";
        found.push(finding(Rule::ChangesInWords, (&scene.id, 0.0), message, fix));
    }
    for person in scene.cast.iter().filter(|person| person.outfits.is_empty()) {
        let fix = "write the new clothes under \"outfits\" with a look, a start and an end: `wear` in the script. A \
                   picture can then show it half done, and `review` knows when to look";
        if let Some(word) = person.look.as_deref().and_then(later) {
            let message = format!("the look of {} says \"{word}\", and nothing says at which second", person.id);
            found.push(finding(Rule::ChangesInWords, (&person.id, 0.0), message, fix));
        }
        let acts = person.actions.iter().filter(|action| !matches!(action, Action::Say { .. } | Action::Change { .. }));
        let dressed = acts.filter_map(|action| Some((action.time().0, action.told()?))).find(|(_, words)| {
            let split = words.to_lowercase();
            let split: Vec<&str> = split.split(|sign: char| !sign.is_alphabetic()).collect();
            later(words).is_some_and(|word| word != "then" && word != "and then")
                && CLOTHES.iter().any(|one| split.contains(one))
        });
        if let Some((at, words)) = dressed {
            let message = format!("\"{words}\" changes clothes, and the scene does not know the new ones");
            found.push(finding(Rule::ChangesInWords, (&person.id, at), message, fix));
        }
    }
    found
}

/// Changes that are over before anybody can follow them.
fn hasty(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let inside =
        |start: f32, end: f32| scene.shots.iter().find(|shot| shot.from < start && end < shot.from + shot.seconds);
    let mut found = Vec::new();
    let mut add = |who: &str, what: &str, (start, end): (f32, f32), least: f32| {
        let Some(shot) = inside(start, end).filter(|_| end - start < least) else { return };
        if shot.allow.contains_key(Rule::ChangesAtOnce.name()) {
            return;
        }
        let message = format!("{what} in {:.1} s, before our eyes. A video model films that as a leap", end - start);
        let fix = "give it most of a second, and say with \"how\" where it starts and what moves over what. To hide it, \
                   let something pass before the camera, or cut";
        let mut one = finding(Rule::ChangesAtOnce, (who, start), message, fix);
        (one.measured, one.limit) = (Some(end - start), Some(least));
        found.push(one);
    };
    for person in &scene.cast {
        for one in &person.outfits {
            let seen = || {
                inside(one.start, one.end)
                    .is_some_and(|shot| seen(stage, shot, one.start).iter().any(|seen| seen.name == person.id))
            };
            if seen() {
                add(&person.id, &format!("{} changes clothes", person.id), (one.start, one.end), FOLLOW);
            }
        }
    }
    for one in scene.scenery.iter().filter(|one| one.end > 0.0) {
        add(&scene.id, "the place becomes another one", (one.start, one.end), PASS);
    }
    found
}

/// Places that a shot stays in and that hardly anybody described. A model films a room of four words as an empty one.
fn thin(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    // A scene without any look is a plan of moves. `pack` says what is missing.
    if scene.image.is_some() || scene.look.is_none() && scene.scenery.is_empty() {
        return Vec::new();
    }
    let mut places: Vec<(Option<usize>, &Shot, f32, usize)> = Vec::new();
    for shot in scene.shots.iter().filter(|shot| shot.image.is_none() && shot.seconds >= STEP && shows_place(shot.size))
    {
        let times = std::iter::successors(Some(shot.from + STEP / 2.0), |time| Some(time + STEP));
        for time in times.take_while(|time| *time < shot.from + shot.seconds) {
            let here = scene.scenery_at(time);
            if here.is_some_and(|one| one.image.is_some()) || scene.moving_on(time).is_some() {
                continue;
            }
            let number = here.and_then(|here| scene.scenery.iter().position(|one| one == here));
            let words = here.map_or(scene.look.as_deref(), |one| one.look.as_deref()).map_or(0, weight);
            let count = words + THING * described(stage, shot, time);
            match places.iter_mut().find(|(one, ..)| *one == number) {
                // The fullest view of a place tells how much there is in it.
                Some(place) if place.3 < count => (place.1, place.2, place.3) = (shot, time, count),
                Some(_) => {}
                None => places.push((number, shot, time, count)),
            }
        }
    }
    let thin = places.into_iter().filter(|(.., count)| *count < WORDS);
    thin.filter(|(_, shot, ..)| !shot.allow.contains_key(Rule::ThinPlace.name()))
        .map(|(_, shot, time, count)| {
            let message = "hardly anything says what is in this place, so the model films an empty room".to_owned();
            let fix = "say what a real place like it is full of: what covers the walls, the floor and the ceiling, what \
                       stands and hangs there, what is worn, broken or left behind, and where the light comes from. Give \
                       the things in the picture a \"look\", or the place an \"image\"";
            let mut one = finding(Rule::ThinPlace, (&shot.id, time), message, fix);
            let short = |count: usize| f32::from(u16::try_from(count).unwrap_or(u16::MAX));
            (one.measured, one.limit) = (Some(short(count)), Some(short(WORDS)));
            one
        })
        .collect()
}

const fn shows_place(size: Size) -> bool {
    !matches!(size, Size::Medium | Size::MediumClose | Size::Close | Size::ExtremeClose)
}

/// Words of more than three letters. "In the" describes nothing.
fn weight(look: &str) -> usize {
    look.split(|sign: char| !sign.is_alphabetic()).filter(|word| word.chars().count() > 3).count()
}

/// How many kinds of things with a look are in the picture.
fn described(stage: &Stage<'_>, shot: &Shot, time: f32) -> usize {
    let looks = |id: &str| stage.scene().props.iter().find(|prop| prop.id == id).and_then(|prop| prop.look.as_deref());
    let seen = seen(stage, shot, time);
    let behind = behind(stage, shot, time);
    let all = seen.iter().map(|one| one.name.as_str()).chain(behind.surfaces.iter().map(|one| one.0.as_str()));
    all.filter_map(looks).collect::<BTreeSet<_>>().len()
}

#[cfg(test)]
mod tests {
    use underpaint_motion::Stage;
    use underpaint_schema::{Outfit, Scene, from_json};

    use super::check;
    use crate::Rule;

    fn letter() -> Scene {
        from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap()
    }

    fn rules(scene: &Scene) -> Vec<Rule> {
        check(&Stage::new(scene)).into_iter().map(|one| one.rule).collect()
    }

    #[test]
    fn a_change_that_only_words_know_is_found() {
        let mut scene = letter();
        assert_eq!(rules(&scene), []);
        scene.look = Some(scene.look.unwrap() + ", then a hotel, then a crypt");
        scene.cast[0].look = Some("An engineer in a white suit, which becomes a gown".to_owned());
        assert_eq!(rules(&scene), [Rule::ChangesInWords, Rule::ChangesInWords]);
    }

    #[test]
    fn a_change_that_nobody_can_follow_is_found() {
        let mut scene = letter();
        let shot = scene.shots.iter().find(|shot| shot.id == "enters").unwrap().from;
        let gown = |seconds: f32| Outfit {
            is: None,
            look: Some("A gown".to_owned()),
            image: None,
            wears: None,
            start: shot + 0.5,
            end: shot + 0.5 + seconds,
            how: None,
        };
        scene.cast[0].outfits = vec![gown(0.1)];
        assert_eq!(rules(&scene), [Rule::ChangesAtOnce]);
        scene.cast[0].outfits = vec![gown(0.9)];
        assert_eq!(rules(&scene), []);
    }

    #[test]
    fn a_place_of_four_words_is_found() {
        let mut scene = letter();
        scene.look = Some("A tavern at night".to_owned());
        scene.props.iter_mut().for_each(|prop| prop.look = None);
        assert_eq!(rules(&scene), [Rule::ThinPlace]);
    }
}
