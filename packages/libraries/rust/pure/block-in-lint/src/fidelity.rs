//! How much of each body the guide shows, chosen from the scene alone, so the same scene always gets the same shapes.
//!
//! A video model copies what is sharp. So a body stays a plain solid while it is calm, turns into a soft block of room where
//! more happens than a solid can show, and is soft below the head where a close-up would show the outline of the solid.
//! Whatever the scene says in `blurs` goes first.

use block_in_facts::hides;
use block_in_motion::Stage;
use block_in_schema::{Blur, Scene, Shot};
use glam::Vec3;
use serde::Serialize;

use crate::Rule;
use crate::action::{Look, hard, looks, stretches};

/// A head this tall, as a share of the picture, makes a close-up of somebody.
const CLOSE: f32 = 0.28;
/// How soft a body is there. The head on it stays as a form.
const BUST: f32 = 0.8;
/// How far up the block of a guessed pose reaches, for each metre of the person. Whoever hauls, climbs or crawls is bent, and
/// a block with all their length hides whoever is beside them.
const BENT: f32 = 0.55;
/// Seconds in which a form comes and goes.
const EASE: f32 = 0.35;
/// How far outside the picture shoulders may be and still be half seen.
const ROOM: f32 = 1.1;

/// What the guide shows in place of the plain solid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Form {
    /// A soft block of all the room that a body passes through.
    Block,
    /// The head, and a soft body under it.
    Head,
    /// A thing out of focus.
    Thing,
    /// The whole picture, a little out of focus.
    Picture,
}

/// One choice, with its reason.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Choice {
    pub form: Form,
    pub why: String,
    pub blur: Blur,
}

/// Every place where the guide does not show plain solids, except those that the scene names itself.
pub fn fidelity(scene: &Scene) -> Vec<Choice> {
    let stage = Stage::new(scene);
    scene.shots.iter().flat_map(|shot| shapes(&stage, shot)).collect()
}

/// The scene as the guide films it, with what was chosen among its `blurs`. The words of a choice are empty.
pub fn guided(scene: &Scene) -> Scene {
    let mut scene = scene.clone();
    let chosen = fidelity(&scene);
    scene.blurs.extend(chosen.into_iter().map(|choice| choice.blur));
    scene
}

fn shapes(stage: &Stage<'_>, shot: &Shot) -> Vec<Choice> {
    let soft = |of: Vec<String>, (start, end): (f32, f32), amount: f32, head: bool| Blur {
        of,
        start,
        end,
        ease: EASE,
        amount,
        head,
        tall: None,
        shot: Some(shot.id.clone()),
        does: String::new(),
    };
    let mut found: Vec<Choice> = Vec::new();
    for (name, from, to, share) in heads(stage, shot) {
        found.push(Choice {
            form: Form::Head,
            why: format!(
                "the head is {:.0}% of the picture, so the outline of the solid would be copied",
                share * 100.0
            ),
            blur: soft(vec![name], (from, to), BUST, true),
        });
    }
    if shot.allow.contains_key(Rule::HardMoment.name()) {
        return found;
    }
    for mut moment in hard(stage, shot) {
        let whole = moment.of.is_empty();
        // A close-up needs the head to show where they look.
        moment.of.retain(|name| {
            let near =
                |one: &Choice| one.blur.of.contains(name) && one.blur.start < moment.to && one.blur.end > moment.from;
            !found.iter().any(|one| one.form == Form::Head && near(one))
        });
        if moment.of.is_empty() && !whole {
            continue;
        }
        let form = match (whole, moment.bodies) {
            (true, _) => Form::Picture,
            (false, true) => Form::Block,
            (false, false) => Form::Thing,
        };
        let why = format!("{}, action score {:.2} of 1", moment.why, moment.peak);
        let amount = moment.amount();
        let people = stage.scene().cast.iter().filter(|person| moment.of.contains(&person.id));
        let least = people.map(|person| person.height).reduce(f32::min).filter(|_| moment.guess());
        let tall = least.map(|height| BENT * height);
        let blur = soft(moment.of, (moment.from, moment.to), amount, false);
        found.push(Choice { form, why, blur: Blur { tall, ..blur } });
    }
    found
}

/// Whoever is so close that the shoulders of the solid are seen: from when to when, and how large the head gets.
fn heads(stage: &Stage<'_>, shot: &Shot) -> Vec<(String, f32, f32, f32)> {
    let looks = looks(stage, shot);
    let mut found = Vec::new();
    for (index, person) in stage.scene().cast.iter().enumerate() {
        let sizes: Vec<f32> = looks.iter().map(|look| size(look, index)).collect();
        found.extend(
            stretches(&looks, &sizes, CLOSE).into_iter().map(|(from, to, most)| (person.id.clone(), from, to, most)),
        );
    }
    found
}

/// The height of a head as a share of that of the picture, where the shoulders below it are seen and still sharp.
fn size(look: &Look, index: usize) -> f32 {
    let Some(person) = look.moment.people.get(index) else { return 0.0 };
    let marks = &person.marks;
    let seen = [marks.shoulders, marks.eyes].iter().all(|place| look.shows(*place, ROOM));
    if !seen || look.soft(Some(&person.id)) > 0.0 || look.soft(None) > 0.0 {
        return 0.0;
    }
    if hides(&look.moment, &person.id, look.view.eye, marks.shoulders).is_some() {
        return 0.0;
    }
    let place = |of: Vec3| look.view.project(of);
    // Somebody who bends down has a head that is as large as that of somebody who stands.
    let away = place(marks.eyes).z.max(0.1);
    marks.crown.distance(marks.chin) * look.view.lens * look.view.aspect / 36.0 / away
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Blur, Scene, from_json};

    use super::{Form, fidelity, guided};

    /// Somebody who stands, seen this large, on a board that tips them over like a plank by `tilt` degrees.
    fn scene(size: &str, tilt: f32) -> Scene {
        let text = format!(
            r#"{{ "version": 1, "id": "ledge", "fps": 24,
            "props": [ {{ "id": "board", "at": [0, 0], "size": [1, 1, 0.1], "moves": [ {{ "time": 1, "tilt": [0, 0] }}, {{ "time": 2, "tilt": [{tilt}, 0] }} ] }} ],
            "cast": [ {{ "id": "blue", "height": 1.7, "at": [0, 0], "facing": 0, "on": "board" }} ],
            "shots": [ {{ "id": "pulls", "from": 0, "seconds": 4, "of": "blue", "size": "{size}", "lens": 35, "side": "front" }} ] }}"#
        );
        from_json(text.as_bytes()).unwrap()
    }

    #[test]
    fn calm_people_stay_solid_and_a_close_up_loses_its_shoulders() {
        assert_eq!(fidelity(&scene("full", 0.0)), []);
        let close = fidelity(&scene("close", 0.0));
        assert_eq!(close.len(), 1, "{close:?}");
        assert!(close[0].form == Form::Head && close[0].blur.head, "{close:?}");
        assert!(close[0].blur.start < 0.1 && close[0].blur.end > 3.8, "{close:?}");
    }

    #[test]
    fn a_body_that_leans_like_a_plank_is_a_guess_and_goes_soft() {
        let leans = fidelity(&scene("full", 55.0));
        let block = leans.iter().find(|one| one.form == Form::Block).unwrap();
        assert!(block.blur.start < 2.2 && block.blur.end > 3.5, "{leans:?}");
        // Nobody who is bent fills a block of their whole length.
        assert!(block.blur.tall.is_some_and(|tall| tall < 1.0), "{leans:?}");
        // The same scene always gets the same shapes, and they are in what the guide films.
        assert_eq!(fidelity(&scene("full", 55.0)), leans);
        assert_eq!(guided(&scene("full", 55.0)).blurs.len(), leans.len());
    }

    #[test]
    fn whoever_hangs_or_hauls_is_soft_from_the_drop_to_the_top() {
        let scene = from_json(&std::fs::read("../../../../../examples/ledge.scene.json").unwrap()).unwrap();
        let guided = guided(&scene);
        let stage = block_in_motion::Stage::new(&guided);
        for step in 0_u8..=26 {
            let time = f32::from(step).mul_add(0.2, 0.9);
            let shot = scene.shots.iter().find(|shot| time < shot.from + shot.seconds).unwrap();
            let people = stage.filmed(shot, time).people;
            assert!(people[0].loose.is_some_and(|loose| loose.share > 0.6), "red at {time}");
            assert!(time < 1.6 || people[1].loose.is_some_and(|loose| loose.share > 0.6), "blue at {time}");
        }
        // The block goes up to the edge that the hands hold.
        let block = stage.filmed(&scene.shots[0], 2.4).people[0].loose.unwrap();
        assert!((block.centre.z + block.size.z / 2.0 - 8.0).abs() < 0.05, "{block:?}");
    }

    #[test]
    fn what_the_scene_says_goes_first() {
        for size in ["full", "close"] {
            let mut scene = scene(size, 55.0);
            let does = "the stiff fall is the joke".to_owned();
            let of = vec!["blue".to_owned()];
            scene.blurs = vec![Blur {
                of,
                start: 0.0,
                end: 4.0,
                ease: 0.0,
                amount: 0.0,
                head: false,
                tall: None,
                shot: None,
                does,
            }];
            assert_eq!(fidelity(&scene), [], "{size}");
        }
    }
}
