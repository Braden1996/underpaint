//! What stands for whom, and when it goes soft.

use block_in_motion::{Loose, Stage};
use block_in_schema::{Action, Blur, Detail, Likeness, Scene, from_json};

use super::{Form, fidelity, guided, shown};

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
    let stage = Stage::new(&guided);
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
        scene.blurs =
            vec![Blur { of, start: 0.0, end: 4.0, ease: 0.0, amount: 0.0, head: false, tall: None, shot: None, does }];
        assert_eq!(fidelity(&scene), [], "{size}");
    }
}

fn detail(shape: Option<Likeness>, blur: Option<f32>) -> Detail {
    Detail { shape, blur, ..Detail::default() }
}

/// What stands for blue in the only shot, at this second.
fn there(scene: &Scene, time: f32) -> Option<Loose> {
    let guided = guided(scene);
    Stage::new(&guided).filmed(&guided.shots[0], time).people[0].loose
}

#[test]
fn shape_and_blur_are_two_settings() {
    let mut calm = scene("full", 0.0);
    assert_eq!(there(&calm, 0.5), None);
    // A sharp box fits the body, and has nothing soft in it.
    calm.guide = vec![detail(Some(Likeness::Box), None)];
    let sharp = there(&calm, 0.5).unwrap();
    assert!(sharp.share >= 1.0 && sharp.soft <= 0.0 && (1.6..1.8).contains(&sharp.size.z), "{sharp:?}");
    // A soft one is still a box, and a soft blob is still a blob.
    calm.guide = vec![detail(Some(Likeness::Box), Some(0.6))];
    let soft = there(&calm, 0.5).unwrap();
    assert!(soft.share >= 1.0 && (soft.soft - 0.6).abs() < 0.01, "{soft:?}");
    calm.guide = vec![detail(None, Some(0.6))];
    assert_eq!(there(&calm, 0.5), None);
    let all = guided(&calm);
    assert!(Stage::new(&all).filmed(&all.shots[0], 0.5).hazes.iter().any(|haze| (haze.share - 0.6).abs() < 0.01));
    // Whoever writes everything down twice gets the same.
    assert_eq!(guided(&all), all);
}

#[test]
fn what_a_person_sets_goes_before_what_is_chosen() {
    let mut leans = scene("full", 55.0);
    assert_ne!(fidelity(&leans), []);
    leans.guide = vec![detail(None, Some(0.0))];
    assert_eq!(fidelity(&leans), []);
    leans.guide = vec![detail(Some(Likeness::Body), None)];
    assert_eq!(fidelity(&leans), []);
    let guided = guided(&leans);
    assert!(Stage::new(&guided).filmed(&guided.shots[0], 2.5).people[0].bare);
    // A box that somebody asks for still goes soft by itself in the hard moment.
    leans.guide = vec![detail(Some(Likeness::Box), None)];
    assert!(there(&leans, 0.2).unwrap().soft <= 0.0 && there(&leans, 2.6).unwrap().soft > 0.3);
}

#[test]
fn whoever_moves_hard_for_most_of_a_shot_is_a_box_and_a_speaker_is_not() {
    let mut ledge = from_json(&std::fs::read("../../../../../examples/ledge.scene.json").unwrap()).unwrap();
    let all = shown(&ledge);
    let red = all.iter().find(|one| one.who == "red").unwrap();
    assert!(red.shape == Likeness::Box && !red.shape_by_hand && red.why.contains('%'), "{all:?}");
    let shot = ledge.shots[0].clone();
    let line = Action::Say {
        line: "Pull!".to_owned(),
        start: shot.from + 1.0,
        end: shot.from + 1.5,
        to: None,
        file: None,
        how: None,
    };
    ledge.cast.iter_mut().find(|person| person.id == "red").unwrap().actions.push(line);
    let speaks = shown(&ledge).into_iter().find(|one| one.who == "red" && one.shot == shot.id).unwrap();
    assert_eq!(speaks.shape, Likeness::Blob, "{speaks:?}");
}
