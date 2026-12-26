//! Clothes and places that become others while the camera runs, in words: what it was, what it becomes, when, and that both
//! are there halfway. A model that hears only of the two ends leaps from one to the other.

use block_in_schema::{Scene, Scenery, Shot};

use crate::Of;
use crate::deed::{Craft, Deed, MINE};
use crate::setting::article;
use crate::words::{clock, named, sentence};

/// How a change goes when the scene does not say.
const SLOWLY: &str = "it creeps over from one end to the other, a little more in every frame, and never all at once";

/// "a white suit", for the middle of a sentence.
pub(crate) fn short(look: &str) -> String {
    article(look.trim().trim_end_matches('.'))
}

/// The second of the finished film at which the scene's clock says this. Nothing when no shot films it.
fn filmed(scene: &Scene, time: f32) -> Option<f32> {
    let mut start = 0.0;
    for shot in &scene.shots {
        if (shot.from..=shot.from + shot.seconds).contains(&time) {
            return Some(start + time - shot.from);
        }
        start += shot.seconds;
    }
    None
}

/// "From 5.5 seconds on", or nothing when it is so from the first frame.
fn from(scene: &Scene, time: f32) -> String {
    filmed(scene, time)
        .filter(|film| *film > 0.05)
        .map_or_else(String::new, |film| format!("From {} seconds on, ", clock(film)))
}

/// Everybody's later clothes, for the list of the cast.
pub(crate) fn later(scene: &Scene, id: &str, picture: &impl Fn(Of<'_>) -> Option<usize>) -> String {
    let Some(person) = scene.cast.iter().find(|person| person.id == id) else { return String::new() };
    let all = person.outfits.iter().zip(person.worn().skip(1)).filter_map(|(outfit, worn)| {
        let image = picture(Of::Outfit(id, worn.number)).map(|number| format!("as in image {number}"));
        let look = worn.look.map(short);
        let told: Vec<String> = [image, look].into_iter().flatten().collect();
        (!told.is_empty()).then(|| {
            format!(" {}", sentence(&format!("{}{}: {}", from(scene, outfit.end), named(id), told.join(", "))))
        })
    });
    all.collect()
}

/// The places in order, for what is said of the whole film.
pub(crate) fn places(scene: &Scene, picture: &impl Fn(Of<'_>) -> Option<usize>) -> Vec<String> {
    let all = scene.scenery.iter().enumerate().filter_map(|(index, one)| {
        let look = one.look.as_deref().map(short);
        let image = picture(Of::Scenery(index)).map(|number| format!("as in image {number}"));
        let sky = picture(Of::Above(index)).map(|number| format!("under the sky of image {number}"));
        let told: Vec<String> = [look, image, sky].into_iter().flatten().collect();
        let start = from(scene, one.end);
        let start = match start.is_empty() {
            true if scene.scenery.len() == 1 => "The place: ".to_owned(),
            true => "The place at first: ".to_owned(),
            false => format!("{start}the place is "),
        };
        (!told.is_empty()).then(|| sentence(&(start + &told.join(", "))))
    });
    all.collect()
}

/// Every change of clothes in a shot, as something that the person does.
pub(crate) fn dressing(scene: &Scene, shot: &Shot, shown: impl Fn(&str) -> bool) -> Vec<Deed> {
    let last = shot.from + shot.seconds;
    let people = scene.cast.iter().filter(|person| shown(&person.id));
    let all = people.flat_map(|person| {
        let inside = person.outfits.iter().enumerate().filter(|(_, one)| one.start < last && one.end > shot.from);
        inside.map(|(index, one)| {
            let look = |number: usize| person.worn().nth(number).and_then(|worn| worn.look).map(short);
            // The list of the cast has both in full.
            let after = look(index + 1).map_or_else(String::new, |after| format!(" into {}", first(&after)));
            let how = one.how.as_deref().map_or(SLOWLY, |how| how.trim().trim_end_matches('.'));
            Deed {
                who: named(&person.id),
                does: format!("changes{after} without stopping: {how}"),
                craft: Craft::Performance,
                line: None,
                start: one.start,
                end: Some(one.end),
                weight: MINE + 2,
                pace: None,
            }
        })
    });
    all.collect()
}

/// Every change of place in a shot. `start` is its first second in the film.
pub(crate) fn passing(scene: &Scene, shot: &Shot, start: f32) -> Vec<String> {
    let last = shot.from + shot.seconds;
    let inside = scene.scenery.iter().enumerate().filter(|(_, one)| one.start < last && one.end > shot.from.max(0.01));
    let all = inside.map(|(index, one)| {
        let at = |time: f32| clock(time.clamp(shot.from, last) - shot.from + start);
        let name = |one: &Scenery| one.look.as_deref().map(|look| first(&short(look)));
        let before = index.checked_sub(1).and_then(|index| name(&scene.scenery[index]));
        let before = before.unwrap_or_else(|| "the place".to_owned());
        let after = name(one).unwrap_or_else(|| "the next place".to_owned());
        let how = one.how.as_deref().map_or(SLOWLY, |how| how.trim().trim_end_matches('.'));
        sentence(&format!("From {} to {} seconds {before} gives way to {after}: {how}", at(one.start), at(one.end)))
    });
    all.collect()
}

/// The first part of a description: "a grand hotel" of "a grand hotel, green walls, brass lamps".
pub(crate) fn first(look: &str) -> String {
    look.split([',', ';', '.', ':']).next().unwrap_or(look).trim().to_owned()
}

/// The outfits that a picture of this second has to show, by number.
pub(crate) fn worn(scene: &Scene, id: &str, time: f32) -> Vec<usize> {
    let Some(person) = scene.cast.iter().find(|person| person.id == id) else { return vec![0] };
    person.changing(time).map_or_else(
        || vec![person.worn_at(time).number],
        |change| change.from.iter().chain([&change.to]).map(|one| one.number).collect(),
    )
}

/// The places that it has to show, by number.
pub(crate) fn around(scene: &Scene, time: f32) -> Vec<usize> {
    let number = |one: &Scenery| scene.scenery.iter().position(|other| other == one);
    let change = scene.moving_on(time).map(|change| vec![change.from, Some(change.to)]);
    let all = change.unwrap_or_else(|| vec![scene.scenery_at(time)]);
    all.into_iter().flatten().filter_map(number).collect()
}

/// Something that is two things in this picture. A model that hears only of one paints only that.
pub(crate) fn halfway(what: &str, from: &str, to: &str, share: f32, how: Option<&str>) -> String {
    let done = match share {
        share if share < 0.35 => "The change has just begun",
        share if share > 0.65 => "The change is nearly done",
        _ => "Half of the change is done",
    };
    let how = how.map_or_else(String::new, |how| format!(" ({})", how.trim().trim_end_matches('.')));
    format!("{what}: caught between two, and both are there with a clear border: {from}; and {to}. {done}{how}.")
}

#[cfg(test)]
mod tests {
    use block_in_draw::Guide;
    use block_in_schema::{Outfit, Scene, Scenery, from_json};

    use crate::{NANO_BANANA_3, paint, prompt};

    fn changing() -> Scene {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let shot = scene.shots.iter().find(|shot| shot.id == "enters").unwrap().clone();
        let (start, end) = (shot.from + 0.5, shot.from + 1.5);
        let place = |look: &str, start: f32, end: f32| Scenery {
            is: None,
            look: Some(look.to_owned()),
            image: None,
            sky: None,
            start,
            end,
            how: None,
        };
        scene.scenery = vec![place("A low tavern", 0.0, 0.0), place("A ballroom, gilt and mirrors", start, end)];
        scene.cast[0].image = Some("wren.jpg".to_owned());
        scene.cast[0].outfits = vec![Outfit {
            is: None,
            look: Some("Wren in a ball gown, red silk".to_owned()),
            image: Some("gown.jpg".to_owned()),
            wears: None,
            start,
            end,
            how: Some("from the shoulders down".to_owned()),
        }];
        scene
    }

    #[test]
    fn the_film_is_told_when_clothes_and_places_change() {
        let words = prompt(&changing(), Guide::Plain);
        assert!(
            words.contains("changes into Wren in a ball gown without stopping: from the shoulders down"),
            "{words}"
        );
        assert!(words.contains("a low tavern gives way to a ballroom"), "{words}");
        assert!(!words.contains("same faces and clothes in every shot"), "{words}");
    }

    #[test]
    fn a_picture_halfway_shows_both_and_later_only_the_new() {
        let scene = changing();
        let shot = scene.shots.iter().find(|shot| shot.id == "enters").unwrap();
        let files = |time: f32| {
            let one = paint(&scene, shot, time, &NANO_BANANA_3, false, &[]).unwrap();
            (one.medias.into_iter().skip(1).map(|media| media.file).collect::<Vec<_>>(), one.prompt)
        };
        let (images, words) = files(shot.from + 1.0);
        assert_eq!(images, ["wren.jpg", "gown.jpg"]);
        assert!(words.contains("caught between two") && words.contains("Half of the change is done"), "{words}");
        let (images, words) = files(shot.from + 1.8);
        assert_eq!(images, ["gown.jpg"]);
        assert!(words.contains("ballroom") && !words.contains("tavern, "), "{words}");
    }

    #[test]
    fn a_place_has_a_sky_of_its_own() {
        let mut scene = changing();
        scene.sky = Some("dusk.jpg".to_owned());
        scene.scenery[1].sky = Some("night.jpg".to_owned());
        let words = prompt(&scene, Guide::Plain);
        assert!(words.contains("gilt and mirrors, under the sky of image "), "{words}");
        assert!(words.contains("is the sky where no other is named"), "{words}");
        let shot = scene.shots.iter().find(|shot| shot.id == "enters").unwrap();
        let has = |time: f32, file: &str| {
            let one = paint(&scene, shot, time, &NANO_BANANA_3, false, &[]).unwrap();
            one.medias.iter().any(|media| media.file == file)
        };
        assert!(has(shot.from + 0.1, "dusk.jpg") && !has(shot.from + 0.1, "night.jpg"));
        assert!(has(shot.from + 1.8, "night.jpg") && !has(shot.from + 1.8, "dusk.jpg"));
    }
}
