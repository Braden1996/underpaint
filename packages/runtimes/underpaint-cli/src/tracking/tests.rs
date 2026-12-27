use block_in_camera::view;
use block_in_motion::Stage;
use block_in_schema::{Operator, Scene, from_json};
use glam::Vec3;

use super::alternatives;

fn run() -> Scene {
    from_json(
        br#"{
        "version":1, "id":"run", "fps":24,
        "props":[{"id":"floor", "at":[0,0], "size":[4,25,0.1],
            "moves":[{"time":1.5,"tilt":[0,0]},{"time":2.5,"tilt":[0,90]},
                     {"time":3.5,"tilt":[0,90]},{"time":4.5,"tilt":[0,0]}]}],
        "cast":[{"id":"red","height":1.7,"at":[-0.6,0],"on":"floor","facing":0,
                 "actions":[{"kind":"walk","to":[-0.6,24],"pace":"run","start":0,"end":6}]},
                {"id":"blue","height":1.8,"at":[0.6,1],"on":"floor","facing":0,
                 "actions":[{"kind":"walk","to":[0.6,25],"pace":"run","start":0,"end":6}]}],
        "shots":[{"id":"runs","of":"red","size":"full","from":0,"seconds":6,"lens":26,
                  "path":[{"time":0,"eye":[0,5,1],"at":[0,0,1]},
                          {"time":3,"eye":[0,17,1],"at":[0,12,1]},
                          {"time":6,"eye":[0,29,1],"at":[0,24,1]}]}]
    }"#,
    )
    .unwrap()
}

#[test]
fn a_turning_floor_stays_under_both_runners() {
    let scene = run();
    let stage = Stage::new(&scene);
    let wrong = view(&stage, &scene.shots[0], 3.0, 2.39).unwrap();
    let up = stage.at(3.0).props[0].axes[2];
    assert!(wrong.up.dot(up).abs() < 0.05);
    let choices = alternatives(&scene, &stage, 0);
    let fixed = &choices[0].shot;
    assert_eq!(alternatives(&scene, &stage, 0)[0].shot, *fixed);
    let mut previous = None;
    for tick in 0..=144_u8 {
        let time = f32::from(tick) / 24.0;
        let frame = stage.at(time);
        let camera = view(&stage, fixed, time, crate::film::aspect(&scene)).unwrap();
        assert!(camera.up.dot(frame.props[0].axes[2]) > 0.98, "{time}");
        assert!(camera.ahead.dot(Vec3::Y) < -0.95, "{time}");
        for person in frame.people {
            for mark in [person.marks.feet, person.marks.crown] {
                let point = camera.project(mark);
                assert!(point.z > 0.0 && point.truncate().abs().max_element() < 1.0, "{time}: {point:?}");
            }
        }
        if let Some(up) = previous {
            assert!(camera.up.dot(up) > 0.98, "{time}");
        }
        previous = Some(camera.up);
    }
    let local = &choices[1].shot;
    for time in [0.0, 6.0] {
        let old = view(&stage, &scene.shots[0], time, 2.39);
        assert_eq!(view(&stage, local, time, 2.39), old);
    }
}

#[test]
fn a_chase_stays_behind_and_never_replaces_a_locked_camera_or_a_plate() {
    let mut scene = run();
    for key in &mut scene.shots[0].path {
        key.eye[1] -= 10.0;
    }
    let stage = Stage::new(&scene);
    let choices = alternatives(&scene, &stage, 0);
    assert!(!choices.is_empty());
    for choice in choices {
        assert!(view(&stage, &choice.shot, 3.0, 2.39).unwrap().ahead.y > 0.9);
    }
    scene.shots[0].operator = Operator::Locked;
    assert!(alternatives(&scene, &Stage::new(&scene), 0).is_empty());
    scene.shots[0].operator = Operator::Handheld;
    scene.shots[0].image = Some("background.png".to_owned());
    assert!(alternatives(&scene, &Stage::new(&scene), 0).is_empty());
}

#[test]
fn parallel_tracking_keeps_the_side_of_the_opening_composition() {
    let mut scene = run();
    scene.props[0].moves.clear();
    for key in &mut scene.shots[0].path {
        key.eye = [5.0, key.at[1], 1.0];
    }
    let stage = Stage::new(&scene);
    let choices = alternatives(&scene, &stage, 0);
    let path = &choices[0].shot.path;
    assert!(path.iter().all(|key| key.eye[0] - key.at[0] > 4.0));
    assert!(path.last().unwrap().eye[1] - path[0].eye[1] > 20.0);
    let mut held = scene.clone();
    for key in &mut held.shots[0].path {
        key.eye = [5.0, 0.0, 1.0];
    }
    assert!(alternatives(&held, &Stage::new(&held), 0).is_empty());
}
