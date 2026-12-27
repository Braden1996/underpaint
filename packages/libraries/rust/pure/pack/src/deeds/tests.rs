use block_in_motion::Stage;
use block_in_schema::{Action, from_json};

use super::deeds;

#[test]
fn a_letter_that_was_given_is_in_the_other_hand() {
    let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
    let stage = Stage::new(&scene);
    let told = |id: &str| {
        let shot = scene.shots.iter().find(|shot| shot.id == id).unwrap();
        deeds(&stage, shot).iter().map(|deed| deed.timed(shot, 0.0)).collect::<Vec<_>>().join(" ")
    };
    assert!(told("brother").contains("Wren holds the letter"), "{}", told("brother"));
    assert!(told("denies").contains("Osric holds the letter"), "{}", told("denies"));
    assert!(!told("denies").contains("Wren holds"), "{}", told("denies"));
    // Osric is not in the first picture, so nothing is said about him.
    assert!(!told("enters").contains("Osric"), "{}", told("enters"));
    assert!(told("blow").contains("hits the head of Osric with the right hand"), "{}", told("blow"));
}

#[test]
fn acting_stands_where_it_happens_and_says_how() {
    let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
    let shot = scene.shots.iter().find(|shot| shot.id == "denies").unwrap().clone();
    let osric = &mut scene.cast[1].actions;
    osric.push(Action::Act { does: "swallows".to_owned(), start: shot.from + 0.1, end: shot.from + 0.4 });
    for action in osric.iter_mut() {
        if let Action::Say { how, .. } = action {
            *how = Some("too calm".to_owned());
        }
    }
    let told: Vec<String> = deeds(&Stage::new(&scene), &shot).into_iter().map(|deed| deed.does).collect();
    let swallow = told.iter().position(|does| does == "swallows").unwrap();
    let line = told.iter().position(|does| does.starts_with("says, too calm: \"")).unwrap();
    assert!(swallow < line, "{told:?}");
}
