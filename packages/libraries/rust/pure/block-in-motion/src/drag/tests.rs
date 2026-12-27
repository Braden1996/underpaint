//! Two people in a room, with no ledge, assist promise or motion settings.
use block_in_schema::{Action, Pace, Scene, from_json};

use crate::{ContactGap, Stage};

fn floor() -> Scene {
    from_json(
        br#"{
        "version":1,"id":"floor","fps":24,
        "cast":[
          {"id":"one","height":1.75,"at":[0,0],"facing":0,
           "actions":[{"kind":"pose","pose":"prone","start":0,"end":5}]},
          {"id":"two","height":1.85,"at":[-0.39,2],"facing":180,
           "actions":[{"kind":"reach","at":"one","spot":"wrist","hand":"left","start":1.5,"end":3.4},
                      {"kind":"walk","pace":"walk","to":[-0.39,4],"start":2,"end":4}]}],
        "shots":[{"id":"all","from":0,"seconds":8,"of":"one","size":"wide","lens":24}]
    }"#,
    )
    .unwrap()
}

fn travel(stage: &Stage<'_>, t: f32) -> f32 {
    stage.place("one", t).unwrap().y
}

#[test]
fn a_wrist_drives_the_pull_then_the_person_slows_to_a_stop() {
    let scene = floor();
    let stage = Stage::new(&scene);
    let settled = stage.at(4.5);
    assert_eq!(travel(&stage, 2.0), 0.0);
    let release = travel(&stage, 3.4);
    assert!(release > 0.8, "{release}");
    for t in [1.5, 2.0, 2.4, 3.0, 3.39] {
        let grips = stage.hand_contacts(&stage.at(t), t);
        assert!(grips[0].gap < ContactGap::LIMIT, "{t}: {grips:?}");
    }
    let mut last = release;
    let mut step = 0.09;
    for frame in 1..=20_u8 {
        let now = travel(&stage, 3.4 + f32::from(frame) * 0.05);
        assert!((now - last) >= 0.0 && now - last <= step + 1e-5);
        step = now - last;
        last = now;
    }
    assert!((0.05..0.3).contains(&(last - release)));
    assert!((last - travel(&stage, 6.5)).abs() < 1e-6);
    assert_eq!(stage.at(4.5), settled);
}

#[test]
fn an_unreachable_or_released_wrist_does_not_pull() {
    let mut scene = floor();
    scene.cast[1].at[0] = -5.0;
    assert_eq!(travel(&Stage::new(&scene), 4.5), 0.0);
    let mut scene = floor();
    let Action::Reach { end, .. } = &mut scene.cast[1].actions[0] else { unreachable!() };
    *end = 2.0;
    assert_eq!(travel(&Stage::new(&scene), 4.5), 0.0);
}

#[test]
fn a_pull_stays_on_one_level_even_across_a_small_step() {
    let mut scene = floor();
    for person in &mut scene.cast {
        person.lift = 8.0;
    }
    let stage = Stage::new(&scene);
    assert!(travel(&stage, 3.4) > 0.8);
    assert!(super::backing(&scene.cast[1], &scene.cast, 2.0));
    scene.cast[1].lift += 0.02;
    let other = Stage::new(&scene);
    assert!(!other.beside(0, 1));
    assert!(!super::backing(&scene.cast[1], &scene.cast, 2.0));
    assert_eq!(travel(&other, 4.5), 0.0);
}

#[test]
fn the_traveller_stops_relative_to_the_moving_floor() {
    let mut scene = floor();
    scene.props = from_json(
        br#"{
        "version":1,"id":"raft","fps":24,
        "props":[{"id":"deck","at":[0,0],"size":[12,12,0.1],
            "moves":[{"time":0,"at":[0,0]},{"time":6,"at":[9,0]}]}],
        "cast":[],"shots":[]
    }"#,
    )
    .unwrap()
    .props;
    for person in &mut scene.cast {
        person.on = Some("deck".into());
        person.lift = 0.1;
    }
    let stage = Stage::new(&scene);
    let first = stage.at(4.1);
    let last = stage.at(4.9);
    let a = first.people[0].marks.waist;
    let b = last.people[0].marks.waist;
    assert!(b.x - a.x > 0.5 && travel(&stage, 4.1) > 0.8);
    let here = first.props[0].local(a);
    let there = last.props[0].local(b);
    assert!(here.truncate().distance(there.truncate()) < 0.005, "{here} vs {there}");
    let standing = stage.at(6.5);
    for person in standing.people {
        assert!((standing.props[0].local(person.marks.feet).z - 0.05).abs() < 0.0001);
    }
}

#[test]
fn standing_and_walking_again_keeps_the_next_directed_destination() {
    let mut scene = floor();
    scene.cast[0].actions.push(Action::Walk { pace: Pace::Walk, start: 6.0, end: 8.0, to: [0.0, 3.0], how: None });
    scene.cast[0].actions.push(Action::Walk { pace: Pace::Walk, start: 9.0, end: 10.0, to: [0.0, 4.0], how: None });
    let stage = Stage::new(&scene);
    let stopped = travel(&stage, 4.5);
    assert!(stopped > 0.8 && (travel(&stage, 6.0) - stopped).abs() < 1e-5);
    assert!((stopped..3.0).contains(&travel(&stage, 7.0)));
    assert!((travel(&stage, 8.0) - 3.0).abs() < 1e-5);
    assert!((travel(&stage, 9.0) - 3.0).abs() < 1e-5);
    assert!((travel(&stage, 10.0) - 4.0).abs() < 1e-5);
}
