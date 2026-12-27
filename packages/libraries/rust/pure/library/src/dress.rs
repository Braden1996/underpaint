//! Gives a scene what its movie says about it, so that everything after this reads one whole scene.

use block_in_schema::{Entry, Movie, Placed, Reference, Scene, Setting, Shows, Style, Version};

use crate::{find, pictures};

/// The files of the scenes in the order of the movie, or nothing when the movie does not say.
pub fn order(movie: &Movie) -> Option<Vec<String>> {
    if movie.scenes.is_none() && movie.sequences.is_empty() {
        return None;
    }
    let inside = movie.sequences.iter().flat_map(|sequence| &sequence.scenes);
    Some(inside.chain(movie.scenes.iter().flatten()).map(|placed| placed.file().clone()).collect())
}

/// The style of a scene: that of the movie, with what its sequence and then the scene itself say differently.
pub fn style(movie: &Movie, file: &str) -> Style {
    let (sequence, placed) = place(movie, file);
    let all = [movie.style.as_ref(), sequence.and_then(|one| one.style.as_ref()), placed.and_then(Placed::style)];
    all.into_iter().flatten().fold(Style::default(), |under, over| Style {
        medium: over.medium.clone().or(under.medium),
        lens: over.lens.clone().or(under.lens),
        light: over.light.clone().or(under.light),
        colour: over.colour.clone().or(under.colour),
        texture: over.texture.clone().or(under.texture),
        avoid: over.avoid.clone().or(under.avoid),
        pictures: if over.pictures.is_empty() { under.pictures } else { over.pictures.clone() },
    })
}

/// Where and when a scene happens: what its sequence says, with what the scene itself says differently.
pub fn setting(movie: &Movie, file: &str) -> Setting {
    let (sequence, placed) = place(movie, file);
    let all = [sequence.and_then(|one| one.setting.as_ref()), placed.and_then(Placed::setting)];
    all.into_iter().flatten().fold(Setting::default(), |under, over| Setting {
        place: over.place.clone().or(under.place),
        hour: over.hour.clone().or(under.hour),
        weather: over.weather.clone().or(under.weather),
        sky: over.sky.clone().or(under.sky),
        pictures: if over.pictures.is_empty() { under.pictures } else { over.pictures.clone() },
    })
}

fn place<'a>(movie: &'a Movie, file: &str) -> (Option<&'a block_in_schema::Sequence>, Option<&'a Placed>) {
    let here = |placed: &&Placed| placed.file() == file;
    let inside = movie
        .sequences
        .iter()
        .find_map(|one| Some((Some(one), one.scenes.iter().find(here))).filter(|two| two.1.is_some()));
    inside.unwrap_or_else(|| (None, movie.scenes.iter().flatten().find(here)))
}

/// Preferences travel with the staged scene, separately from the words for painting.
fn language(movie: &Movie, file: &str, scene: &mut Scene) {
    let (sequence, placed) = place(movie, file);
    let placement = match placed {
        Some(Placed::Own(own)) => own.film_language.as_ref(),
        _ => None,
    };
    let levels = [
        ("movie", movie.film_language.as_ref()),
        ("sequence", sequence.and_then(|one| one.film_language.as_ref())),
        ("placement", placement),
    ];
    if levels.iter().all(|(_, p)| p.is_none()) && scene.film_language.is_none() {
        return;
    }
    let language = scene.film_language.get_or_insert_default();
    let local = std::mem::take(&mut language.preferences);
    for (source, preferences) in levels.into_iter().chain([("scene", Some(&local))]) {
        if let Some(preferences) = preferences {
            language.preferences.overlay(preferences, source, &mut language.origins);
        }
    }
}

/// Fills in what the scene leaves to its movie. What the scene says itself stays, so a scene without a movie, or a movie
/// without a library, is as it was.
pub fn dress(movie: &Movie, file: &str, scene: &mut Scene) {
    language(movie, file, scene);
    // Of two that are as close the later one counts, and that is the one of the scene.
    let known =
        |name: &String| scene.cast.iter().any(|one| one.id == *name) || scene.props.iter().any(|one| one.id == *name);
    let here = movie.guide.iter().filter(|one| one.of.is_empty() || one.of.iter().any(known));
    let mut guide: Vec<_> = here.cloned().collect();
    for one in &mut guide {
        one.of.retain(known);
    }
    guide.append(&mut scene.guide);
    scene.guide = guide;
    for person in &mut scene.cast {
        let own = person.image.is_some();
        fill(
            movie,
            person.is.as_deref(),
            &[Shows::Whole, Shows::Face, Shows::Frame],
            &mut person.look,
            &mut person.image,
        );
        let entry = person.is.as_deref().and_then(|is| find(movie, is)).filter(|_| person.face.is_none() && !own);
        // The outfit has a picture of its own, and the face goes with every outfit.
        let face = entry.and_then(|(entry, version)| best(pictures(entry, version), &[Shows::Face]));
        person.face = person.face.take().or_else(|| face.filter(|face| person.image.as_ref() != Some(face)));
        for one in &mut person.outfits {
            fill(movie, one.is.as_deref(), &[Shows::Whole, Shows::Frame], &mut one.look, &mut one.image);
        }
    }
    for one in &mut scene.scenery {
        fill(movie, one.is.as_deref(), &[Shows::Place, Shows::Frame], &mut one.look, &mut one.image);
        let set = one.is.as_deref().and_then(|is| find(movie, is)).filter(|_| one.sky.is_none());
        one.sky = one
            .sky
            .take()
            .or_else(|| best(set.into_iter().flat_map(|(set, version)| pictures(set, version)), &[Shows::Sky]));
    }
    for prop in &mut scene.props {
        fill(movie, prop.is.as_deref(), &[Shows::Whole, Shows::Detail, Shows::Frame], &mut prop.look, &mut prop.image);
    }
    let set = scene.place.as_deref().and_then(|is| find(movie, is));
    let (style, setting) = (style(movie, file), setting(movie, file));
    // What must never be seen stays out of it: a video model that reads a word often films it.
    let told = [&style.medium, &style.lens, &style.light, &style.colour, &style.texture];
    let when = [&setting.place, &setting.hour, &setting.weather, &setting.sky];
    let mut parts: Vec<String> = told.into_iter().chain(when).flatten().map(|part| plain(part).to_owned()).collect();
    parts.extend(set.map(|(entry, version)| words(entry, version)));
    parts.extend(scene.look.as_deref().map(|look| plain(look).to_owned()));
    if !parts.is_empty() {
        scene.look = Some(parts.join("; "));
    }
    if scene.image.is_none() {
        let pictured = set.into_iter().flat_map(|(entry, version)| pictures(entry, version)).chain(&setting.pictures);
        scene.image = best(pictured, &[Shows::Place]);
    }
    if scene.sky.is_none() {
        let pictured =
            setting.pictures.iter().chain(set.into_iter().flat_map(|(entry, version)| pictures(entry, version)));
        scene.sky = best(pictured, &[Shows::Sky]);
    }
}

fn fill(movie: &Movie, is: Option<&str>, order: &[Shows], look: &mut Option<String>, image: &mut Option<String>) {
    let Some((entry, version)) = is.and_then(|is| find(movie, is)) else { return };
    if look.is_none() {
        *look = Some(words(entry, version));
    }
    if image.is_none() {
        *image = best(pictures(entry, version), order);
    }
}

/// The chosen picture with the job that comes first in `order`.
fn best<'a>(pictures: impl Iterator<Item = &'a Reference>, order: &[Shows]) -> Option<String> {
    let chosen: Vec<&Reference> = pictures.filter(|picture| picture.chosen).collect();
    let found = order.iter().find_map(|shows| chosen.iter().find(|picture| picture.shows == *shows));
    found.map(|picture| picture.file.clone())
}

/// What is always true, then what this version adds, then what must stay true.
fn words(entry: &Entry, version: Option<&Version>) -> String {
    let all = std::iter::once(entry.look.as_str()).chain(version.map(|version| version.look.as_str()));
    let all = all.chain(entry.keep.iter().map(String::as_str)).map(plain).filter(|part| !part.is_empty());
    all.collect::<Vec<_>>().join("; ")
}

fn plain(words: &str) -> &str {
    words.trim().trim_end_matches('.')
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Movie, Scene, from_json};

    use super::{dress, order, style};

    fn movie() -> Movie {
        serde_json::from_str(
            r#"{
              "style": { "medium": "Live action on 16 mm film.", "light": "windows only", "avoid": "neon" },
              "library": [
                { "id": "wren", "kind": "character", "look": "A courier, cropped red hair", "keep": ["The scar is on her chin"],
                  "pictures": [{ "file": "wren/face.jpg", "shows": "face", "chosen": true }],
                  "versions": { "road": { "look": "a muddy green coat", "pictures": [
                    { "file": "wren/road-try.jpg", "shows": "whole" },
                    { "file": "wren/road.jpg", "shows": "whole", "chosen": true }] }, "bed": { "look": "a nightshirt" } } },
                { "id": "inn", "kind": "set", "look": "A low inn",
                  "pictures": [{ "file": "inn.jpg", "shows": "place", "chosen": true }] }
              ],
              "sequences": [{ "id": "night", "setting": { "hour": "before dawn", "sky": "low cloud" },
                "scenes": ["letter.scene.json", { "file": "dream.ts", "style": { "light": "from nowhere" } }] }]
            }"#,
        )
        .unwrap()
    }

    fn letter() -> Scene {
        from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap()
    }

    #[test]
    fn camera_intent_is_inherited_one_field_at_a_time_and_stays_private() {
        let movie: Movie = serde_json::from_str(
            r#"{
            "filmLanguage":{"genre":"drama","rhythm":"hold","styles":[{"name":"deadpan"}]},
            "sequences":[{"id":"station","filmLanguage":{"rhythm":"settle","motion":"still"},
            "scenes":[{"file":"one","filmLanguage":{"motion":"follow","viewpoint":"single"}}]}]}"#,
        )
        .unwrap();
        let mut scene = from_json(
            br#"{"version":1,"id":"one","fps":24,
            "filmLanguage":{"viewpoint":"shared","styles":[]}}"#,
        )
        .unwrap();
        dress(&movie, "one", &mut scene);
        assert!(scene.look.is_none());
        let language = scene.film_language.unwrap();
        assert_eq!(language.origins["genre"], "movie");
        assert_eq!(language.origins["motion"], "placement");
        assert_eq!(language.origins["rhythm"], "sequence");
        assert_eq!(language.origins["viewpoint"], "scene");
        assert_eq!(language.preferences.styles, Some(Vec::new()));
        assert_eq!(language.preferences.viewpoint, Some(block_in_schema::Viewpoint::Shared));
    }

    #[test]
    fn a_scene_takes_its_words_and_pictures_from_the_movie() {
        let mut scene = letter();
        let wren = scene.cast.iter_mut().find(|person| person.id == "wren").unwrap();
        (wren.is, wren.look, wren.image) = (Some("wren/road".to_owned()), None, None);
        (scene.place, scene.look, scene.image) = (Some("inn".to_owned()), Some("Smoke hangs low.".to_owned()), None);
        dress(&movie(), "letter.scene.json", &mut scene);
        let wren = scene.cast.iter().find(|person| person.id == "wren").unwrap();
        assert_eq!(
            wren.look.as_deref(),
            Some("A courier, cropped red hair; a muddy green coat; The scar is on her chin")
        );
        assert_eq!((wren.image.as_deref(), scene.image.as_deref()), (Some("wren/road.jpg"), Some("inn.jpg")));
        assert_eq!(wren.face.as_deref(), Some("wren/face.jpg"));
        assert_eq!(
            scene.look.as_deref(),
            Some("Live action on 16 mm film; windows only; before dawn; low cloud; A low inn; Smoke hangs low")
        );
    }

    #[test]
    fn a_version_without_a_picture_of_its_own_uses_the_face() {
        let mut scene = letter();
        (scene.cast[0].is, scene.cast[0].image) = (Some("wren/bed".to_owned()), None);
        dress(&movie(), "letter.scene.json", &mut scene);
        assert_eq!(scene.cast[0].image.as_deref(), Some("wren/face.jpg"));
        assert_eq!(scene.cast[0].face, None, "one picture is sent once");
    }

    #[test]
    fn a_scene_changes_one_part_of_the_style_and_keeps_the_rest() {
        let style = style(&movie(), "dream.ts");
        assert_eq!((style.light.as_deref(), style.avoid.as_deref()), (Some("from nowhere"), Some("neon")));
        assert_eq!(order(&movie()).unwrap(), ["letter.scene.json", "dream.ts"]);
    }

    #[test]
    fn a_scene_without_a_movie_is_as_it_was() {
        let mut scene = letter();
        dress(&Movie::default(), "letter.scene.json", &mut scene);
        assert_eq!(scene, letter());
        assert_eq!(order(&Movie::default()), None);
    }
}
