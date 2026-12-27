use std::fs;

use block_in_lint::guided;
use block_in_motion::Stage;
use block_in_schema::{Scene, from_json, to_json};
use serde_json::Value;

use super::{guard, run};
use crate::kinematics::{Check, Evidence, measure};

pub(super) fn sample() -> Scene {
    from_json(
        br#"{
        "version":1,"fps":24,"id":"across","picture":[176,86],
        "cast":[{"id":"red","height":1.78,"at":[0,0],"facing":0,
            "actions":[{"kind":"walk","to":[0,14],"pace":"run","start":0,"end":3}]}],
        "shots":[{"id":"lead","of":"red","size":"full","from":0,"seconds":1.5,"lens":24,"operator":"locked",
        "path":[{"time":0,"eye":[0,4,1],"at":[0,0,1]},{"time":1.5,"eye":[0,11,1],"at":[0,7,1]}]},
        {"id":"follow","of":"red","size":"full","from":1.5,"seconds":1.5,"lens":23,
        "path":[{"time":0,"eye":[0,1,1],"at":[0,7,1]},{"time":1.5,"eye":[0,8,1],"at":[0,14,1]}]}]
    }"#,
    )
    .unwrap()
}

#[test]
fn the_worst_recording_match_can_move_inside_one_walk_only() {
    use block_in_lint::{Finding, Rule, Severity};
    let issue = Finding {
        who: "red".into(),
        rule: Rule::ForcedStep,
        at: 0.8,
        measured: Some(1.5),
        limit: Some(0.9),
        message: "strain".into(),
        fix: "slow down".into(),
        severity: Severity::Warning,
    };
    let before = std::slice::from_ref(&issue);
    let mut eased = issue.clone();
    eased.measured = Some(1.0);
    eased.at = 2.7;
    guard::findings(&sample(), before, std::slice::from_ref(&eased)).unwrap();
    eased.at = 4.0;
    guard::findings(&sample(), before, &[eased]).unwrap_err();
}

#[test]
fn moving_a_grasp_failure_is_not_a_repair() {
    let mut prior = Evidence::default();
    let mut next = Evidence::default();
    prior.sample(0, "red", Check::Contact, 3, 50.0);
    prior.sample(0, "red", Check::Contact, 4, 0.0);
    next.sample(0, "red", Check::Contact, 3, 0.0);
    next.sample(0, "red", Check::Contact, 4, 40.0);
    guard::physical(&prior, &next, true).unwrap_err();
}

#[test]
fn recovery_obeys_the_scene_clock_when_the_edit_skips_forward() {
    let mut scene = sample();
    scene.motion.stride.push("red".into());
    scene.shots[1].from = 12.0;
    let plan = super::Plan { scene, changes: vec![] };
    let mut old = Evidence::default();
    old.sample(1, "red", Check::Snap, 36, 1.2);
    let mut new = old.clone();
    assert!(plan.recover(&old, &new).is_none());
    new.sample(1, "red", Check::Snap, 36, 7.5);
    let recovered = plan.recover(&old, &new).unwrap();
    let [start, end] = recovered.scene.motion.protect[0];
    assert!(start > 11.5 && start < 12.0 && end > 12.0 && end < 12.5);
    assert_eq!(plan.scene.motion.protect, Vec::<[f32; 2]>::new());
}

#[test]
fn coverage_and_contact_counts_are_hard_constraints() {
    let mut old = Evidence::default();
    for i in 0..6 {
        old.sample(0, "red", Check::Plant, i, 4.0);
    }
    let mut new = Evidence::default();
    for i in 0..3 {
        new.sample(0, "red", Check::Plant, i, 0.0);
    }
    guard::physical(&old, &new, true).unwrap_err();
    for i in 3..6 {
        new.sample(0, "red", Check::Plant, i + 1, 0.0);
    }
    guard::physical(&old, &new, true).unwrap();
    new.sample(1, "red", Check::Flight, 7, 0.7);
    guard::physical(&old, &new, true).unwrap_err();
    let report = old.report(&sample(), &new);
    assert_eq!(report[1]["before"]["samples"], 0);
    assert_eq!(report[1]["after"]["flags"], 1);
}

#[test]
fn two_shot_rehearsal_is_replayable_and_keeps_the_locked_camera() {
    let dir = std::env::temp_dir().join(format!("underpaint-sequence-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("original.scene.json");
    let original = sample();
    fs::write(&source, to_json(&original).unwrap()).unwrap();
    let make = |id: &str| {
        let mut out = vec![];
        let folder = dir.join(id);
        let _ = run(source.to_str().unwrap(), &folder, &["--guide", "jointed"], &mut out).unwrap();
        let scene = from_json(&fs::read(folder.join("candidate.scene.json")).unwrap()).unwrap();
        let report: Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(report["frames"], 72);
        assert_eq!(report["timeline"][1]["first_frame"], 36);
        assert!(report["search"]["performances"].as_u64().unwrap() >= 2);
        assert_eq!(scene.shots[0], original.shots[0]);
        assert_eq!(scene.cast, original.cast);
        assert_eq!(scene.shots[1].from.to_bits(), original.shots[1].from.to_bits());
        let before = measure(&Stage::new(&guided(&original)), true).unwrap();
        let next = measure(&Stage::new(&guided(&scene)), true).unwrap();
        let bytes = serde_json::to_vec(&before.report(&scene, &next)).unwrap();
        assert_eq!(report["metrics"], serde_json::from_slice::<Value>(&bytes).unwrap());
        out
    };
    assert_eq!(make("a"), make("b"));
    run(source.to_str().unwrap(), &dir.join("a"), &[], &mut vec![]).unwrap_err();
    assert_eq!(original, from_json(&fs::read(&source).unwrap()).unwrap());
    fs::remove_dir_all(dir).unwrap();
}
