//! Every camera test can ask for the last frame first.

use block_in_motion::Stage;
use block_in_schema::{Scene, from_json, from_msgpack, to_json, to_msgpack};
use glam::Vec3;

use crate::{View, view};

fn camera(base: &str, cues: &str) -> Scene {
    let text = format!(
        r#"{{
        "version":1,"id":"rig","fps":24,
        "props":[{{"id":"one","at":[0,0],"size":[1,1,2]}},
        {{"id":"other","at":[4,0],"size":[1,1,1]}}],
        "shots":[{{"id":"a","from":2,"seconds":4,"of":"one","size":"full","lens":36,
            "rig":{{"base":{base},"cues":[{cues}]}}}}]
    }}"#
    );
    let scene = from_json(text.as_bytes()).unwrap();
    assert_eq!(from_json(&to_json(&scene).unwrap()).unwrap(), scene);
    assert_eq!(from_msgpack(&to_msgpack(&scene).unwrap()).unwrap(), scene);
    scene
}

const FIXED: &str = r#"{"kind":"fixed","eye":[0,-4,1],"at":[0,0,1]}"#;
fn at(stage: &Stage<'_>, time: f32) -> View {
    view(stage, &stage.scene().shots[0], time, 2.0).unwrap()
}

#[test]
fn the_horizon_stays_continuous_during_a_vertical_arc() {
    let scene = camera(FIXED, r#"{"kind":"verticalArc","degrees":180,"ease":"linear"}"#);
    let stage = Stage::new(&scene);
    let end = at(&stage, 6.0);
    assert!(end.up.dot(-Vec3::Z) > 0.999);
    let top = at(&stage, 4.0);
    assert!(top.eye.distance(Vec3::Z * 5.0) < 0.0001);
    for time in [3.99, 4.0, 4.01] {
        let view = at(&stage, time);
        assert!(view.right.dot(Vec3::X) > 0.999);
        assert!(view.up.dot(top.up) > 0.999);
        assert!((view.eye.distance(Vec3::Z) - 4.0).abs() < 1e-5);
    }
    assert_eq!(end, at(&stage, 6.0));
}

#[test]
fn two_orbits_can_reverse_and_finish_in_a_dolly_zoom() {
    let scene = camera(
        FIXED,
        r#"{"kind":"orbit","degrees":720,"span":[0,0.5],"ease":"linear"},
        {"kind":"orbit","degrees":-90,"span":[0.5,1]},
        {"kind":"dollyZoom","distanceRatio":0.5,"span":[0.5,1]}"#,
    );
    let stage = Stage::new(&scene);
    for time in [2.25, 3.25] {
        assert!(at(&stage, time).eye.distance(Vec3::new(-4.0, 0.0, 1.0)) < 1e-5);
    }
    assert!(at(&stage, 4.0).eye.distance(at(&stage, 2.0).eye) < 1e-5);
    let end = at(&stage, 6.0);
    assert!(end.eye.distance(Vec3::new(2.0, 0.0, 1.0)) < 1e-5);
    assert!((end.lens - 18.0).abs() < 1e-5);
    assert!((end.project(Vec3::Z * 2.0).y - at(&stage, 2.0).project(Vec3::Z * 2.0).y).abs() < 1e-5);
}

#[test]
fn translation_can_hold_its_orientation_or_its_target() {
    for hold in [false, true] {
        let cue = format!(
            r#"{{"kind":"truck","metres":1,"holdAim":{hold}}},
            {{"kind":"pedestal","metres":1,"holdAim":{hold}}}"#
        );
        let scene = camera(FIXED, &cue);
        let end = at(&Stage::new(&scene), 6.0);
        assert!(end.eye.distance(Vec3::new(1.0, -4.0, 2.0)) < 1e-5);
        let aim = if hold { Vec3::Z - end.eye } else { Vec3::Y };
        assert!(end.ahead.dot(aim.normalize()) > 0.999);
    }
}

#[test]
fn consecutive_lenses_hold_and_camera_turns_on_its_axis() {
    let scene = camera(
        FIXED,
        r#"{"kind":"zoom","lens":50,"span":[0,0.25]},
        {"kind":"zoom","lens":100,"span":[0.5,1],"ease":"linear"},
        {"kind":"pan","degrees":90},{"kind":"tilt","degrees":45},{"kind":"roll","degrees":135}"#,
    );
    let stage = Stage::new(&scene);
    assert!((at(&stage, 3.5).lens - 50.0).abs() < 1e-5);
    assert!((at(&stage, 5.0).lens - 75.0).abs() < 1e-5);
    let end = at(&stage, 6.0);
    assert_eq!(end.eye, at(&stage, 2.0).eye);
    assert!(end.ahead.dot((Vec3::X + Vec3::Z).normalize()) > 0.999);
    assert!(end.up.z < 0.0);
}

#[test]
fn group_preserves_margin_and_places_the_centre() {
    let scene = camera(
        r#"{"kind":"group","targets":["other"],"margin":0.1,"headroom":0.1,"screen":[0.4,0.55]}"#,
        r#"{"kind":"truck","metres":2,"holdAim":true}"#,
    );
    let stage = Stage::new(&scene);
    let view = at(&stage, 2.0);
    let centre = view.project(Vec3::new(2.0, 0.0, 0.75));
    assert!((centre.x + 0.2).abs() < 1e-5 && (centre.y + 0.1).abs() < 1e-5);
    let moved = at(&stage, 6.0).project(Vec3::new(2.0, 0.0, 0.75));
    assert!(moved.truncate().distance(centre.truncate()) < 1e-5);
    for point in [Vec3::new(-0.5, -0.5, 2.0), Vec3::new(4.5, -0.5, 0.0)] {
        let seen = view.project(point);
        assert!(seen.x.abs() <= 0.801 && (-0.801..0.601).contains(&seen.y), "{seen}");
    }
}

#[test]
fn the_group_fits_the_actual_camera_angle() {
    use block_in_schema::Angle;
    let mut scene =
        camera(r#"{"kind":"group","targets":["other"],"margin":0.1,"headroom":0.1,"screen":[0.4,0.55]}"#, "");
    for angle in [Angle::LowAngle, Angle::HighAngle, Angle::Overhead, Angle::Dutch] {
        scene.shots[0].angle = angle;
        let view = at(&Stage::new(&scene), 2.0);
        let centre = view.project(Vec3::new(2.0, 0.0, 0.75));
        assert!((centre.x + 0.2).abs() < 1e-5 && (centre.y + 0.1).abs() < 1e-5);
        let (rise, roll) = crate::words::angle(angle);
        assert!((view.ahead.z + libm::sinf(rise.to_radians())).abs() < 1e-5);
        assert!((view.right.z.abs() - libm::sinf(roll.to_radians())).abs() < 1e-5);
        for prop in &scene.props {
            for dx in [-0.5, 0.5] {
                for y in [-0.5, 0.5] {
                    for z in [0.0, prop.size[2]] {
                        let seen = view.project(Vec3::new(prop.at[0] + dx, y, z));
                        assert!(seen.x.abs() <= 0.801 && (-0.801..0.601).contains(&seen.y), "{angle:?}: {seen}");
                    }
                }
            }
        }
    }
}

#[test]
fn a_route_turns_with_a_prop_and_remembers_the_last_heading_after_a_stop() {
    let mut scene = camera(r#"{"kind":"route","offset":[2,0,0],"smoothing":0.1}"#, "");
    let key = |time, at| block_in_schema::Key { time, at: Some(at), ..Default::default() };
    scene.props[0].moves = vec![key(2.0, [0.0, 0.0]), key(3.0, [0.0, 4.0]), key(4.0, [4.0, 4.0])];
    let stage = Stage::new(&scene);
    assert!(at(&stage, 5.9).eye.distance(Vec3::new(4.0, 2.0, 1.0)) < 0.001);
    assert!(at(&stage, 2.5).eye.distance(Vec3::new(2.0, 2.0, 1.0)) < 0.001);
}

#[test]
fn mounting_uses_local_axes_and_does_not_reassign_the_subject() {
    let mut scene = camera(r#"{"kind":"mount","host":"other","anchor":"prop","offset":[0,1,0]}"#, "");
    scene.props[1].facing = 90.0;
    let view = at(&Stage::new(&scene), 2.0);
    assert!(view.eye.distance(Vec3::new(5.0, 0.0, 0.5)) < 1e-5);
    assert!(view.project(Vec3::Z).truncate().length() < 1e-5);
}

#[test]
fn a_legacy_path_retains_operator_sway_and_takes_precedence_over_moves() {
    let mut scene = camera(FIXED, "");
    let shot = &mut scene.shots[0];
    shot.rig = None;
    shot.moves.push(block_in_schema::Move::OrbitRight);
    shot.path = [2.0, 6.0]
        .map(|time| block_in_schema::Stand { time, eye: [0.0, -4.0, 1.0], at: [0.0, 0.0, 1.0], lens: None, roll: None })
        .to_vec();
    shot.operator = block_in_schema::Operator::Locked;
    let steady = at(&Stage::new(&scene), 3.1);
    assert_eq!(steady.ahead, Vec3::Y);
    scene.shots[0].operator = block_in_schema::Operator::Handheld;
    let swaying = at(&Stage::new(&scene), 3.1);
    assert_eq!(swaying.eye, steady.eye);
    assert!(swaying.ahead.distance(steady.ahead) > 0.0001);
    let mut rig = camera(FIXED, "");
    rig.shots[0].operator = block_in_schema::Operator::Handheld;
    assert_eq!(swaying, at(&Stage::new(&rig), 3.1));
}

#[test]
fn an_empty_subject_rig_applies_operator_sway_once() {
    let mut scene = camera(r#"{"kind":"subject"}"#, "");
    scene.shots[0].operator = block_in_schema::Operator::Handheld;
    let rig = at(&Stage::new(&scene), 3.1);
    scene.shots[0].rig = None;
    let normal = at(&Stage::new(&scene), 3.1);
    assert!(rig.ahead.distance(normal.ahead) < 1e-5);
    assert!(rig.eye.distance(normal.eye) < 1e-5);
    let serialized = String::from_utf8(to_json(&scene).unwrap()).unwrap();
    assert!(!serialized.contains("\"rig\":"));
}
