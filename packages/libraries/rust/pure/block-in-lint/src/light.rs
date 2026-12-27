//! Places of which nobody says where the light comes from. A model then lights each shot anew.

use block_in_schema::{Prop, Scene, Shot};

use crate::{Finding, Rule, Severity};

/// Words for where light comes from.
const SOURCES: [&str; 58] = [
    "sun",
    "sunlight",
    "sunlit",
    "sunshine",
    "sunset",
    "sunrise",
    "daylight",
    "daytime",
    "dawn",
    "dusk",
    "noon",
    "midday",
    "twilight",
    "moon",
    "moonlight",
    "moonlit",
    "starlight",
    "stars",
    "sky",
    "skylight",
    "overcast",
    "window",
    "windows",
    "lamp",
    "lamps",
    "lamplight",
    "lantern",
    "lanterns",
    "candle",
    "candles",
    "candlelight",
    "fire",
    "fires",
    "firelight",
    "hearth",
    "flame",
    "flames",
    "torch",
    "torches",
    "torchlight",
    "neon",
    "bulb",
    "bulbs",
    "tubes",
    "strip",
    "strips",
    "spotlight",
    "spotlights",
    "headlight",
    "headlights",
    "streetlight",
    "streetlights",
    "screens",
    "backlit",
    "backlight",
    "fluorescent",
    "lava",
    "hour",
];
/// Words for its colour, and for how hard it is.
const KINDS: [&str; 25] = [
    "warm", "cold", "cool", "blue", "golden", "gold", "orange", "amber", "red", "green", "white", "pale", "hard",
    "harsh", "soft", "dim", "bright", "dark", "deep", "low", "flat", "diffuse", "contrast", "silver", "grey",
];

/// The words of a text, small.
pub(crate) fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|sign: char| !sign.is_alphabetic()).filter(|word| !word.is_empty()).map(str::to_lowercase)
}

pub(crate) fn has(text: &str, any: &[&str]) -> bool {
    words(text).any(|word| any.contains(&word.as_str()))
}

/// What is known of the light in one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Known {
    pub source: bool,
    pub kind: bool,
}

/// The words about the place that a shot shows at a second: those of all places, and those of this one.
pub(crate) fn told(scene: &Scene, time: f32) -> String {
    let here = scene.scenery_at(time).and_then(|one| one.look.as_deref());
    [scene.look.as_deref(), here].into_iter().flatten().collect::<Vec<_>>().join(". ")
}

/// The finished picture that shows the place and its light at a second of a shot.
pub(crate) fn pictured(scene: &Scene, shot: &Shot, time: f32) -> bool {
    let place = scene.scenery_at(time).map_or(&scene.image, |one| &one.image);
    shot.image.is_some() || place.is_some()
}

/// The shots whose place no picture shows, and for which nobody has said why that is well.
pub fn unpictured(scene: &Scene) -> Vec<String> {
    let allowed = |shot: &&Shot| shot.allow.contains_key(Rule::NoPicture.name());
    let bare =
        scene.shots.iter().filter(|shot| !allowed(shot) && !pictured(scene, shot, shot.from + shot.seconds / 2.0));
    bare.map(|shot| shot.id.clone()).collect()
}

pub(crate) fn known(scene: &Scene, shot: &Shot, time: f32) -> Known {
    if pictured(scene, shot, time) {
        return Known { source: true, kind: true };
    }
    let mut text = told(scene, time);
    let lamps = scene.props.iter().filter(|prop: &&Prop| prop.glow.is_some());
    for look in lamps.filter_map(|prop| prop.look.as_deref()) {
        text.push_str(". ");
        text.push_str(look);
    }
    let lamp = scene.props.iter().any(|prop| prop.glow.is_some() && prop.look.is_some());
    Known { source: lamp || has(&text, &SOURCES), kind: has(&text, &KINDS) }
}

/// The places without a light, once each. A plan needs none to be looked at, so `lint` is quiet about it. A take does.
pub fn unlit(scene: &Scene) -> Vec<Finding> {
    let mut seen: Vec<Option<usize>> = Vec::new();
    let mut found = Vec::new();
    for shot in &scene.shots {
        let time = shot.from + shot.seconds / 2.0;
        let here = scene.scenery_at(time).and_then(|here| scene.scenery.iter().position(|one| one == here));
        if seen.contains(&here) {
            continue;
        }
        if known(scene, shot, time).source || shot.allow.contains_key(Rule::NoLight.name()) {
            continue;
        }
        // Only now: what is true of one shot settles nothing for the others in the same place.
        seen.push(here);
        found.push(Finding {
            rule: Rule::NoLight,
            severity: Severity::Warning,
            who: shot.id.clone(),
            at: shot.from,
            measured: None,
            limit: None,
            message: "nothing says where the light in this place comes from, so the model lights every shot in another way".to_owned(),
            fix: "say in the \"look\" of the place what gives the light, from which side, its colour, and how hard it is: \"low winter sun \
                  through tall windows on the left, cold and hard\". Or give the place an \"image\""
                .to_owned(),
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use block_in_schema::from_json;

    use super::unlit;

    #[test]
    fn a_place_without_a_light_is_found_once() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        assert_eq!(unlit(&scene), []);
        scene.props.iter_mut().for_each(|prop| prop.glow = None);
        scene.look = Some("A tavern with oak tables, clay cups, smoked beams and a stone floor".to_owned());
        let found = unlit(&scene);
        assert_eq!(found.len(), 1, "{found:?}");
        // A reason for the first shot is none for the second.
        scene.shots[0].allow.insert("no-light".to_owned(), "a trial".to_owned());
        assert_eq!(unlit(&scene)[0].who, scene.shots[1].id);
        scene.image = Some("tavern.jpg".to_owned());
        assert_eq!(unlit(&scene), []);
    }
}
