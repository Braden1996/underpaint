//! What physics decided, in words: the causes, and the heaviest things that come down because of them.
//!
//! The guide shows falling things soft, and only the first blow of each is told. How something turns, bounces and comes
//! apart after it is left to the video model, which would otherwise have to choose between two answers.

use block_in_draw::Guide;
use block_in_facts::camera;
use block_in_motion::{Impact, Kind, Stage};
use block_in_schema::{Expect, Shot};

use crate::words::{capital, plain, sentence};

/// The most falls that one shot tells. A model that reads about ten things films none of them well.
const MOST: usize = 2;
/// Joules from which on a blow is worth a sentence: a chair that falls from a table.
const HEAVY: f32 = 40.0;

/// How to read what falls in the guide.
pub(crate) fn rule(stage: &Stage<'_>, guide: Guide) -> String {
    let scene = stage.scene();
    let inside = |time: f32| scene.shots.iter().any(|shot| (shot.from..shot.from + shot.seconds).contains(&time));
    if guide == Guide::Jointed || !stage.impacts().iter().any(|hit| inside(hit.start)) {
        return String::new();
    }
    " What falls is soft in it: take from it the place, the way and when it lands, once and with its whole weight. Nothing moves before its \
     cause."
        .to_owned()
}

/// The causes of a shot and its heaviest falls, each with the second of the scene.
pub(crate) fn happens(stage: &Stage<'_>, shot: &Shot) -> Vec<(f32, String)> {
    let (first, last) = (shot.from, shot.from + shot.seconds);
    let mut told: Vec<(f32, String)> = Vec::new();
    for cause in stage.scene().causes.iter().filter(|cause| (first..last).contains(&cause.at)) {
        let does = sentence(&capital(cause.does.trim()));
        // Two halves of one door are thrown by one sentence.
        if !told.iter().any(|(at, one)| *one == does && (at - cause.at).abs() < 0.5) {
            told.push((cause.at, does));
        }
    }
    let mut hits: Vec<Impact> = Vec::new();
    let all = stage.impacts();
    let blows =
        all.iter().filter(|hit| matches!(hit.kind, Kind::Hit | Kind::Break) && (first..last).contains(&hit.start));
    for hit in blows.filter(|hit| energy(hit) >= HEAVY) {
        // The heaviest blow of each thing is the one that is seen, and of ten equal things one is enough.
        match hits.iter_mut().find(|one| kin(&one.what) == kin(&hit.what)) {
            Some(one) if (energy(one), seen(stage, shot, one)) < (energy(hit), seen(stage, shot, hit)) => {
                one.clone_from(hit);
            }
            Some(_) => {}
            None => hits.push(hit.clone()),
        }
    }
    hits.retain(|hit| seen(stage, shot, hit));
    // A close call is what the shot is about, however light the thing is.
    let close = |hit: &Impact| !missed(stage, &hit.what).is_empty();
    hits.sort_by(|a, b| close(b).cmp(&close(a)).then(energy(b).total_cmp(&energy(a))));
    hits.truncate(MOST);
    told.extend(hits.iter().map(|hit| (hit.start, landing(stage, hit, &all))));
    told.sort_by(|a, b| a.0.total_cmp(&b.0));
    told
}

/// Whether the blow is in the picture.
fn seen(stage: &Stage<'_>, shot: &Shot, hit: &Impact) -> bool {
    camera(stage, shot, hit.start).is_none_or(|view| {
        let at = view.project(hit.at);
        at.z > 0.3 && at.x.abs() < 1.0 && at.y.abs() < 1.0
    })
}

/// Whom it passes, as the scene expects it to.
fn missed(stage: &Stage<'_>, thing: &str) -> String {
    let who = stage.scene().expect.iter().find_map(|expect| {
        let Expect::Misses { what, who, .. } = expect else { return None };
        (what == thing).then_some(who)
    });
    who.map_or_else(String::new, |who| format!(", and misses {} by a hand", crate::words::named(who)))
}

fn landing(stage: &Stage<'_>, hit: &Impact, all: &[Impact]) -> String {
    let scene = stage.scene();
    let tears = all.iter().any(|one| one.kind == Kind::Tear && one.what == hit.what && one.start <= hit.start);
    let from = if tears { "tears loose and " } else { "" };
    let does = if hit.kind == Kind::Break { "breaks to pieces" } else { "comes down with its whole weight" };
    // On the house itself needs no words. On somebody does.
    let onto = if scene.cast.iter().any(|person| person.id == hit.with) {
        format!(" on {}", crate::words::named(&hit.with))
    } else {
        missed(stage, &hit.what)
    };
    let name = kin(&hit.what);
    let many = scene.props.iter().filter(|prop| prop.body.is_some() && kin(&prop.id) == name).count() > 1;
    let who = if many { format!("One {name}") } else { format!("The {name}") };
    format!("{who} {from}{does}{onto}.")
}

/// What a name says about its thing, without its number and its side: "console 14" and "painting 3 left" are a console and a
/// painting.
fn kin(name: &str) -> String {
    const SIDES: [&str; 10] = ["left", "right", "north", "south", "east", "west", "a", "b", "front", "back"];
    let whole = plain(name);
    let words: Vec<&str> = whole
        .split(' ')
        .filter(|word| !word.chars().all(|sign| sign.is_ascii_digit()) && !SIDES.contains(word))
        .collect();
    if words.is_empty() { whole } else { words.join(" ") }
}

fn energy(hit: &Impact) -> f32 {
    0.5 * hit.mass * hit.speed * hit.speed
}

#[cfg(test)]
mod tests {
    use block_in_draw::Guide;
    use block_in_schema::{Scene, from_json};

    use crate::prompt;

    fn scene(body: &str) -> Scene {
        let text = format!(
            r#"{{ "version": 1, "id": "falls", "fps": 24, "props": [
                {{ "id": "piano", "at": [0, 3], "lift": 5, "size": [1.5, 0.7, 1.2], "material": "wood"{body} }} ],
                "causes": [ {{ "id": "snap", "at": 1, "does": "the rope snaps" }} ],
                "shots": [ {{ "id": "street", "from": 0, "seconds": 4, "of": "piano", "size": "wide", "lens": 28 }} ] }}"#
        );
        from_json(text.as_bytes()).unwrap()
    }

    #[test]
    fn a_fall_is_told_after_its_cause_and_only_once() {
        let words = prompt(&scene(r#", "body": { "until": "snap", "weight": 250 }"#), Guide::Plain);
        let (rope, piano) = (words.find("The rope snaps.").unwrap(), words.find("The piano comes down").unwrap());
        assert!(rope < piano, "{words}");
        assert_eq!(words.matches("The piano comes down").count(), 1, "{words}");
        assert!(words.contains("What falls is soft in it"), "{words}");
    }

    #[test]
    fn a_scene_without_weights_is_told_as_before() {
        let words = prompt(&scene(""), Guide::Plain);
        assert!(!words.contains("What falls") && !words.contains("piano lands"), "{words}");
    }
}
