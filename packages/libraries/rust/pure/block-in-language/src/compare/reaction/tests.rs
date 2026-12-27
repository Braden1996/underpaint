use block_in_schema::{Action, Attention, FilmLanguage, Rhythm, Scene, Viewpoint, from_json};
use serde_json::json;

use crate::{reaction_split, suggest};

fn table() -> Scene {
    from_json(
        br#"{
        "version":1, "id":"wait", "fps":24,
        "cast":[
            {"id":"speaker","height":1.7,"at":[1,2],"facing":210,
             "actions":[{"kind":"say","line":"It arrived.","to":"listener","start":0.4,"end":2}]},
            {"id":"listener","height":1.7,"at":[0,0],"facing":27,
             "actions":[{"kind":"act","does":"stops smiling","start":2.2,"end":3.9}]}
        ],
        "shots":[{"id":"both","of":"speaker","size":"full","lens":35,"from":0,"seconds":4,
            "rig":{"base":{"kind":"group","targets":["listener"]}}}],
        "guide":[{"shot":"both","shape":"blob","blur":0}]
    }"#,
    )
    .unwrap()
}

#[test]
fn a_listener_can_get_a_close_up_without_a_look_or_a_marked_beat() {
    let scene = table();
    let report = suggest(&scene, None, false);
    assert_eq!(report.alternatives.len(), 1, "{report:?}");
    let option = &report.alternatives[0];
    let after = &option.scene;
    assert_eq!(report.advice[0].evidence["trigger"], "listener");
    assert_eq!(after.shots[1].of, "listener");
    assert_eq!(after.shots[1].toward.as_deref(), Some("speaker"));
    assert_eq!(after.shots[1].from.to_bits(), 2.0_f32.to_bits());
    assert_eq!(option.operation["appendGuide"], json!(&after.guide[1..]));
    assert_eq!(option.operation["after"], json!(after.shots));
    assert_eq!(reaction_split(&scene, after), Some(0));
    assert!(suggest(after, None, false).advice.is_empty());
    assert_eq!(json!(report), json!(suggest(&scene, None, false)));
    let mut changed = after.clone();
    changed.shots[0].lens = 18.0;
    assert_eq!(reaction_split(&scene, &changed), None);
    let mut changed = after.clone();
    changed.cast[0].actions.clear();
    assert_eq!(reaction_split(&scene, &changed), None);
}

#[test]
fn keep_the_event_in_the_shared_shot_and_cut_when_someone_answers_it() {
    let mut scene = table();
    scene.cast[0].actions = vec![Action::Act { does: "leans forward".to_owned(), start: 0.2, end: 1.2 }];
    scene.causes = serde_json::from_value(json!([{"id":"alert","at":2,"of":"speaker",
        "does":"The radio on the speaker's belt crackles", "answers":["listener"]}]))
    .unwrap();
    let report = suggest(&scene, None, false);
    assert_eq!(report.alternatives.len(), 1, "{report:?}");
    assert_eq!(report.advice[0].evidence["trigger"], "event");
    let close = &report.alternatives[0].scene.shots[1];
    assert_eq!(close.from.to_bits(), 2.2_f32.to_bits());
    scene.causes[0].answers.clear();
    assert!(suggest(&scene, None, false).advice.is_empty());
}

#[test]
fn a_shared_view_a_hold_or_a_deliberately_withheld_face_is_a_choice() {
    for index in 0..3 {
        let mut scene = table();
        let mut language = FilmLanguage::default();
        match index {
            0 => language.preferences.viewpoint = Some(Viewpoint::Shared),
            1 => language.preferences.rhythm = Some(Rhythm::Hold),
            _ => language.preferences.attention = Some(Attention::Withhold),
        }
        scene.film_language = Some(language);
        assert!(suggest(&scene, None, true).alternatives.is_empty());
    }
}

#[test]
fn no_guess_from_prose_a_brief_glance_or_competing_action() {
    let mut scene = table();
    scene.cast[0].actions.clear();
    let original = scene.clone();
    assert!(suggest(&scene, None, false).advice.is_empty());
    let look = |end| Action::Look { at: "speaker".to_owned(), start: 2.0, end, how: None };
    scene.cast[1].actions.push(look(Some(2.3)));
    assert!(suggest(&scene, None, false).advice.is_empty());
    scene = original;
    scene.cast[1].actions.push(look(None));
    assert_eq!(suggest(&scene, None, false).advice[0].evidence["trigger"], "look");
    scene.cast[0].actions.push(Action::Act { does: "shakes their head".to_owned(), start: 2.3, end: 3.9 });
    assert!(suggest(&scene, None, false).advice.is_empty());
    scene.cast[0].actions.clear();
    scene.cast[0].actions.push(Action::Turn { to: 90.0, start: 2.6, how: None });
    assert!(suggest(&scene, None, false).advice.is_empty());
}
