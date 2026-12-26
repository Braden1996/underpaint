//! What happens in a shot besides the acts of its people: a blast, a wall that breaks, a door into another place, a
//! wolf that comes in. The scene says it in its sounds, its events and its blurs, or the camera sees it.

use block_in_draw::usual;
use block_in_facts::{Seen, behind, seen_of};
use block_in_schema::{Action, Blur, Colour, Level, Material, Prop, Scene, Sound};
use glam::Vec3;
use rayon::prelude::*;
use underpaint_pack::named;

use crate::chance::{Chance, Look, Moment};
use crate::keys::Kind;
use crate::turning::turnings;

/// Seconds between two looks at the picture.
const STEP: f32 = 0.25;
/// Looks until something counts as seen before: one second.
const BEFORE: usize = 4;
/// The share of the picture that has to be new in another place.
const ELSEWHERE: f32 = 0.4;
/// Seconds after a cut in which everything is new.
const OPENS: f32 = 1.5;
/// The share of the picture from which on one look is all there is to see.
const FILLS: f32 = 0.85;
/// How near two colours are that a viewer takes for one.
const SAME: f32 = 0.25;
/// What a sound counts that is not the loudest of its scene, and a fall of things with nobody among them.
const ORDINARY: f32 = 0.8;
/// The share of the picture's height from which on a newcomer is noticed.
const NOTICED: f32 = 0.12;

/// Every chance that no act of a person gives.
pub(crate) fn happenings(look: &Look<'_>) -> Vec<Chance> {
    let mut all = heard(look);
    all.extend(events(look));
    all.extend(softened(look));
    all.extend(places(look));
    all.extend(entries(look));
    all.extend(turnings(look));
    all
}

/// The times of a shot at which its picture is looked at.
fn looks(look: &Look<'_>) -> Vec<f32> {
    let (from, last) = (look.inside(look.shot.from), look.inside(look.shot.from + look.shot.seconds));
    std::iter::successors(Some(from), |time| Some(time + STEP)).take_while(|time| *time <= last).collect()
}

fn during(look: &Look<'_>, time: f32) -> bool {
    (look.shot.from..look.shot.from + look.shot.seconds).contains(&time)
}

/// A sound that has a caption is something that happens, and often nobody in the cast does it: ice that breaks, a needle
/// that turns. The scene ties it to the second at which it is seen.
fn heard(look: &Look<'_>) -> Vec<Chance> {
    let scene = look.stage.scene();
    let sounds = scene.sounds.iter().filter(|sound| sound.level != Level::Bed);
    let told = sounds.filter_map(|sound| Some((sound, sound.caption.as_deref()?)));
    told.filter_map(|(sound, caption)| {
        let (time, room) = sounds_at(sound);
        during(look, time).then(|| {
            let moment = Moment {
                time,
                kind: Kind::Event,
                about: sound.of.as_deref().into_iter().collect(),
                fixes: "What is seen where this is heard".to_owned(),
                room,
            };
            let weight = if sound.level == Level::Peak { 1.0 } else { ORDINARY };
            Chance { weight, ..look.best(moment, capital(caption)) }
        })
    })
    .collect()
}

/// When a sound shows best, and the seconds round it that show the same.
fn sounds_at(sound: &Sound) -> (f32, [f32; 2]) {
    let runs = sound.like.iter().any(|noise| noise.goes_on());
    match sound.end {
        Some(end) => (sound.start.midpoint(end), [0.3, 0.3]),
        None if runs => (sound.start + 0.5, [0.1, 0.5]),
        // A hit is seen as it is heard, and just after.
        None => (sound.start, [0.0, 0.2]),
    }
}

fn events(look: &Look<'_>) -> Vec<Chance> {
    let all = look.shot.events.iter().filter(|event| during(look, event.time));
    all.map(|event| {
        let moment = Moment {
            time: event.time,
            kind: Kind::Event,
            about: Vec::new(),
            fixes: "What happens, which the guide shows only as solids".to_owned(),
            room: [0.0, 0.3],
        };
        look.best(moment, capital(event.what.trim_end_matches('.')))
    })
    .collect()
}

/// Where the guide goes soft it says least, so a picture says most. Blurs that overlap are layers of one moment: two people,
/// the things that fall round them, and a little of everything.
fn softened(look: &Look<'_>) -> Vec<Chance> {
    let mut blurs: Vec<&Blur> = look
        .stage
        .scene()
        .blurs
        .iter()
        .filter(|blur| during(look, blur.start) && !blur.does.trim().is_empty() && blur.amount > 0.0)
        .collect();
    blurs.sort_by(|a, b| a.start.total_cmp(&b.start));
    let mut layers: Vec<(f32, Vec<&Blur>)> = Vec::new();
    for blur in blurs {
        match layers.last_mut().filter(|(end, _)| blur.start < *end) {
            Some((end, layer)) => {
                *end = end.max(blur.end);
                layer.push(blur);
            }
            None => layers.push((blur.end, vec![blur])),
        }
    }
    layers.into_iter().filter_map(|(end, layer)| soft(look, &layer, end)).collect()
}

fn soft(look: &Look<'_>, layer: &[&Blur], end: f32) -> Option<Chance> {
    let scene = look.stage.scene();
    let person = |id: &String| scene.cast.iter().any(|person| person.id == *id);
    let people = |blur: &Blur| blur.of.iter().any(person);
    // The layer with people in it says what the moment is, and then the softest one.
    let main = layer.iter().max_by(|a, b| people(a).cmp(&people(b)).then(a.amount.total_cmp(&b.amount)))?;
    let mut about: Vec<&str> = main.of.iter().filter(|id| person(id)).map(String::as_str).collect();
    let weight = main.amount.clamp(0.0, 1.0) * if about.is_empty() { ORDINARY } else { 1.0 };
    if about.is_empty() {
        // The wolf, and not the splinters of the door that it comes through.
        let big = |prop: &&Prop| prop.size.iter().product::<f32>();
        let told = scene.props.iter().filter(|prop| prop.look.is_some() && main.of.contains(&prop.id));
        about.extend(told.max_by(|a, b| big(a).total_cmp(&big(b))).map(|prop| prop.id.as_str()));
    }
    let half = (end - layer.first()?.start) / 2.0;
    let moment = Moment {
        time: end - half,
        kind: Kind::Event,
        about,
        fixes: "What really happens where the guide goes soft".to_owned(),
        room: [half, half],
    };
    Some(Chance { weight, ..look.best(moment, capital(&main.does)) })
}

/// One look of a surface, and the share of the picture that it fills.
#[derive(Clone, Copy)]
struct Filled {
    colour: Vec3,
    /// Nothing for the open sky and the ground.
    material: Option<Material>,
    share: f32,
}

impl Filled {
    /// How much of a picture has this look: the same stuff in nearly the same colour, so that light and dark planks of one
    /// floor are one.
    fn within(&self, ground: &[Self]) -> f32 {
        let like = |one: &&Self| one.material == self.material && one.colour.distance(self.colour) < SAME;
        ground.iter().filter(like).map(|one| one.share).sum()
    }
}

/// Where one shot comes out of a corridor into a hall. The guide has no light and no colours to show it.
///
/// A place is new while much of the picture is filled with what did not fill it a second before, or earlier. To go back is
/// not new, and nor is one more wall of the same corridor.
fn places(look: &Look<'_>) -> Vec<Chance> {
    let times = looks(look);
    let props = &look.stage.scene().props;
    let grounds: Vec<Vec<Filled>> = times.par_iter().map(|time| background(look, props, *time)).collect();
    let fresh: Vec<(f32, f32)> = times.iter().enumerate().map(|(index, time)| (*time, news(&grounds, index))).collect();
    let mut found = Vec::new();
    for stretch in fresh.split(|(_, new)| *new < ELSEWHERE) {
        let Some((time, top)) = stretch.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1)) else { continue };
        // A shot that opens on a buckle and falls back from it shows the place of its opening.
        if stretch[0].0 - look.shot.from < OPENS || flat(&background(look, props, time)) {
            continue;
        }
        // Between these two the new place fills nearly as much as it ever does.
        let full = || stretch.iter().filter(|(_, new)| *new >= top * 0.8).map(|(at, _)| *at);
        let (first, last) = (full().fold(time, f32::min), full().fold(time, f32::max));
        let people: Vec<String> =
            seen_of(look.stage, look.shot, time, |_| false).into_iter().map(|one| one.name).collect();
        let moment = Moment {
            time,
            kind: Kind::Place,
            about: people.iter().map(String::as_str).collect(),
            fixes: "The new place, its light, and what everybody wears there".to_owned(),
            room: [time - first, last - time],
        };
        found.push(look.best(moment, "The camera comes into another place".to_owned()));
    }
    found
}

/// Whether one thing fills the lens: a robe, a wall of ice, the dark at the end. That is a wipe and no place.
fn flat(ground: &[Filled]) -> bool {
    ground.iter().any(|one| one.material.is_some() && one.within(ground) > FILLS)
}

/// Whether there is nothing to see at one second but a flash or a wipe.
pub(crate) fn blank(look: &Look<'_>, time: f32) -> bool {
    flat(&background(look, &look.stage.scene().props, time))
}

fn background(look: &Look<'_>, props: &[Prop], time: f32) -> Vec<Filled> {
    let surfaces = behind(look.stage, look.shot, time).surfaces;
    let open = (1.0 - surfaces.iter().map(|one| one.1).sum::<f32>()).max(0.0);
    let filled = surfaces.into_iter().filter_map(|(name, share)| {
        let prop = props.iter().find(|prop| prop.id == name)?;
        let Colour(parts) = prop.colour.unwrap_or_else(|| usual(prop.material));
        let colour = Vec3::from(parts.map(|part| f32::from(part) / 255.0));
        Some(Filled { colour, material: Some(prop.material), share })
    });
    filled.chain([Filled { colour: Vec3::ZERO, material: None, share: open }]).collect()
}

/// The share of a picture that is filled with what never filled so much of it until a second before.
fn news(grounds: &[Vec<Filled>], index: usize) -> f32 {
    let past = &grounds[..index.saturating_sub(BEFORE).max(1).min(grounds.len())];
    let each = grounds[index].iter().map(|one| {
        let most = past.iter().map(|ground| one.within(ground)).fold(0.0, f32::max);
        one.share * (1.0 - most / one.within(&grounds[index]).max(1e-6)).max(0.0)
    });
    each.sum()
}

/// Somebody, or a thing that moves by itself, that was not there when the shot began.
fn entries(look: &Look<'_>) -> Vec<Chance> {
    let scene = look.stage.scene();
    let props = &scene.props;
    let moves = |id: &str| props.iter().any(|prop| prop.id == id && prop.look.is_some() && !prop.moves.is_empty());
    let mut known: Vec<String> = Vec::new();
    let mut found = Vec::new();
    let all: Vec<(f32, Vec<Seen>)> =
        looks(look).into_par_iter().map(|time| (time, seen_of(look.stage, look.shot, time, moves))).collect();
    for (time, seen) in all {
        let there = |one: &Seen| one.tall > NOTICED && one.shown > 0.3;
        for one in seen.into_iter().filter(there) {
            if known.contains(&one.name) {
                continue;
            }
            if time - look.shot.from >= OPENS && matters(scene, &one.name) {
                let moment = Moment {
                    time: time + 0.3,
                    kind: Kind::Entry,
                    about: vec![&one.name],
                    fixes: "How they look, which no picture before has shown".to_owned(),
                    room: [0.3, 0.5],
                };
                found.push(look.best(moment, format!("{} comes into the picture", named(&one.name))));
            }
            known.push(one.name);
        }
    }
    found
}

/// Whether the scene itself points at somebody or something: a shot is about it, it is heard, it goes soft, or it acts. The
/// ninth soldier of a column is none of these.
fn matters(scene: &Scene, id: &str) -> bool {
    let acts = |action: &Action| matches!(action, Action::Say { .. } | Action::Act { .. } | Action::Strike { .. });
    scene.shots.iter().any(|shot| shot.of == id)
        || scene.sounds.iter().any(|sound| sound.of.as_deref() == Some(id))
        || scene.blurs.iter().any(|blur| blur.of.iter().any(|of| of == id))
        || scene.cast.iter().any(|person| person.id == id && person.actions.iter().any(acts))
}

fn capital(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::from_json;

    use crate::keys::{Key, Kind, keys};

    /// The keys of one shot of eight seconds: Red runs from a metal corridor into one of stone, and the camera leads.
    fn run(actions: &str, more: &str) -> Vec<Key> {
        let walls = |id: &str, material: &str, north: f32| {
            [-2.0_f32, 2.0].map(|east| {
                format!(
                    r#"{{ "id": "{id}{east}", "at": [{east}, {north}], "size": [0.1, 16, 3], "material": "{material}" }}"#
                )
            })
        };
        let props = [walls("station", "metal", 0.0), walls("crypt", "stone", 16.0)].concat().join(",");
        let text = format!(
            r#"{{ "version": 1, "id": "run", "fps": 24, "props": [ {props} ], "cast": [ {{ "id": "red", "height": 1.7,
            "at": [0, 0], "facing": 0, "actions": [ {actions} ] }} ], "shots": [ {{ "id": "runs", "from": 0, "seconds": 8,
            "of": "red", "size": "full", "lens": 24, "path": [ {{ "time": 0, "eye": [0, -6, 1.5], "at": [0, 0, 1.2] }},
            {{ "time": 8, "eye": [0, 14, 1.5], "at": [0, 20, 1.2] }} ] }} ]{more} }}"#
        );
        keys(&Stage::new(&from_json(text.as_bytes()).unwrap()))
    }

    const RUNS: &str = r#"{ "kind": "walk", "to": [0, 10], "pace": "run", "start": 0, "end": 4 },
        { "kind": "walk", "to": [0, 20], "pace": "run", "start": 4, "end": 8 }"#;

    #[test]
    fn another_place_in_one_shot_is_a_key() {
        let keys = run(RUNS, "");
        let places: Vec<_> = keys.iter().filter(|key| key.kind == Kind::Place).collect();
        assert!(matches!(places.as_slice(), [place] if place.paint && place.film > 2.0), "{keys:?}");
    }

    #[test]
    fn nobody_arrives_in_the_middle_of_a_run() {
        assert!(run(RUNS, "").iter().all(|key| key.why != "Red runs" || key.film > 7.0));
    }

    #[test]
    fn what_is_heard_is_seen() {
        let sound = |level: &str| {
            let sounds = format!(
                r#", "sounds": [ {{ "caption": "the wall splits", "start": 1.6, "level": "{level}", "like": ["crack"] }} ]"#
            );
            run(RUNS, &sounds)
        };
        let split =
            |keys: &[Key]| keys.iter().any(|key| key.why == "The wall splits" && (1.6..=1.8).contains(&key.film));
        assert!(split(&sound("peak")), "{:?}", sound("peak"));
        assert!(!split(&sound("bed")));
    }

    #[test]
    fn layers_of_one_blur_are_one_moment() {
        let blurs = r#", "blurs": [ { "start": 1.4, "end": 2.6, "does": "all shakes", "amount": 0.9 },
            { "of": ["red"], "start": 1.6, "end": 2.4, "does": "she is thrown off her feet", "amount": 0.6 } ]"#;
        let keys = run(RUNS, blurs);
        let soft: Vec<_> = keys.iter().filter(|key| key.film > 1.3 && key.film < 2.7).collect();
        assert!(matches!(soft.as_slice(), [key] if key.why == "She is thrown off her feet"), "{keys:?}");
    }

    #[test]
    fn a_short_pose_is_painted_while_it_lasts() {
        let duck = r#"{ "kind": "pose", "pose": "crouch", "start": 1.5, "end": 1.8 }"#;
        let keys = run(duck, "");
        let found = keys.iter().find(|key| key.kind == Kind::Act).unwrap();
        assert!((1.6..=1.8).contains(&found.film), "{keys:?}");
    }
}
