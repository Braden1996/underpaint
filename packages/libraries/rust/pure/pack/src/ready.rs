//! The words that go to a video model, looked at once more before anybody pays.

use underpaint_draw::Guide;

use crate::Video;

/// Words that ask for a copy of the guide. A model that follows them moves its people like the solids.
const COPIES: [&str; 7] = [
    "at every moment",
    "never lose a step",
    "never loses a step",
    "frame by frame",
    "every frame",
    "size and place of",
    "copy the movement",
];
/// What is said of the plain guide, and is wrong of every other film.
const PLAIN: &str = "without arms or legs";

/// What is wrong with the words beside a film of this kind. A film that nobody knows has no kind.
pub fn ready(words: &str, film: Option<Guide>, model: &Video) -> Vec<String> {
    let low = words.to_lowercase();
    let mut wrong = Vec::new();
    if low.contains(PLAIN) && film.is_some_and(|film| film != Guide::Plain) {
        wrong.push(format!("the words say \"{PLAIN}\", and the film is not the plain guide"));
    }
    for copy in COPIES.iter().filter(|copy| low.contains(*copy)) {
        wrong.push(format!(
            "\"{copy}\" asks for a copy of the solids. Say that the guide gives only the camera and where people are"
        ));
    }
    let count = words.split_whitespace().count();
    if count > model.words * 3 / 2 {
        wrong.push(format!(
            "{count} words, far more than the {} that {} plays: it will leave some of the acting out",
            model.words, model.name
        ));
    }
    wrong
}

#[cfg(test)]
mod tests {
    use underpaint_draw::Guide;
    use underpaint_schema::from_json;

    use super::ready;
    use crate::SEEDANCE_2_5;

    #[test]
    fn words_that_ask_for_a_copy_are_named() {
        let words = "Take exactly the size and place of both people at every moment. They never lose a step.";
        assert_eq!(ready(words, Some(Guide::Plain), &SEEDANCE_2_5).len(), 3);
    }

    #[test]
    fn the_words_of_the_plain_guide_do_not_fit_another_film() {
        let words = "They are placeholders without arms or legs.";
        assert_eq!(ready(words, Some(Guide::Plain), &SEEDANCE_2_5), Vec::<String>::new());
        assert_eq!(ready(words, Some(Guide::Jointed), &SEEDANCE_2_5).len(), 1);
        assert_eq!(ready(words, None, &SEEDANCE_2_5), Vec::<String>::new());
    }

    #[test]
    fn our_own_words_pass() {
        let scene = from_json(&std::fs::read("../../../../../examples/gate.scene.json").unwrap()).unwrap();
        for guide in [Guide::Plain, Guide::Jointed, Guide::Empty] {
            assert_eq!(ready(&crate::prompt(&scene, guide), Some(guide), &SEEDANCE_2_5), Vec::<String>::new());
        }
    }
}
