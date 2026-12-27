use block_in_schema::{Action, FilmLanguage, Scene, Size, Variation, from_json};
use serde_json::json;

use crate::suggest;

fn portraits() -> Scene {
    from_json(
        br#"{
        "version":1, "id":"lineup", "fps":24,
        "cast":[
            {"id":"ada","height":1.70,"at":[-8,0],"facing":0},
            {"id":"bo","height":1.70,"at":[0,0],"facing":0},
            {"id":"cam","height":1.70,"at":[8,0],"facing":0,"actions":[
                {"kind":"act","does":"tries to hold a smile","start":2.2,"end":4.8}
            ]}
        ],
        "shots":[
            {"id":"a","of":"ada","size":"full","lens":40,"from":0,"seconds":1,"story":"Ada nods"},
            {"id":"b","of":"bo","size":"full","lens":40,"from":1,"seconds":1,"story":"Bo nods"},
            {"id":"c","of":"cam","size":"full","lens":40,"from":2,"seconds":3}
        ]
    }"#,
    )
    .unwrap()
}

fn return_view() -> Scene {
    from_json(
        br#"{
        "version":1, "id":"fitting", "fps":24,
        "cast":[
            {"id":"ada","height":1.70,"at":[0,0],"facing":0,"outfits":[
                {"look":"blue coat","start":2.2,"end":3.6}
            ]}
        ],
        "props":[{"id":"watch","at":[8,0],"lift":1.2,"size":[0.4,0.1,0.4]}],
        "shots":[
            {"id":"plain","of":"ada","size":"full","lens":40,"from":0,"seconds":2,"story":"Ada turns up her collar"},
            {"id":"ticks","of":"watch","size":"close","lens":40,"from":2,"seconds":2},
            {"id":"ready","of":"ada","size":"wide","lens":32,"from":4,"seconds":2,"story":"Ada lowers her hands"}
        ]
    }"#,
    )
    .unwrap()
}

#[test]
fn exploration_can_offer_two_independent_edits_but_never_a_recipe_for_the_whole_sequence() {
    let mut scene = portraits();
    let mut later = return_view();
    later.props[0].at = [16.0, 0.0];
    scene.props = later.props;
    scene.cast[0].outfits = later.cast.remove(0).outfits;
    for mut shot in later.shots.into_iter().skip(1) {
        shot.from += 3.0;
        scene.shots.push(shot);
    }
    let quick = suggest(&scene, None, false);
    let deep = suggest(&scene, None, true);
    assert_eq!(quick.alternatives.len(), 1);
    assert_eq!(deep.alternatives.len(), 2, "{:?}", deep.skipped);
    assert_eq!(quick.alternatives[0].scene, deep.alternatives[0].scene);
    assert_eq!(deep.alternatives[0].id, "visual-callback");
    assert_eq!(deep.alternatives[1].id, "shot-variety");
    for option in deep.alternatives {
        assert_eq!(scene.shots.iter().zip(&option.scene.shots).filter(|(a, b)| a != b).count(), 1);
    }
    scene.shots[4].from = 4.0;
    assert!(suggest(&scene, None, true).alternatives.is_empty());
}

#[test]
fn a_longer_silent_performance_can_break_a_run_of_similar_singles() {
    let scene = portraits();
    let report = suggest(&scene, None, false);
    assert_eq!(report.alternatives.len(), 1, "{:?}", report.skipped);
    let note = &report.advice[0];
    assert_eq!(note.code, "shot-variety");
    assert_eq!(note.subject.as_deref(), Some("cam"));
    let option = &report.alternatives[0];
    let mut changed = scene.clone();
    changed.shots[2].size = Size::Medium;
    assert_eq!(option.scene, changed);
    let heights = |name: &str| option.evidence[name]["heightShare"].as_f64().unwrap();
    assert!(heights("candidate") > heights("original") * 1.3);
    assert!(suggest(&changed, None, true).advice.is_empty());
    assert_eq!(json!(report), json!(suggest(&scene, None, false)));
}

#[test]
fn matching_cadence_dialogue_and_deliberate_repetition_need_no_variety_note() {
    let mut regular = portraits();
    regular.shots[2].seconds = 1.0;
    if let Action::Act { end, .. } = &mut regular.cast[2].actions[0] {
        *end = 2.95;
    }
    let mut dialogue = portraits();
    dialogue.cast[0].actions = serde_json::from_value(json!([
        {"kind":"say","line":"Yes.","to":"bo","start":0.1,"end":0.85}
    ]))
    .unwrap();
    let mut repeat = portraits();
    repeat.film_language.get_or_insert_with(FilmLanguage::default).preferences.variation = Some(Variation::Repeat);
    let mut varied = portraits();
    varied.shots[0].size = Size::Medium;
    for scene in [regular, dialogue, repeat, varied] {
        assert!(suggest(&scene, None, true).advice.iter().all(|a| a.code != "shot-variety"));
    }
}

#[test]
fn a_changed_subject_can_return_to_an_earlier_composition() {
    let scene = return_view();
    let report = suggest(&scene, None, false);
    assert_eq!(report.alternatives.len(), 1, "{:?}", report.skipped);
    let note = &report.advice[0];
    assert_eq!(note.code, "visual-callback");
    assert_eq!(note.evidence["referenceShot"], "plain");
    let mut matched = scene;
    matched.shots[2].size = Size::Full;
    matched.shots[2].lens = 40.0;
    assert_eq!(report.alternatives[0].scene, matched);
    let height = |key: &str| note.evidence[key]["heightShare"].as_f64().unwrap();
    assert!((height("candidate") - height("reference")).abs() < (height("original") - height("reference")).abs());
    assert!(suggest(&matched, None, true).advice.is_empty());
}

#[test]
fn a_return_alone_or_an_explicit_contrast_does_not_invite_a_callback() {
    let mut ordinary = return_view();
    ordinary.cast[0].outfits.clear();
    let mut future = return_view();
    future.cast[0].outfits[0].end = 5.0;
    let mut unchanged = return_view();
    unchanged.cast[0].look = Some("blue coat".to_owned());
    let mut varied = return_view();
    varied.film_language.get_or_insert_with(FilmLanguage::default).preferences.variation = Some(Variation::Vary);
    for scene in [ordinary, future, unchanged, varied] {
        assert!(suggest(&scene, None, true).advice.iter().all(|a| a.code != "visual-callback"));
    }
}

#[test]
fn a_matching_insert_can_show_the_difference_in_a_prop() {
    let scene = from_json(br#"{
        "version":1, "id":"photograph", "fps":24,
        "cast":[{"id":"ada","height":1.70,"at":[-0.48,0],"facing":0,"actions":[
            {"kind":"change","prop":"picture","does":"tears away one corner","look":"a missing corner","start":2.2,"end":3.6}
        ]}],
        "props":[{"id":"picture","at":[0,0.25],"lift":1.2,"size":[0.09,0.01,0.12]}],
        "shots":[
            {"id":"whole","of":"picture","size":"close","lens":70,"from":0,"seconds":2},
            {"id":"rip","of":"ada","size":"full","lens":40,"from":2,"seconds":2},
            {"id":"torn","of":"picture","size":"medium","lens":70,"from":4,"seconds":2}
        ]
    }"#).unwrap();
    let report = suggest(&scene, None, false);
    assert_eq!(report.alternatives.len(), 1, "{:?}", report.skipped);
    assert_eq!(report.advice[0].code, "visual-callback");
    assert_eq!(report.advice[0].evidence["change"], "prop change");
    assert_eq!(report.alternatives[0].scene.shots[2].size, Size::Close);
}

#[test]
fn an_intervening_change_in_the_setting_can_motivate_a_wider_reference() {
    let mut scene = return_view();
    scene.cast[0].outfits.clear();
    scene.scenery = serde_json::from_value(json!([
        {"look":"a bare fitting room","start":0,"end":0},
        {"look":"a hall of mirrors","image":"mirrors.png","start":2.2,"end":3.6}
    ]))
    .unwrap();
    scene.shots[0].size = Size::Wide;
    scene.shots[2].size = Size::Medium;
    let report = suggest(&scene, None, false);
    assert_eq!(report.alternatives.len(), 1, "{:?}", report.skipped);
    assert_eq!(report.advice[0].code, "visual-callback");
    assert_eq!(report.advice[0].evidence["change"], "change of setting");
    assert_eq!(report.alternatives[0].scene.shots[2].size, Size::Wide);
}
