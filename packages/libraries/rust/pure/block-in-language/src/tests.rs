use block_in_schema::{
    Attention, CameraBase, CameraCue, CameraEase, CameraMotion, CameraRig, Expect, Genre, Move, Operator, Purpose,
    Rhythm, Scene, Variation, Viewpoint, from_json,
};
use serde_json::json;

use crate::{catalogue, suggest, validate};

fn scene() -> Scene {
    from_json(br#"{"version":1,"id":"station","fps":24,
        "cast":[{"id":"nora","height":1.7,"at":[0,0],"facing":0,
           "actions":[{"kind":"act","does":"pauses, looks down at the ticket and breathes out","start":0,"end":5}]},
            {"id":"porter","height":1.7,"at":[4,0],"facing":0}],
        "props":[{"id":"ticket","at":[4,3],"size":[0.1,0.1,0.2]}],
        "shots":[{"id":"wait","from":0,"seconds":2,"of":"nora","size":"medium close","lens":55,"operator":"locked"},
            {"id":"insert","from":2,"seconds":1,"of":"ticket","size":"close","lens":55,"operator":"locked"},
            {"id":"reply","from":3,"seconds":2,"of":"nora","size":"medium close","lens":55,"operator":"locked"}],
        "expect":[{"kind":"showsFace","shot":"reply","who":"nora"}],
        "filmLanguage":{"beats":[{"id":"news","from":1,"until":4,"subject":"nora","attention":"face","purpose":"reaction","rhythm":"hold"}]}}"#).unwrap()
}
fn mark(scene: &mut Scene) -> &mut block_in_schema::Beat {
    &mut scene.film_language.as_mut().unwrap().beats[0]
}
fn codes(s: &Scene) -> Vec<&'static str> {
    suggest(s, None, false).advice.iter().map(|a| a.code).collect()
}

pub(super) fn held() -> Scene {
    let mut s = scene();
    s.shots.truncate(1);
    s.shots[0].seconds = 5.0;
    s.expect.clear();
    s
}

#[test]
fn two_cuts_are_one_interruption_and_neither_edge_counts() {
    let mut s = scene();
    let report = suggest(&s, None, false);
    assert_eq!(codes(&s), ["reaction-interrupted"]);
    assert_eq!(report.advice[0].evidence["cuts"], json!([2.0, 3.0]));
    assert!(report.advice[0].reason.contains("ticket"));
    let b = mark(&mut s);
    b.from = 2.0;
    b.until = 3.0;
    b.preferences.attention = None;
    assert_eq!(codes(&s), Vec::<&str>::new());
    let mut s = scene();
    mark(&mut s).preferences.rhythm = Some(Rhythm::Fragment);
    assert_eq!(codes(&s), Vec::<&str>::new());
    s.film_language = None;
    assert!(suggest(&s, None, true).observations.is_empty());
    assert_eq!(codes(&held()), Vec::<&str>::new());
}

#[test]
fn retain_the_promise_and_original_performance_on_a_recut() {
    let mut s = scene();
    mark(&mut s).preferences.genre = Some(Genre::Action);
    let original = s.clone();
    let report = suggest(&s, Some("news"), true);
    assert!(!report.alternatives.is_empty(), "{:?}", report.skipped);
    let candidate = &report.alternatives[0];
    assert_eq!(candidate.scene.shots.len(), 1, "{} {:?}", candidate.id, report.skipped);
    assert_eq!(candidate.scene.shots[0].id, "reply");
    assert_eq!(candidate.scene.expect, s.expect);
    assert_eq!(candidate.scene.cast, s.cast);
    assert_eq!(candidate.scene.shots[0].seconds, 5.0);
    assert_eq!(s, original);
    assert_eq!(serde_json::to_value(&report).unwrap(), serde_json::to_value(suggest(&s, None, true)).unwrap());
    assert_eq!(codes(&candidate.scene), Vec::<&str>::new());
}

#[test]
fn an_insert_with_a_promise_or_a_plate_stays_in_place() {
    for flag in 0..3 {
        let mut s = scene();
        match flag {
            0 => s.shots[1].image = Some("ticket.png".to_owned()),
            1 => s.shots[1].story = Some("The name is different.".to_owned()),
            _ => s.expect.push(Expect::Sees { shot: "insert".to_owned(), what: "ticket".to_owned(), least: 0.6 }),
        }
        let r = suggest(&s, None, true);
        assert!(r.alternatives.iter().all(|a| a.scene.shots.len() == 3));
        assert!(r.skipped.iter().any(|why| why.contains("insert")));
    }
}

#[test]
fn a_reel_is_not_a_fast_edit() {
    let mut s = scene();
    s.shots[1].from = 1.0;
    let report = suggest(&s, None, true);
    assert!(report.advice.is_empty() && report.alternatives.is_empty());
    assert!(report.skipped[0].contains("Repeated"));
}

#[test]
fn conflicting_requests_do_not_depend_on_list_order() {
    let mut s = scene();
    let mut other = mark(&mut s).clone();
    other.id = "split".to_owned();
    other.preferences.rhythm = Some(Rhythm::Fragment);
    s.film_language.as_mut().unwrap().beats.push(other);
    assert_eq!(codes(&s), ["overlapping-intent"]);
    let report = suggest(&s, None, true);
    s.film_language.as_mut().unwrap().beats.reverse();
    assert_eq!(serde_json::to_value(report).unwrap(), serde_json::to_value(suggest(&s, None, true)).unwrap());
}

#[test]
fn a_full_orbit_counts_as_travel() {
    let mut s = held();
    let b = mark(&mut s);
    b.from = 0.0;
    b.until = 5.0;
    b.preferences.motion = Some(CameraMotion::Still);
    b.preferences.attention = None;
    s.shots[0].rig = Some(CameraRig {
        base: CameraBase::Subject,
        cues: vec![CameraCue::Orbit { degrees: 360.0, span: [0.0, 1.0], ease: CameraEase::Smooth }],
        clock: None,
    });
    let report = suggest(&s, None, true);
    let p = report.observations[0].projected.as_ref().unwrap();
    assert!(p.turn_degrees > 340.0 && p.travel_metres > 5.0);
    assert_eq!(codes(&s), ["moving-camera"]);
    assert!(report.alternatives.is_empty());
    s.shots[0].rig = None;
    assert_eq!(codes(&s), Vec::<&str>::new());
}

#[test]
fn only_explicit_intent_can_make_a_reveal_early() {
    let mut s = held();
    let b = mark(&mut s);
    b.purpose = Some(Purpose::Reveal);
    b.preferences.attention = Some(Attention::Withhold);
    assert_eq!(codes(&s), ["early-reveal"]);
    mark(&mut s).subject = Some("ticket".to_owned());
    assert_eq!(codes(&s), Vec::<&str>::new());
}

#[test]
fn absent_listener_and_offscreen_action() {
    let mut s = held();
    let b = mark(&mut s);
    b.listener = Some("porter".to_owned());
    b.preferences.viewpoint = Some(Viewpoint::Shared);
    assert_eq!(codes(&s), ["lost-listener"]);
    let b = mark(&mut s);
    b.listener = None;
    b.preferences.viewpoint = None;
    b.subject = Some("porter".to_owned());
    b.preferences.attention = Some(Attention::Action);
    b.purpose = Some(Purpose::Pursuit);
    assert_eq!(codes(&s), ["obscured-action"]);
    s.shots[0].of = "porter".to_owned();
    assert_eq!(codes(&s), Vec::<&str>::new());
}

#[test]
fn explicit_motif_suppresses_variation() {
    let mut s = held();
    let mut next = mark(&mut s).clone();
    next.id = "again".to_owned();
    next.from = 3.0;
    next.until = 5.0;
    next.preferences.variation = Some(Variation::Vary);
    mark(&mut s).until = 3.0;
    s.film_language.as_mut().unwrap().beats.push(next);
    s.shots[0].operator = Operator::Dolly;
    s.shots[0].moves = vec![Move::ZoomIn];
    s.shots[0].seconds = 3.0;
    let mut second = s.shots[0].clone();
    second.id = "tight".to_owned();
    second.from = 3.0;
    second.seconds = 3.0;
    s.shots.push(second);
    assert_eq!(codes(&s), ["repeated-emphasis"]);
    s.film_language.as_mut().unwrap().beats[1].preferences.variation = Some(Variation::Repeat);
    assert_eq!(codes(&s), Vec::<&str>::new());
}

#[test]
fn malformed_inputs_have_specific_diagnostics() {
    let mut s = held();
    let mut b = mark(&mut s).clone();
    b.from = b.until;
    b.subject = Some("absent".to_owned());
    b.listener = Some("ticket".to_owned());
    b.preferences.styles =
        Some(vec![block_in_schema::Blend { name: block_in_schema::Profile::Classical, weight: Some(0.0) }]);
    s.film_language.as_mut().unwrap().beats.push(b);
    assert_eq!(
        validate(&s).iter().map(|p| p.code).collect::<Vec<_>>(),
        ["invalid-beat-id", "invalid-beat-time", "unknown-subject", "invalid-listener", "empty-blend"]
    );
    assert!(validate(&scene()).is_empty());
    let mut invalid = held();
    let mut preferences = mark(&mut invalid).preferences.clone();
    let item = block_in_schema::Blend { name: block_in_schema::Profile::Intimate, weight: Some(-1.0) };
    preferences.styles = Some(vec![item]);
    mark(&mut invalid).preferences = preferences;
    assert_eq!(validate(&invalid)[0].code, "invalid-weight");
}

#[test]
fn every_profile_offers_a_distinct_comparison() {
    let catalog = catalogue();
    let profiles = catalog["profiles"].as_array().unwrap();
    assert_eq!(profiles.len(), 24);
    let targets = profiles.iter().map(|item| item["targets"].to_string()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(targets.len(), profiles.len());
    assert!(profiles.iter().all(|p| p["counterexample"].is_string() && p["example"].is_string()));
}

#[test]
fn four_views_offer_each_smaller_subset_of_joins() {
    let mut s = scene();
    s.expect.clear();
    let mut last = s.shots[2].clone();
    s.shots[2].seconds = 1.0;
    last.id = "last".to_owned();
    last.from = 4.0;
    last.seconds = 1.0;
    s.shots.push(last);
    let b = mark(&mut s);
    b.until = 4.5;
    b.preferences.rhythm = Some(Rhythm::Settle);
    let brief = b.clone();
    let routes = crate::plans::generate(&s, &brief, true, &mut vec![]);
    let mut joins = routes
        .iter()
        .filter(|plan| plan.family == "hold")
        .map(|plan| plan.scene.shots.iter().skip(1).map(|shot| shot.from).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    joins.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(joins, [vec![], vec![2.0], vec![2.0, 3.0], vec![2.0, 4.0], vec![3.0], vec![3.0, 4.0], vec![4.0]]);
}

#[test]
fn a_settling_beat_can_accelerate_by_choice() {
    let mut s = scene();
    let b = mark(&mut s);
    b.from = 0.0;
    b.until = 4.0;
    b.purpose = Some(Purpose::Settling);
    b.preferences.attention = None;
    b.preferences.rhythm = Some(Rhythm::Settle);
    s.shots[1].of = "nora".to_owned();
    s.shots[1].moves = vec![Move::OrbitRight];
    assert_eq!(codes(&s), ["escalating-pace"]);
    mark(&mut s).preferences.motion = Some(CameraMotion::Surge);
    assert_eq!(codes(&s), Vec::<&str>::new());
    mark(&mut s).preferences.motion = None;
    s.shots[1].moves.clear();
    assert_eq!(codes(&s), Vec::<&str>::new());
}

#[test]
fn a_shared_response_must_actually_show_both_faces() {
    let mut s = held();
    s.cast[1].at = [-2.0, 0.0];
    let b = mark(&mut s);
    b.listener = Some("porter".to_owned());
    b.preferences.viewpoint = Some(Viewpoint::Shared);
    for genre in [Genre::Action, Genre::Drama] {
        mark(&mut s).preferences.genre = Some(genre);
        let r = suggest(&s, None, true);
        let names = r.alternatives.iter().map(|alt| &alt.id).collect::<Vec<_>>();
        assert_eq!(names.first().map(|name| name.as_str()), Some("shared"), "{:?}", r.skipped);
        let candidate = &r.alternatives[0].scene;
        let comparison = suggest(candidate, None, false);
        assert!(comparison.observations[0].projected.as_ref().unwrap().shared_share > 0.9);
        assert!(comparison.advice.is_empty());
    }
}

fn bell() -> Scene {
    from_json(
        br#"{"version":1,"id":"stage","fps":24,
        "cast":[{"id":"jo","height":1.7,"at":[0,0],"facing":0,"actions":[
            {"kind":"say","line":"She did?","start":0.5,"end":2.9},
            {"kind":"reach","at":"bell","hand":"left","start":0,"end":3}]}],
        "props":[{"id":"bell","at":[-0.32,0.4],"size":[0.02,0.02,0.02],"lift":1.56}],
        "shots":[{"id":"reply","of":"jo","size":"medium close","lens":35,"from":0,"seconds":3,"side":"front left"}]}"#,
    )
    .unwrap()
}

#[test]
fn a_different_gesture_finds_a_different_angle_without_a_beat() {
    let scene = bell();
    let report = suggest(&scene, None, false);
    assert_eq!(report.alternatives.len(), 1);
    let option = &report.alternatives[0];
    let mut expected = scene.clone();
    expected.shots[0].angle = block_in_schema::Angle::LowAngle;
    assert_eq!(option.scene, expected);
    assert_eq!(option.operation["kind"], "replaceShots");
    assert_eq!(option.operation["after"], json!(expected.shots));
    assert_eq!(option.operation["before"], json!(scene.shots));
    assert!(report.advice[0].attempt.contains("low angle"));
    assert_eq!(codes(&expected), Vec::<&str>::new());
    assert_eq!(serde_json::to_value(report).unwrap(), serde_json::to_value(suggest(&scene, None, false)).unwrap());
}

#[test]
fn a_plate_or_a_withheld_face_stops_the_repair() {
    let mut scene = bell();
    scene.shots[0].image = Some("booth.png".to_owned());
    let r = suggest(&scene, None, true);
    assert_eq!(r.advice[0].code, "speaker-obscured");
    assert!(r.alternatives.is_empty());
    assert!(r.skipped.iter().any(|s| s.contains("reply")));
    scene.shots[0].image = None;
    let mut language = held().film_language.unwrap();
    let beat = &mut language.beats[0];
    beat.subject = Some("jo".to_owned());
    beat.until = 2.9;
    scene.film_language = Some(language);
    let r = suggest(&scene, Some("news"), true);
    assert_eq!(r.advice.len(), 1);
    assert_eq!(r.alternatives[0].evidence["beat"], "news");
    mark(&mut scene).preferences.attention = Some(Attention::Withhold);
    let r = suggest(&scene, Some("news"), true);
    assert!(r.advice.iter().all(|n| n.code != "speaker-obscured"));
    assert!(r.alternatives.iter().all(|a| a.id != "clear-angle"));
}
