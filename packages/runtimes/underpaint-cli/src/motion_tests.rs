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
    assert_eq!(report["frames"], 24);
    assert_eq!(report["changes"], serde_json::json!([]));
    let (candidate, review) = run("new", &[]);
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
