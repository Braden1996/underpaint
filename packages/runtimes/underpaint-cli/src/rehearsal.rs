//! End-to-end tests of the offline guide tools, using an intentional crop and a concealed prop.
use std::fs;
use std::path::{Path, PathBuf};

use block_in_schema::{Scene, from_json, to_json};
use serde_json::Value;

fn scene() -> Scene {
    from_json(
        br#"{"version":1,"id":"lift","fps":6,"picture":[160,90],
      "props":[{"id":"case","at":[0,0],"size":[1,1,1]},
               {"id":"secret","at":[8,1],"size":[1,1,1]}],
      "shots":[{"id":"cut","of":"case","from":0,"seconds":0.77,"size":"full","lens":42,"operator":"locked",
        "path":[{"time":0,"eye":[0,-2,0.5],"at":[0,0,0.5],"lens":36},
                {"time":0.77,"eye":[0,-2,0.5],"at":[0,0,0.5],"lens":37}]},
        {"id":"again","of":"case","from":0,"seconds":0.5,"size":"wide","lens":20,"operator":"locked"}],
      "expect":[{"kind":"hides","shot":"cut","what":"secret"}]}"#,
    )
    .unwrap()
}

fn place(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("underpaint-{name}-{}", std::process::id()))
}

fn rows(at: &Path) -> Vec<Value> {
    fs::read_to_string(at.join("frames.jsonl")).unwrap().lines().map(|row| serde_json::from_str(row).unwrap()).collect()
}

#[test]
fn exact_planes_track_the_actual_edit_and_keep_original_frame_numbers() {
    let scene = scene();
    let root = place("raster");
    let folder = root.join("all");
    let args = ["--maps", "--width", "80", "--watch", "secret"];
    let run = |dest: &Path, words: &[&str]| crate::meter::run(&scene, dest, words, &mut Vec::new());
    let _ = run(&folder, &args).unwrap();
    run(&folder, &args).unwrap_err();
    let frames = rows(&folder);
    assert_eq!(frames.len(), 8);
    assert_eq!(frames[5]["scene_s"], 0.0);
    assert_eq!(frames[5]["film_s"], 5.0 / 6.0);
    let ids = fs::read(folder.join("owners.u32le")).unwrap();
    let depth = fs::read(folder.join("depth.f32le")).unwrap();
    assert_eq!(ids.len(), 80 * 45 * 4 * 8);
    assert_eq!(ids.len(), depth.len());
    let index = 4 * (80 * 22 + 40);
    assert_eq!(&ids[index..index + 4], &2_u32.to_le_bytes());
    let z = f32::from_le_bytes(depth[index..index + 4].try_into().unwrap());
    assert!((z - 1.5).abs() < 0.001);
    let a = &frames[0]["subjects"][0];
    assert_eq!(a["visible_fraction"], 1.0);
    assert_eq!(a["risks"][0], "cropped");
    assert!(frames[0]["subjects"][1]["visible_fraction"].is_null());
    let cut = root.join("cut");
    let _ = run(&cut, &["--shot", "again", "--width", "80"]).unwrap();
    let part = rows(&cut);
    assert_eq!(part[0]["row"], 0);
    assert_eq!(part[0]["frame"], 5);
    assert_eq!(part[0]["camera"], frames[5]["camera"]);
    assert!(!cut.join("depth.f32le").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn search_repairs_a_keyed_crop_without_changing_the_scene_or_its_other_camera() {
    let mut original = scene();
    // The keyed lens overrides the shot lens, so changing only the latter would achieve nothing.
    for key in &mut original.shots[0].path {
        key.eye[1] = -2.1;
    }
    let root = place("cameras");
    fs::create_dir(&root).unwrap();
    let source = root.join("input.scene.json");
    let input = to_json(&original).unwrap();
    fs::write(&source, &input).unwrap();
    let run = |name: &str| {
        let path = root.join(name);
        let mut report = Vec::new();
        let _ = crate::improve::run(source.to_str().unwrap(), &path, &[], &mut report).unwrap();
        let edited = crate::read(path.join("candidate.scene.json").to_str().unwrap()).unwrap();
        (serde_json::from_slice::<Value>(&report).unwrap(), edited)
    };
    let (report, mut edited) = run("search");
    assert_eq!(report["changed"], 1, "{report}");
    assert_eq!(report["shots"][0]["after"]["risks"], serde_json::json!([]));
    assert_eq!(report["shots"][1]["status"], "unchanged");
    assert_eq!(fs::read(&source).unwrap(), input);
    assert_eq!(run("repeat"), (report, edited.clone()));
    edited.shots[0] = original.shots[0].clone();
    assert_eq!(edited, original);
    original.shots[0].image = Some("plate.png".into());
    fs::write(&source, to_json(&original).unwrap()).unwrap();
    assert_eq!(run("plate").0["changed"], 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_listener_stays_visible_and_a_hidden_subject_stays_hidden() {
    let scene = from_json(
        br#"{"version":1,"id":"answer","fps":24,"picture":[320,180],
        "cast":[{"id":"speaker","at":[0,0],"height":1.8,"facing":180,
            "actions":[{"kind":"say","to":"friend","line":"Wait.","start":0,"end":1}]},
            {"id":"friend","at":[1,0],"height":1.8,"facing":180}],
        "props":[{"id":"surprise","at":[5,0],"size":[1,1,1]}],
        "shots":[{"id":"first","of":"speaker","from":0,"seconds":1,"size":"full","lens":32,"operator":"locked",
            "path":[{"time":0,"eye":[0,-4,1],"at":[0,0,1]},{"time":1,"eye":[0,-4,1],"at":[0,0,1]}]}],
        "expect":[{"kind":"hides","shot":"first","what":"surprise"}]}"#,
    )
    .unwrap();
    let stage = block_in_motion::Stage::new(&scene);
    let grid = crate::coverage::Grid::new(&scene, block_in_draw::Guide::Plain, 320, &[]).unwrap();
    let mut shot = scene.shots[0].clone();
    let before = grid.sample(&stage, &shot, 0.5).unwrap().subjects;
    assert!(before[1].visible_pixels > 0);
    assert_eq!(before[2].visible_pixels, 0);
    for key in &mut shot.path {
        key.at[0] = 5.0;
    }
    let after = grid.sample(&stage, &shot, 0.5).unwrap().subjects;
    assert!(!after[1].preserves(&before[1]));
    assert!(after[2].risks.contains(&crate::coverage::Risk::Revealed));
    assert!(!after[2].preserves(&before[2]));
}
