//! Regressions for the motion command, including the serialized scene used by downstream commands.
use std::fs;

use block_in_schema::{Scene, from_json, to_json};
use serde_json::Value;

use crate::kinematics::{Check, inspect};

fn sample() -> Scene {
    from_json(
        br#"{"version":1,"id":"chase","fps":24,"picture":[128,72],
     "props":[{"id":"runner","at":[0,0],"size":[0.4,0.6,0.4],"movedBy":"its own legs",
       "moves":[{"time":0,"at":[0,0]},{"time":0.1,"at":[0,0]},{"time":0.2,"at":[0,0.06]},
        {"time":0.3,"at":[0,0.75]},{"time":0.4,"at":[0,1.2]},{"time":0.5,"at":[0,1.3]},
        {"time":0.6,"at":[0,1.6]},{"time":0.7,"at":[0,1.7]},{"time":0.8,"at":[0,1.72]},
        {"time":0.9,"at":[0,1.95]},{"time":1,"at":[0,2]}]}],
     "shots":[{"id":"pursuit","of":"runner","from":0,"seconds":1,"size":"wide","lens":24,"operator":"locked",
       "path":[{"time":0,"eye":[0,-5,0.5],"at":[0,0,0.5]},{"time":1,"eye":[0,-5,0.5],"at":[0,0,0.5]}]}]}"#,
    )
    .unwrap()
}

#[test]
fn check_only_is_inert_and_repaired_motion_survives_export() {
    let root = std::env::temp_dir().join(format!("underpaint-movement-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let file = root.join("start.scene.json");
    let original = sample();
    fs::write(&file, to_json(&original).unwrap()).unwrap();
    let run = |name: &str, flags: &[&str]| {
        let dir = root.join(name);
        let mut out = Vec::new();
        let _ = crate::motion::run(file.to_str().unwrap(), &dir, flags, &mut out).unwrap();
        let report: Value = serde_json::from_slice(&out).unwrap();
        let copy = from_json(&fs::read(dir.join("candidate.scene.json")).unwrap()).unwrap();
        (copy, report)
    };
    let (baseline, report) = run("initial", &["--check-only"]);
    assert_eq!(baseline, original);
    assert_eq!(report["support"]["before"], report["support"]["after"]);
    assert_eq!(report["support"]["before"]["transfers"], serde_json::json!([]));
    assert_eq!(report["frames"], 24);
    assert_eq!(report["changes"], serde_json::json!([]));
    let (candidate, review) = run("new", &[]);
    assert_eq!(review["support"], report["support"]);
    assert_eq!(review["changes"].as_array().unwrap().len(), 1, "{}", review["trials"]);
    assert_eq!(candidate.shots, original.shots);
    let (before, after) = (&original.props[0].moves, &candidate.props[0].moves);
    assert_eq!(before[..2], after[..2]);
    assert_eq!(before.last(), after.last());
    for (a, b) in before.iter().zip(after) {
        assert_eq!(a.time.to_bits(), b.time.to_bits());
        assert!((a.at.unwrap()[1] - b.at.unwrap()[1]).abs() <= 0.141);
    }
    let read = inspect(&candidate).unwrap();
    read.improves(&inspect(&original).unwrap()).unwrap();
    // Compare both through the same JSON number conversion.
    let replay = serde_json::to_vec(&read.report(&candidate, &read)).unwrap();
    let replay: Value = serde_json::from_slice(&replay).unwrap();
    assert_eq!(replay[0]["after"], review["metrics"][0]["after"]);
    assert_eq!(from_json(&fs::read(&file).unwrap()).unwrap(), original);
    crate::motion::run(file.to_str().unwrap(), &root.join("new"), &[], &mut Vec::new()).unwrap_err();
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rests_and_the_four_keys_of_an_event_are_fixed() {
    let original = sample();
    let mut copy = original.clone();
    let keys = &mut copy.props[0].moves;
    crate::easing::ease(keys, Check::Drive, &[0.27], &original);
    assert_eq!(keys[..5], original.props[0].moves[..5]);
    for k in keys.iter_mut() {
        k.at = Some([0.0, 0.0]);
    }
    let before = inspect(&copy).unwrap();
    assert_eq!(before.concerns().count(), 0);
    before.improves(&before).unwrap_err();
}

#[test]
fn the_rehearsal_reports_the_filmed_grip_and_both_responses() {
    let source = "../../../examples/ledge.scene.json";
    let folder = std::env::temp_dir().join(format!("underpaint-grip-{}", std::process::id()));
    let mut out = Vec::new();
    let _ = crate::motion::run(source, &folder, &["--check-only"], &mut out).unwrap();
    let report: Value = serde_json::from_slice(&out).unwrap();
    fs::remove_dir_all(folder).unwrap();
    let scene = block_in_lint::guided(&crate::read(source).unwrap());
    let stage = block_in_motion::Stage::new(&scene);
    assert_eq!(report["changes"], serde_json::json!([]));
    assert_eq!(report["support"]["before"], report["support"]["after"]);
    let summary = &report["support"]["before"];
    assert_eq!(summary["unsupported"], serde_json::json!([]));
    let loads = summary["transfers"].as_array().unwrap();
    assert!(!loads.is_empty(), "{summary}");
    for transfer in loads {
        assert_eq!(transfer["who"], "red");
        assert_eq!(transfer["by"], "blue");
        let clock: f32 = serde_json::from_value(transfer["at"].clone()).unwrap();
        let shot = scene.shots.iter().find(|shot| shot.id == transfer["shot"]).unwrap();
        let moment = stage.filmed(shot, clock);
        let bodies = stage.support(&moment, clock);
        let newtons: f32 = serde_json::from_value(transfer["estimated_newtons"].clone()).unwrap();
        assert!(
            bodies[1].loads.iter().any(|load| {
                load.actor == 0
                    && serde_json::json!(load.hand) == transfer["hand"]
                    && (load.force - newtons).abs() < 0.001
            }),
            "{transfer}"
        );
    }
    for (index, actor) in scene.cast.iter().enumerate() {
        let responses = summary["responses"].as_array().unwrap();
        let peak = responses.iter().find(|r| r["who"] == actor.id).unwrap();
        let at = serde_json::from_value(peak["at"].clone()).unwrap();
        let cm: f32 = serde_json::from_value(peak["cm"].clone()).unwrap();
        assert!(cm > 0.0 && (cm - stage.response(index, at).length() * 100.0).abs() < 0.001);
    }
}

#[test]
fn a_reach_out_of_range_does_not_transfer_weight() {
    let mut scene = crate::read("../../../examples/ledge.scene.json").unwrap();
    scene.cast[1].at = [-4.0, 1.4];
    let evidence = inspect(&scene).unwrap();
    let report = evidence.support(&scene, &evidence);
    assert_eq!(report["before"]["transfers"], serde_json::json!([]));
    assert_eq!(report["before"]["edges"][0]["who"], "red");
}
