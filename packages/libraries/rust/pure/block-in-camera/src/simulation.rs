//! Check camera positions against actual motion samples. No authored camera path stands in for a simulation.

use block_in_motion::Stage;
use block_in_schema::{Scene, from_json};
use glam::Vec3;

use crate::{View, view};

fn scene(props: &str, causes: &str, base: &str) -> Scene {
    let text = format!(
        r#"{{"version":1,"id":"flight","fps":24,
            "props":[{props}],"causes":[{causes}],
            "shots":[{{"id":"follow","from":0,"seconds":4,"of":"case","size":"full","lens":35,
            "operator":"locked","rig":{{"base":{base}}}}}]}}"#
    );
    from_json(text.as_bytes()).unwrap()
}

fn at(stage: &Stage<'_>, time: f32) -> View {
    view(stage, &stage.scene().shots[0], time, 2.0).unwrap()
}

const DROP: &str = r#"{"id":"release","at":0.5,"does":"The rope snaps."}"#;
const CASE: &str = r#"{"id":"case","at":[0,0],"lift":8,"shape":"ball","size":[1,1,1],"body":{"until":"release"}}"#;

#[test]
fn a_route_follows_a_vertical_fall_and_holds_its_last_heading_after_landing() {
    let source = scene(CASE, DROP, r#"{"kind":"route","offset":[0,-2,0]}"#);
    let stage = Stage::new(&source);
    let late = at(&stage, 3.85);
    assert!(stage.at(0.35).props[0].centre.z - stage.at(3.85).props[0].centre.z > 7.9);
    for time in [3.85, 1.45, 1.0, 0.35] {
        let camera = at(&stage, time);
        let target = stage.at(time).props[0].centre;
        assert!(camera.eye.distance(target + Vec3::Z * 2.0) < 0.01, "{time}: {camera:?}");
        assert!(camera.ahead.dot(Vec3::NEG_Z) > 0.999);
        assert!(camera.right.dot(Vec3::X) > 0.999);
    }
    assert_eq!(late, at(&stage, 3.85));
}

#[test]
fn a_route_follows_a_rider_in_the_frame_of_the_falling_support() {
    let mut source = scene(
        r#"{"id":"case","at":[0,0],"lift":8,"size":[3,3,0.03],"body":{"until":"release"}}"#,
        DROP,
        r#"{"kind":"route","offset":[0,-3,0]}"#,
    );
    source.cast = from_json(
        br#"{"version":1,"id":"riders","fps":24,
            "cast":[{"id":"red","height":1.7,"at":[0,0],"facing":0,"on":"case"}]}"#,
    )
    .unwrap()
    .cast;
    source.shots[0].of = "red".into();
    let stage = Stage::new(&source);
    let here = |time| stage.at(time).people[0].place;
    for time in [1.25, 0.8] {
        let marks = &stage.at(time).people[0].marks;
        let target = marks.feet.midpoint(marks.crown);
        let camera = at(&stage, time);
        let heading = (here(time + 0.12) - here(time - 0.12)).normalize();
        assert!(heading.z < -0.95);
        assert!(camera.ahead.dot(heading) > 0.999, "{time}: {camera:?}");
        assert!(camera.eye.distance(target - 3.0 * camera.ahead) < 1e-4);
    }
}

#[test]
fn a_keyed_lift_keeps_its_ground_plane_route() {
    let source = scene(
        r#"{"id":"case","at":[0,0],"size":[1,1,1],"moves":[{"time":0,"lift":1},{"time":4,"lift":5}]}"#,
        "",
        r#"{"kind":"route","offset":[0,-2,0]}"#,
    );
    let stage = Stage::new(&source);
    for time in [3.2, 0.8] {
        let target = stage.at(time).props[0].centre;
        let camera = at(&stage, time);
        assert!(camera.eye.distance(target - 2.0 * Vec3::Y) < 1e-4);
        assert_eq!(camera.up, Vec3::Z);
    }
}

#[test]
fn a_route_tracks_a_change_of_direction_under_two_impulses() {
    let source = scene(
        r#"{"id":"case","at":[0,0],"lift":4,"size":[1,1,1],"body":{}}"#,
        r#"{"id":"float","at":0,"does":"The case floats.","gravity":{"down":[0,0,0]}},
        {"id":"start","at":0.2,"does":"The case is pushed.","of":"case","push":[0,4,0]},
        {"id":"turn","at":1.8,"does":"Another push changes its course.","of":"case","push":[4,-4,3]}"#,
        r#"{"kind":"route","offset":[2,-3,1],"lookAhead":0.2}"#,
    );
    let stage = Stage::new(&source);
    let centre = |time| stage.at(time).props[0].centre;
    for time in [2.25, 0.8] {
        let camera = at(&stage, time);
        let ahead = (centre(time + 0.12) - centre(time - 0.12)).normalize();
        let right = ahead.cross(Vec3::Z).normalize();
        let expected = centre(time) + 2.0 * right - 3.0 * ahead + right.cross(ahead);
        assert!(camera.eye.distance(expected) < 1e-4, "{time}: {camera:?}");
        assert!(camera.project(centre(time + 0.2)).truncate().length() < 1e-4);
    }
}

const TUMBLE: &str = r#"{"id":"case","at":[0,0],"lift":2,"size":[0.65,0.7,1.8],"tilt":[0,38],
    "body":{"until":"release"}},
    {"id":"handle","at":[0,0],"lift":1.8,"size":[0.15,0.15,0.15],"on":"case"}"#;

#[test]
fn a_downward_mount_on_a_tumbling_child_keeps_the_hosts_right_axis() {
    let source = scene(
        TUMBLE,
        DROP,
        r#"{"kind":"mount","host":"handle","anchor":"prop","offset":[0,0,1],"aim":[0,0,0],"horizon":"host"}"#,
    );
    let stage = Stage::new(&source);
    let before = stage.at(0.25).props[1].axes[2];
    assert!(before.dot(stage.at(3.7).props[1].axes[2]) < 0.95);
    for frame in (0..96_u8).rev() {
        let time = f32::from(frame) / 24.0;
        let moment = stage.at(time);
        let handle = &moment.props[1];
        let camera = at(&stage, time);
        assert!(camera.eye.distance(handle.centre + handle.axes[2]) < 1e-4);
        assert!(camera.ahead.dot(-handle.axes[2]) > 0.9999);
        assert!(camera.right.dot(handle.axes[0]) > 0.9999, "{time}: {camera:?}");
        assert!(camera.up.dot(handle.axes[1]) > 0.9999);
    }
}

#[test]
fn a_level_mount_uses_the_hosts_direction_but_keeps_the_world_horizon() {
    let source =
        scene(TUMBLE, DROP, r#"{"kind":"mount","host":"case","anchor":"prop","offset":[0,1,0],"aim":[0,2,0]}"#);
    let stage = Stage::new(&source);
    for time in [0.7, 1.1, 1.3, 1.45, 2.6] {
        let prop = &stage.at(time).props[0];
        let camera = at(&stage, time);
        assert!(camera.ahead.dot(prop.axes[1]) > 0.9999);
        assert!(camera.right.z.abs() < 1e-5 && camera.up.z > 0.0);
    }
}

#[test]
fn smoothing_a_tumble_does_not_shorten_the_mount() {
    let source = scene(
        TUMBLE,
        DROP,
        r#"{"kind":"mount","host":"case","anchor":"prop","offset":[0,0,2],"aim":[0,2,2],
         "horizon":"host","smoothing":0.25}"#,
    );
    let stage = Stage::new(&source);
    for time in [1.1, 1.2, 1.3, 1.4] {
        let centre: Vec3 =
            [-0.25, -0.125, 0.0, 0.125, 0.25].into_iter().map(|dt| stage.at(time + dt).props[0].centre).sum::<Vec3>()
                / 5.0;
        let camera = at(&stage, time);
        assert!(camera.eye.distance(centre + 2.0 * camera.up) < 1e-4, "{time}: {camera:?}");
        assert!((camera.right.cross(camera.ahead) - camera.up).length() < 1e-5);
    }
}
