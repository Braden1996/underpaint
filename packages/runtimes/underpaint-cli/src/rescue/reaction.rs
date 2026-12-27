//! Restore the old group ending. Only the timing and relationships should suggest the reaction.
use block_in_language::{reaction_split, suggest};
use block_in_schema::{Angle, Size};

#[test]
fn the_look_alone_times_the_cut_to_the_silent_reaction() {
    let mut scene = super::rescue();
    let last = scene.shots.pop().unwrap();
    scene.guide.retain(|entry| entry.shot.as_ref() != Some(&last.id));
    let index = scene.shots.len() - 1;
    let group = &mut scene.shots[index];
    group.seconds = last.from + last.seconds - group.from;
    group.lens = 32.0;
    group.angle = Angle::HighAngle;
    group.story = Some("The bird struts up and stares. Silence".to_owned());
    assert!(scene.film_language.is_none());

    let report = suggest(&scene, None, false);
    assert_eq!(report.alternatives.len(), 1, "{:?}", report.skipped);
    let note = &report.advice[0];
    assert_eq!(note.code, "reaction-close-up");
    assert_eq!(note.subject.as_deref(), Some("traveller"));
    assert!(note.attempt.contains("24.3"));
    let option = &report.alternatives[0];
    assert_eq!(reaction_split(&scene, &option.scene), Some(index));
    let close = &option.scene.shots[index + 1];
    assert_eq!(close.from.to_bits(), last.from.to_bits());
    assert_eq!(close.seconds.to_bits(), last.seconds.to_bits());
    assert_eq!(option.scene.shots[index].seconds.to_bits(), 1.3_f32.to_bits());
    assert_eq!(close.toward.as_deref(), Some("cockerel"));
    assert_eq!(close.size, Size::Close);
    assert_eq!(close.lens.to_bits(), last.lens.to_bits());
    assert_eq!(close.operator, scene.shots[index].operator);
    assert_eq!(option.evidence["original"]["clearSamples"], 0);
    let after = &option.evidence["candidate"];
    assert_eq!(after["clearSamples"], after["samples"]);
    assert!(after["headHeightShare"].as_f64().unwrap() > 0.5);
    assert_eq!(option.operation["appendGuide"][0]["shot"], close.id);
    assert!(suggest(&option.scene, None, false).advice.is_empty());
}
