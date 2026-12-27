use block_in_schema::{Action, Attention, FilmLanguage, Scene, Side, from_json};

use crate::suggest;

fn conversation() -> Scene {
    from_json(
        br#"{
        "version":1,"id":"conversation","fps":24,
        "cast":[
            {"id":"ada","height":1.7,"at":[0,0],"facing":0,"actions":[
                {"kind":"look","at":"ben","start":0,"how":"eyes narrow"}]},
            {"id":"ben","height":1.7,"at":[0,3],"facing":180,"actions":[
                {"kind":"look","at":"ada","start":0},
                {"kind":"act","start":2.2,"end":3.7,"does":"bites his lip"}]}
        ],
        "shots":[
            {"id":"question","of":"ada","from":0,"seconds":2,"size":"medium close","lens":40,"side":"front right"},
            {"id":"answer","of":"ben","from":2,"seconds":2,"size":"medium close","lens":40,"side":"front right"}
        ]
    }"#,
    )
    .unwrap()
}

#[test]
fn projected_looks_across_a_cut_can_meet_without_turning_an_actor() {
    let scene = conversation();
    let report = suggest(&scene, None, false);
    assert_eq!(report.alternatives.len(), 1, "{report:?}");
    let next = &report.alternatives[0].scene;
    assert_eq!(report.advice[0].code, "eyeline-match");
    assert_eq!(next.shots[1].side, Side::FrontLeft);
    assert_eq!(next.cast, scene.cast);
    assert!(suggest(next, None, false).advice.is_empty());
    let mut separate = scene;
    separate.cast[1].actions.remove(0);
    assert!(suggest(&separate, None, false).advice.is_empty());
    separate.shots[1].toward = Some("ada".to_owned());
    separate.cast[1].facing = 125.0;
    assert!(suggest(&separate, None, false).advice.is_empty());
}

#[test]
fn leave_the_angle_alone_when_it_already_matches_the_next_cut() {
    let mut scene = conversation();
    let mut last = scene.shots[0].clone();
    last.id = "answer-back".to_owned();
    last.from = 4.0;
    last.side = Side::FrontLeft;
    scene.shots.push(last);
    assert!(suggest(&scene, None, false).advice.iter().all(|n| n.code != "eyeline-match"));
}

fn detail() -> Scene {
    from_json(
        br#"{
        "version":1,"id":"watch","fps":24,
        "cast":[{"id":"ada","height":1.7,"at":[0,0],"facing":0,"actions":[
            {"kind":"look","at":"clock","start":1.7},
            {"kind":"act","does":"stops folding her coat","start":1.9,"end":2.9}
        ]}],
        "props":[{"id":"clock","at":[0.19,1.1],"size":[0.12,0.06,0.14],"lift":1.23,"look":"brass clock"}],
        "shots":[
            {"id":"wait","of":"ada","from":0,"seconds":3,"size":"medium","lens":35},
            {"id":"time","of":"clock","from":3,"seconds":1.2,"size":"close","lens":40}
        ]
    }"#,
    )
    .unwrap()
}

#[test]
fn save_the_first_clear_glimpse_for_a_motivated_insert() {
    let scene = detail();
    let report = suggest(&scene, None, false);
    assert_eq!(report.alternatives.len(), 1, "{report:?}");
    assert_eq!(report.advice[0].code, "reveal-glimpse");
    let next = &report.alternatives[0].scene;
    assert_eq!(next.shots[1], scene.shots[1]);
    assert!(suggest(next, None, false).advice.is_empty());
    let mut known = scene;
    let mut opening = known.shots[1].clone();
    opening.id = "opening".to_owned();
    opening.from = 0.0;
    opening.seconds = 0.8;
    known.shots[0].from = 0.8;
    known.shots[0].seconds = 2.2;
    known.shots.insert(0, opening);
    assert!(suggest(&known, None, false).advice.is_empty());
}

#[test]
fn connect_a_sustained_look_to_its_object_unless_it_is_withheld() {
    let mut scene = detail();
    scene.shots.truncate(1);
    scene.shots[0].side = Side::FrontLeft;
    let report = suggest(&scene, None, false);
    assert_eq!(report.alternatives.len(), 1, "{report:?}");
    assert_eq!(report.advice[0].code, "eyeline-target");
    assert!(suggest(&report.alternatives[0].scene, None, false).advice.is_empty());
    let mut language = FilmLanguage::default();
    language.preferences.attention = Some(Attention::Withhold);
    scene.film_language = Some(language);
    assert!(suggest(&scene, None, true).advice.is_empty());
    scene.film_language = None;
    if let Action::Look { end, .. } = &mut scene.cast[0].actions[0] {
        *end = Some(2.0);
    }
    assert!(suggest(&scene, None, false).advice.is_empty());
}
