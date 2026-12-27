use std::fs;
use std::process::ExitCode;

use serde_json::Value;

use crate::{next, script};

fn pass(source: &str, options: &[&str], status: u8) -> Value {
    let mut out = Vec::new();
    let code = super::run(source, options, &mut out).unwrap();
    assert_eq!(code, ExitCode::from(status), "{}", String::from_utf8_lossy(&out));
    let result: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(result["status"], status);
    result
}

#[test]
fn unannotated_json_and_structured_failures() {
    let scene = "../../../examples/letter.scene.json";
    let plain = pass(scene, &["--types", "required", "--json"], 0);
    assert_eq!(plain["types"], "notApplicable");
    assert_eq!(plain["advice"], serde_json::json!([]));
    pass(scene, &["--beat", "missing", "--json"], 2);
    pass(scene, &["--preview", "out", "--json"], 2);
    pass(&format!("{scene}@0-1"), &["--json"], 2);
    pass("missing.scene.json", &["--json"], 2);
}

#[test]
fn refresh_respects_local_helpers_and_settings() {
    let dir = std::env::temp_dir().join(format!("underpaint-init-{}", std::process::id()));
    let folder = dir.to_str().unwrap();
    script::init(folder, false, &mut Vec::new()).unwrap();
    for name in ["scene.ts", "camera.ts", "tsconfig.json"] {
        fs::write(dir.join(name), "mine").unwrap();
    }
    script::init(folder, true, &mut Vec::new()).unwrap();
    let updates = fs::read_dir(dir.join("sdk/updates")).unwrap().map(|item| item.unwrap().path()).collect::<Vec<_>>();
    assert_eq!(updates.len(), 1);
    assert_eq!(
        fs::read_to_string(&updates[0]).unwrap(),
        block_in_script::LIBRARY.into_iter().find(|(file, _)| *file == "camera.ts").unwrap().1
    );
    for name in ["scene.ts", "camera.ts", "tsconfig.json"] {
        assert_eq!(fs::read_to_string(dir.join(name)).unwrap(), "mine");
    }
    let mut page = Vec::new();
    assert_eq!(script::sdk(&["camera"], &mut page).unwrap(), ExitCode::SUCCESS);
    assert_eq!(fs::read(dir.join("sdk/camera.md")).unwrap(), page);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn malformed_interval_and_recovery() {
    let dir = std::env::temp_dir().join(format!("underpaint-beat-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("one.scene.json");
    let source = file.to_str().unwrap();
    let mut scene = crate::read("../../../examples/letter.scene.json").unwrap();
    scene.film_language = Some(serde_json::from_str(r#"{"beats":[{"id":"turn","from":1,"until":0}]}"#).unwrap());
    fs::write(&file, block_in_schema::to_json(&scene).unwrap()).unwrap();
    let bad = pass(source, &["--json"], 1);
    assert!(bad["diagnostics"].as_array().unwrap().iter().any(|d| d["code"] == "invalid-beat"));
    let deps = std::collections::BTreeSet::new();
    let before = super::Revision::read(source, &deps);
    scene.film_language.as_mut().unwrap().beats[0].until = 2.0;
    fs::write(&file, block_in_schema::to_json(&scene).unwrap()).unwrap();
    assert!(before.stale(&super::Revision::read(source, &deps)));
    pass(source, &["--json"], 0);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn pending_plan_hides_payments_in_other_scenes_without_a_plugin() {
    let dir = std::env::temp_dir().join(format!("underpaint-phases-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let mut scene = crate::read("../../../examples/letter.scene.json").unwrap();
    for id in ["one", "two"] {
        scene.id = id.to_owned();
        fs::write(dir.join(format!("{id}.scene.json")), block_in_schema::to_json(&scene).unwrap()).unwrap();
    }
    let agreed = dir.join("two.scene.json");
    next::agree(&scene, agreed.to_str().unwrap(), "yes", &mut Vec::new()).unwrap();
    assert!(next::next(&scene, agreed.to_str().unwrap(), None).unwrap()[0].pays);
    let mut out = Vec::new();
    next::tell(dir.to_str().unwrap(), &next::Options::read(&["--json"]).unwrap(), &mut out).unwrap();
    let steps: Vec<Value> = serde_json::from_slice(&out).unwrap();
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0]["phase"], "planning");
    assert_eq!(steps[0]["action"], "review-plan");
    assert_eq!(steps[0]["pays"], false);
    assert!(steps[0]["run"][0].as_str().unwrap().starts_with("underpaint suggest"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn every_optional_hint_has_a_shipped_guide() {
    use next::Action;
    let dir = std::path::Path::new("../../../plugins/underpaint/skills");
    let count =
        fs::read_dir(dir).unwrap().filter(|file| file.as_ref().unwrap().path().join("SKILL.md").is_file()).count();
    assert_eq!(count, 3);
    for action in [
        Action::Write,
        Action::Check,
        Action::ReviewPlan,
        Action::Library,
        Action::Prepare,
        Action::Paint,
        Action::Take,
    ] {
        let step = next::Step::new("test", "", action, "", Vec::new());
        assert!(dir.join(step.skill).join("SKILL.md").is_file());
    }
}

#[test]
fn json_watch_tracks_movie_and_guide_and_ignores_reports() {
    let dir = std::env::temp_dir().join(format!("underpaint-watch-inputs-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let entry = dir.join("scene.scene.json");
    let read = || super::Revision::read(entry.to_str().unwrap(), &std::collections::BTreeSet::new()).fingerprint();
    let original = read();
    fs::write(dir.join("report.json"), "[]").unwrap();
    assert_eq!(original, read());
    fs::write(dir.join("movie.json"), "{}").unwrap();
    let movie = read();
    assert_ne!(original, movie);
    fs::write(dir.join("guide.json"), "{}").unwrap();
    assert_ne!(movie, read());
    fs::remove_dir_all(dir).unwrap();
}
