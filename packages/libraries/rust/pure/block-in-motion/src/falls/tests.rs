//! Small scenes in which somebody could say beforehand what happens.

use block_in_physics::Kind;
use block_in_schema::{Scene, from_json};
use glam::Vec3;

use crate::Stage;

fn scene(props: &str, causes: &str, cast: &str) -> Scene {
    let text = format!(
        r#"{{ "version": 1, "id": "falls", "fps": 24, "props": [ {props} ], "causes": [ {causes} ], "cast": [ {cast} ],
        "shots": [ {{ "id": "all", "from": 0, "seconds": 6, "of": "thing", "size": "wide", "lens": 28 }} ] }}"#
    );
    from_json(text.as_bytes()).unwrap()
}

fn at(stage: &Stage<'_>, name: &str, time: f32) -> Vec3 {
    stage.at(time).props.into_iter().find(|prop| prop.id == name).unwrap().centre
}

const FREE: &str = r#"{ "id": "cut", "at": 2, "does": "the rope is cut" }"#;

#[test]
fn a_thing_falls_when_its_cause_comes_and_as_fast_as_things_fall() {
    let scene = scene(
        r#"{ "id": "thing", "at": [0, 0], "size": [1, 1, 1], "lift": 4, "material": "stone", "body": { "until": "cut" } }"#,
        FREE,
        "",
    );
    let stage = Stage::new(&scene);
    assert!((at(&stage, "thing", 1.99).z - 4.5).abs() < 1e-4, "nothing moves before its cause");
    let half = at(&stage, "thing", 2.5).z;
    assert!((half - (4.5 - 9.81 * 0.125)).abs() < 0.05, "{half}");
    // It never stops on the way: each look is lower than the one before.
    let mut last = 4.5;
    for step in 1_u8..18 {
        let now = at(&stage, "thing", f32::from(step).mul_add(0.05, 2.0));
        assert!(now.z < last, "{step}");
        last = now.z;
    }
    let end = at(&stage, "thing", 5.0).z;
    assert!((end - 0.5).abs() < 0.03, "{end}");
}

#[test]
fn what_rests_on_a_table_stays_there_until_somebody_runs_into_it() {
    let props = r#"{ "id": "table", "at": [0, 3], "size": [1.4, 0.8, 0.8] },
        { "id": "thing", "at": [0, 3], "lift": 0.8, "size": [0.2, 0.2, 0.4], "body": { "weight": 2 } },
        { "id": "crate", "at": [0, 7], "size": [0.5, 0.5, 0.5], "material": "wood", "body": {} }"#;
    let still = scene(props, "", "");
    let stage = Stage::new(&still);
    assert!(at(&stage, "thing", 5.0).distance(Vec3::new(0.0, 3.0, 1.0)) < 0.02);
    let runs = r#"{ "id": "red", "height": 1.7, "at": [2, 7], "facing": 270,
        "actions": [ { "kind": "walk", "to": [-3, 7], "pace": "run", "start": 1, "end": 3 } ] }"#;
    let run = scene(props, "", runs);
    let stage = Stage::new(&run);
    assert!(at(&stage, "crate", 4.0).x < -0.5, "{:?}", at(&stage, "crate", 4.0));
    let hit = stage.impacts().into_iter().find(|hit| hit.what == "crate").unwrap();
    assert_eq!(hit.cause.as_deref(), Some("red"), "{hit:?}");
}

#[test]
fn a_falling_prop_compresses_the_pose_once_and_the_actor_recovers() {
    let scene = scene(
        r#"{ "id": "thing", "at": [0,0], "size": [0.4,0.4,0.4], "lift": 3,
            "body": { "until":"cut", "weight": 6 } }"#,
        FREE,
        r#"{ "id":"red", "at":[0,0], "height":1.75, "facing":0 }"#,
    );
    let stage = Stage::new(&scene);
    let mut passive = stage.clone();
    passive.active = crate::active::Motion::default();
    let touches = &stage.falls.as_ref().unwrap().past.touches;
    let hit = touches.iter().find(|h| h.with == "red" && h.kind == Kind::Hit).unwrap();
    assert!(hit.reaction.z < 0.0 && (hit.reaction.length() - hit.impulse).abs() < 1e-4);
    let time = hit.start + 0.08;
    let posed = stage.at(time);
    let still = passive.at(time);
    assert_eq!(posed.props, still.props);
    assert!(posed.people[0].marks.waist.z < still.people[0].marks.waist.z - 0.002);
    assert!(stage.response(0, time).length() <= 0.03 * scene.cast[0].height);
    assert_eq!(stage.at(hit.start), passive.at(hit.start));
    assert_eq!(stage.at(1.95), passive.at(1.95));
    assert_eq!(stage.at(time), posed);
    let last = touches.iter().filter(|h| h.with == "red").map(|h| h.start).fold(0.0, f32::max);
    assert!(stage.response(0, last + 1.0).length() < 0.0001);
}

#[test]
fn gravity_that_turns_takes_along_what_is_loose_and_a_lamp_hangs_the_new_way() {
    let props = r#"{ "id": "wall", "at": [2.1, 0], "size": [0.2, 8, 4] }, { "id": "roof", "at": [0, 0], "lift": 4, "size": [4.4, 8, 0.2] },
        { "id": "thing", "at": [-1, 0], "size": [0.6, 0.6, 0.6], "material": "wood", "body": {} },
        { "id": "lamp", "at": [0, 2], "lift": 2.6, "size": [0.4, 0.4, 0.4], "material": "metal", "body": { "joint": { "kind": "hang", "long": 1 } } }"#;
    let turn = r#"{ "id": "turn", "at": 1, "does": "gravity turns", "gravity": { "down": [1, 0, 0], "over": 1 } }"#;
    let scene = scene(props, turn, "");
    let stage = Stage::new(&scene);
    assert!(at(&stage, "thing", 1.0).distance(Vec3::new(-1.0, 0.0, 0.3)) < 0.02, "it waits for its cause");
    assert!((at(&stage, "thing", 5.0).x - 1.7).abs() < 0.05, "{:?}", at(&stage, "thing", 5.0));
    let lamp = at(&stage, "lamp", 5.8);
    assert!((lamp - Vec3::new(1.2, 2.0, 4.0)).length() < 0.5, "{lamp}");
    assert!(stage.impacts().iter().filter(|hit| hit.what == "thing").all(|hit| hit.cause.as_deref() == Some("turn")));
}

#[test]
fn a_vase_breaks_into_a_low_heap_and_the_first_hit_is_the_loudest() {
    let scene = scene(
        r#"{ "id": "thing", "at": [0, 0], "size": [0.3, 0.3, 0.5], "lift": 2, "body": { "until": "cut", "breaks": 3 } }"#,
        FREE,
        "",
    );
    let stage = Stage::new(&scene);
    let all = stage.impacts();
    let hits: Vec<f32> = all.iter().filter(|hit| hit.kind == Kind::Hit).map(|hit| hit.speed).collect();
    assert!(all.iter().any(|hit| hit.kind == Kind::Break), "{all:?}");
    assert!(hits.iter().skip(1).all(|speed| *speed < 0.5 * hits[0]), "{hits:?}");
    let end = stage.at(4.0).props.remove(0);
    assert!(end.size.z < 0.15 && end.centre.z < 0.1, "{end:?}");
}

#[test]
fn only_what_falls_is_soft_and_it_never_jumps() {
    let props = r#"{ "id": "thing", "at": [0, 0], "size": [0.5, 0.5, 0.5], "lift": 3, "body": { "until": "cut" } },
        { "id": "rests", "at": [3, 0], "size": [0.5, 0.5, 0.5], "body": {} }"#;
    let scene = scene(props, FREE, "");
    let stage = Stage::new(&scene);
    let soft = |time: f32| {
        let hazes = stage.at(time).hazes;
        assert!(hazes.iter().all(|haze| haze.of == ["thing"]));
        hazes.first().map_or(0.0, |haze| haze.share)
    };
    assert!(soft(1.8) <= 0.0 && soft(4.5) <= 0.0);
    assert!((0.3..0.7).contains(&soft(2.6)), "{}", soft(2.6));
    let mut last = 0.0;
    for step in 0_u8..100 {
        let now = soft(f32::from(step).mul_add(0.03, 1.8));
        assert!((now - last).abs() < 0.2, "{step}: {last} to {now}");
        last = now;
    }
}

#[test]
fn a_dropped_thing_leaves_the_hand_and_a_stretch_begins_like_the_whole() {
    let holds = r#"{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "actions": [
        { "kind": "walk", "to": [0, 6], "pace": "run", "start": 0, "end": 2 },
        { "kind": "hold", "prop": "thing", "hand": "right", "start": 0, "end": 1.2 } ] }"#;
    let whole = scene(
        r#"{ "id": "thing", "at": [0, 0], "size": [0.2, 0.2, 0.3], "material": "metal", "body": { "weight": 1.5 } }"#,
        "",
        holds,
    );
    let mut part = whole.clone();
    part.shots[0].seconds = 3.0;
    let (one, other) = (Stage::new(&whole), Stage::new(&part));
    let falls = at(&one, "thing", 1.2) - at(&one, "thing", 1.35);
    assert!(falls.z > 0.05 && falls.y < -0.2, "it goes on as fast as the hand was: {falls}");
    assert!((at(&one, "thing", 3.0).z - 0.1).abs() < 0.1);
    for time in [0.5, 1.3, 1.7, 2.9] {
        assert_eq!(at(&one, "thing", time), at(&other, "thing", time));
    }
}
