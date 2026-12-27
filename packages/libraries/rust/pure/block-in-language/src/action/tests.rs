use block_in_motion::{Kind, Stage};
use block_in_schema::{Attention, CameraBase, Rhythm, Scene, from_json};

use crate::{Report, suggest};

fn drop_scene() -> Scene {
    from_json(
        br#"{"version":1,"id":"trap","fps":24,
      "causes":[{"id":"cut","at":0.4,"does":"The rope gives way"}],
      "props":[{"id":"weight","at":[0,0],"lift":2,"size":[0.4,0.4,0.4],"body":{"until":"cut","breaks":3}}],
      "shots":[{"id":"top","from":0,"seconds":2,"of":"weight","size":"wide","lens":35,
         "rig":{"base":{"kind":"fixed","eye":[0,-6,1.1],"at":[0,0,1.1]}}}],
      "filmLanguage":{"beats":[{"id":"land","from":0.4,"until":1.7,"subject":"weight","attention":"action"}]}}"#,
    )
    .unwrap()
}

fn report(scene: &Scene) -> Report {
    suggest(scene, Some("land"), false)
}

#[test]
fn the_solver_supplies_the_impact_time_and_a_crop_can_hide_it() {
    let mut scene = drop_scene();
    let hit = Stage::new(&scene).impacts().into_iter().find(|h| h.kind == Kind::Break).unwrap();
    let wide = report(&scene);
    assert!(wide.advice.is_empty(), "{wide:?}");
    let observation = &wide.observations[0];
    assert!(observation.projected.as_ref().unwrap().subject_travel > 1.85);
    let contact = &observation.contacts[0];
    assert_eq!(contact.kind, "break");
    assert_eq!(contact.first_time.to_bits(), hit.start.to_bits());
    assert_eq!(contact.in_view, 1);
    let frame = f32::from(u16::try_from(contact.first_frame).unwrap());
    assert!((frame / 24.0 - hit.start).abs() <= 0.5 / 24.0);

    scene.shots[0].lens = 140.0;
    let cropped = report(&scene);
    assert_eq!(cropped.advice.len(), 1);
    assert_eq!(cropped.advice[0].code, "action-out-of-view");
    assert_eq!(cropped.observations[0].contacts[0].in_view, 0);
    assert!(cropped.advice[0].reason.contains(&format!("{:.3}", hit.start)));
    assert_eq!(serde_json::to_vec(&cropped).unwrap(), serde_json::to_vec(&report(&scene)).unwrap());

    // A different physical release moves the sample and the note with it.
    scene.causes[0].at += 0.2;
    let later = report(&scene);
    assert!(later.observations[0].contacts[0].first_time > contact.first_time + 0.15);
    let before = later.observations[0].contacts[0].first_time;
    scene.film_language.as_mut().unwrap().beats[0].until = before;
    assert!(report(&scene).observations[0].contacts.is_empty());
}

#[test]
fn contact_advice_only_serves_an_explicit_request() {
    let mut scene = drop_scene();
    scene.shots[0].lens = 140.0;
    for (attention, rhythm) in [(None, None), (Some(Attention::Action), Some(Rhythm::Fragment))] {
        let p = &mut scene.film_language.as_mut().unwrap().beats[0].preferences;
        p.attention = attention;
        p.rhythm = rhythm;
        let observed = report(&scene);
        assert!(observed.advice.is_empty());
        assert!(observed.observations[0].contacts.is_empty());
    }
}

#[test]
fn a_face_can_remain_visible_when_the_support_disappears() {
    let mut scene = from_json(
        br#"{"version":1,"id":"balance","fps":24,
      "cast":[{"id":"bea","height":1.7,"at":[0,0],"facing":0}],
      "props":[{"id":"platform","at":[0,0],"size":[2,2,0.15]}],
      "direction":[{"kind":"support","who":"bea","on":"platform","start":0,"end":2}],
      "shots":[{"id":"balance","from":0,"seconds":2,"of":"bea","size":"wide","lens":28,
         "rig":{"base":{"kind":"fixed","eye":[0,5,1],"at":[0,0,1]}}}],
      "filmLanguage":{"attention":"action","beats":[{"id":"land","from":0,"until":2,"subject":"bea"}]}}"#,
    )
    .unwrap();
    let wide = report(&scene);
    assert!(wide.advice.is_empty());
    assert_eq!(wide.observations[0].contacts[0].kind, "support");
    scene.shots[0].rig.as_mut().unwrap().base = CameraBase::Fixed { eye: [0.0, 1.5, 1.5], at: [0.0, 0.0, 1.5] };
    let close = report(&scene);
    assert!(close.observations[0].projected.as_ref().unwrap().visible_share > 0.95);
    assert_eq!(close.advice[0].code, "action-out-of-view");
    assert!(close.advice[0].reason.contains("platform"));
}
