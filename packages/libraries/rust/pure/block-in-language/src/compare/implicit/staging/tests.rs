use block_in_schema::{Action, Hand, Scene, Side, Size, Spot, from_json};

use crate::{Alternative, suggest};

fn handover() -> Scene {
    from_json(
        br#"{"version":1,"id":"trade","fps":24,
        "cast":[{"id":"ada","at":[0,0],"height":1.7,"facing":0,"actions":[
            {"kind":"hold","prop":"key","hand":"right","start":0,"end":3},
            {"kind":"give","prop":"key","to":"bea","hand":"left","start":1.5,"how":"lets go late"}]},
            {"id":"bea","at":[0,0.9],"height":1.7,"facing":180}],
        "props":[{"id":"key","at":[0,0],"size":[0.14,0.08,0.12]}],
        "shots":[{"id":"trade","of":"ada","size":"close","side":"left","lens":35,
            "from":0,"seconds":3,"story":"The key changes hands."}]}"#,
    )
    .unwrap()
}

fn approach() -> Scene {
    from_json(
        br#"{"version":1,"id":"catch","fps":24,
        "cast":[{"id":"ada","at":[0,0],"height":1.7,"facing":0,"actions":[
            {"kind":"reach","at":"bea","spot":"wrist","hand":"right","start":2.4,"end":3.9,"how":"catches her wrist"}]},
            {"id":"bea","at":[0,3.5],"height":1.7,"facing":180,"actions":[
            {"kind":"walk","to":[0,0.85],"pace":"walk","start":0,"end":2,"how":"rushes closer"}]}],
        "shots":[{"id":"wait","of":"ada","size":"medium close","side":"right","lens":35,
            "from":0,"seconds":2,"story":"She holds her breath."},
            {"id":"stop","of":"ada","size":"full","side":"right","lens":35,
            "from":2,"seconds":2,"story":"She catches her wrist."}]}"#,
    )
    .unwrap()
}

fn alternative(scene: &Scene, code: &str) -> Alternative {
    let report = suggest(scene, None, false);
    assert!(report.advice.iter().any(|a| a.code == code), "{report:?}");
    assert_eq!(report.alternatives.len(), 1);
    let edit = report.alternatives.into_iter().next().unwrap();
    assert_eq!(edit.id, code);
    assert_eq!(edit.scene.cast, scene.cast);
    assert_eq!(edit.scene.props, scene.props);
    assert!(suggest(&edit.scene, None, false).advice.iter().all(|a| a.code != code));
    edit
}

#[test]
fn restore_both_palms_and_the_prop_at_the_actual_handover() {
    let scene = handover();
    let edit = alternative(&scene, "contact-coverage");
    let before = &edit.evidence["original"];
    assert_eq!(before["contact"], "handover");
    assert_eq!(before["prop"], "key");
    assert_eq!(before["inView"], false);
    assert_eq!(before["filmFrame"], 36);
    assert_eq!(edit.evidence["candidate"]["inView"], true);
    assert_eq!(edit.evidence["candidate"]["filmFrame"], 36);
}

#[test]
fn a_plain_hold_and_an_existing_two_shot_need_no_contact_advice() {
    let mut scene = handover();
    scene.shots[0].size = Size::Full;
    assert!(suggest(&scene, None, false).advice.is_empty());
    scene.cast[0].actions.pop();
    scene.shots[0].size = Size::Close;
    assert!(suggest(&scene, None, false).advice.is_empty());
}

#[test]
fn catch_the_wrist_on_the_first_active_frame() {
    let mut scene = approach();
    scene.shots[1].size = Size::Close;
    let edit = alternative(&scene, "contact-coverage");
    assert_eq!(edit.evidence["candidate"]["contact"], "wrist");
    assert_eq!(edit.evidence["candidate"]["filmFrame"], 58);
    assert_eq!(scene.shots[0], edit.scene.shots[0]);
}

#[test]
fn an_unarmed_strike_uses_the_striking_hand() {
    let mut scene = handover();
    scene.cast[0].actions = vec![Action::Strike {
        at: "bea".to_owned(),
        spot: Spot::Chest,
        hand: Hand::Right,
        start: 1.5,
        how: Some("slaps her vest".to_owned()),
    }];
    scene.props.clear();
    scene.cast[1].at = [0.0, 0.65];
    let edit = alternative(&scene, "contact-coverage");
    assert_eq!(edit.evidence["candidate"]["contact"], "strike");
    assert_eq!(edit.evidence["candidate"]["filmFrame"], 36);
}

#[test]
fn an_unmarked_impact_uses_the_nearest_film_frame() {
    let scene = from_json(
        br#"{"version":1,"id":"trap","fps":24,
        "causes":[{"id":"cut","at":0.4,"does":"The rope gives way"}],
        "props":[{"id":"weight","at":[0,0],"lift":2,"size":[0.4,0.4,0.4],"body":{"until":"cut","breaks":3}}],
        "shots":[{"id":"top","from":0,"seconds":2,"of":"weight","size":"extreme close","lens":35}]}"#,
    )
    .unwrap();
    let edit = alternative(&scene, "contact-coverage");
    assert_eq!(edit.evidence["candidate"]["contact"], "break");
    assert_eq!(edit.evidence["candidate"]["filmFrame"], 25);
    assert_eq!(edit.evidence["original"]["filmFrame"], edit.evidence["candidate"]["filmFrame"]);
}

#[test]
fn keep_screen_order_when_the_group_default_would_cross_the_line() {
    let mut scene = approach();
    for shot in &mut scene.shots {
        shot.side = Side::Left;
    }
    let edit = alternative(&scene, "establish-geography");
    assert_eq!(edit.scene.shots[0].size, Size::Wide);
    assert_eq!(edit.scene.shots[0].side, Side::Left);
}

#[test]
fn share_the_approach_and_keep_the_cut_to_the_catch() {
    let scene = approach();
    let edit = alternative(&scene, "establish-geography");
    assert_eq!(edit.evidence["original"]["together"], 0);
    assert_eq!(edit.evidence["candidate"]["together"], 4);
    assert_eq!(scene.shots[1], edit.scene.shots[1]);
    assert_eq!(edit.scene.shots[0].rig.as_ref().unwrap().partners(), ["bea"]);
}

#[test]
fn no_call_for_an_establishing_shot_on_every_walk_or_exchange() {
    let mut scene = approach();
    scene.cast[0].actions.clear();
    assert!(suggest(&scene, None, false).advice.iter().all(|a| a.code != "establish-geography"));
    let mut scene = approach();
    scene.cast[1].actions.retain(|a| !matches!(a, Action::Walk { .. }));
    scene.cast[1].at = [0.0, 0.85];
    assert!(suggest(&scene, None, false).advice.iter().all(|a| a.code != "establish-geography"));
}

#[test]
fn keep_a_cutaway_that_leaves_the_exchange_off_screen() {
    let mut scene = approach();
    let mut witness = scene.cast[0].clone();
    witness.id = "witness".to_owned();
    witness.actions.clear();
    witness.at = [5.0, 1.0];
    scene.cast.push(witness);
    scene.shots[1].of = "witness".to_owned();
    assert!(suggest(&scene, None, false).advice.iter().all(|a| a.code != "establish-geography"));
}

#[test]
fn keep_an_existing_shared_setup() {
    let mut scene = approach();
    scene.shots[0].size = Size::Wide;
    assert!(suggest(&scene, None, false).advice.iter().all(|a| a.code != "establish-geography"));
    let mut second = scene.shots[0].clone();
    second.id = "wait-alone".to_owned();
    second.size = Size::Close;
    second.from = 0.75;
    second.seconds -= second.from;
    scene.shots[0].seconds = second.from;
    scene.shots.insert(1, second);
    assert!(suggest(&scene, None, false).advice.iter().all(|a| a.code != "establish-geography"));
}
