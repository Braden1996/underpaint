//! What the soft parts of a guide mean: the scene's own blurs, in words.

use block_in_draw::Guide;
use block_in_schema::{Blur, Likeness, Scene, Shot};

use crate::words::{clock, colour, list};

/// Says when the guide is soft, and that nothing there is a shape to copy. What happens is told with the acting.
pub(crate) fn blurs(scene: &Scene, guide: Guide) -> String {
    let mut spans: Vec<(f32, f32)> = Vec::new();
    let mut film = 0.0;
    for shot in &scene.shots {
        let last = shot.from + shot.seconds;
        let mut inside: Vec<(f32, f32)> = (scene.blurs.iter())
            .filter(|blur| blur.amount > 0.0 && blur.films(Some(&shot.id)) && shows(scene, blur, guide))
            .map(Blur::span)
            .filter(|(start, end)| *end > shot.from && *start < last)
            .map(|(start, end)| (start.max(shot.from) - shot.from + film, end.min(last) - shot.from + film))
            .collect();
        inside.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (start, end) in inside {
            match spans.last_mut().filter(|(_, before)| start <= *before + 0.05) {
                Some(before) => before.1 = before.1.max(end),
                None => spans.push((start, end)),
            }
        }
        film += shot.seconds;
    }
    if spans.is_empty() {
        return String::new();
    }
    let spans: Vec<String> =
        spans.iter().map(|(start, end)| format!("from {} to {}", clock(*start), clock(*end))).collect();
    format!(
        " Some of it is out of focus {} seconds. That is no look and no shape to copy: the finished film is sharp there. It marks \
         only roughly where things are, how big they are and how fast they go, and the words below say what happens.",
        list(&spans)
    )
}

/// What the shapes of the guide show of whom, where they are not a solid with a head all the time.
pub(crate) fn shapes(scene: &Scene) -> String {
    let count = scene.shots.len();
    let line = |index: usize, id: &str, shape: Likeness| {
        let shots = scene.shots.iter().enumerate();
        let own = shots.filter(|(_, shot)| scene.likeness(id, Some(&shot.id)) == Some(shape));
        let own: Vec<String> = own.map(|(at, _)| (at + 1).to_string()).collect();
        let place = match own.as_slice() {
            [] => return None,
            all if all.len() == count => String::new(),
            [one] => format!(" in shot {one}"),
            many => format!(" in shots {}", list(many)),
        };
        Some(format!("the {} one{place}", colour(index)))
    };
    let all = |shape: Likeness| -> Vec<String> {
        scene.cast.iter().enumerate().filter_map(|(index, person)| line(index, &person.id, shape)).collect()
    };
    let mut told = Vec::new();
    let boxes = all(Likeness::Box);
    if !boxes.is_empty() {
        told.push(format!(
            " Some are only an upright box: {}. A box shows where they are, how big they are and how low they get. It has no front \
             and no pose, so which way they face, what holds their weight and what their hands do is in the words below.",
            list(&boxes)
        ));
    }
    let bodies = all(Likeness::Body);
    if !bodies.is_empty() {
        told.push(format!(
            " Some have arms and legs, because their pose has to be exactly this one: {}. Take the pose from there, and move like \
             a living person.",
            list(&bodies)
        ));
    }
    told.concat()
}

/// What happens where a shot of the guide is soft, with the second of the scene.
pub(crate) fn hidden(scene: &Scene, shot: &Shot) -> Vec<(f32, String)> {
    let inside = scene.blurs.iter().filter(|blur| (shot.from..shot.from + shot.seconds).contains(&blur.start));
    // What was chosen by itself has no words, and the reason to keep somebody sharp is not for the model.
    let inside = inside.filter(|blur| blur.amount > 0.0 && !blur.does.trim().is_empty() && blur.films(Some(&shot.id)));
    // The guide goes soft a little before a cause, and the words must not: what follows from it is told after it.
    let when = |blur: &Blur| {
        let causes = scene.causes.iter().map(|cause| cause.at);
        causes.filter(|at| (blur.start..blur.end).contains(at)).reduce(f32::min).unwrap_or(blur.start)
    };
    inside.map(|blur| (when(blur), blur.does.clone())).collect()
}

/// The empty guide shows nobody, so nobody is soft in it.
fn shows(scene: &Scene, blur: &Blur, guide: Guide) -> bool {
    let person = |name: &String| scene.cast.iter().any(|person| person.id == *name);
    guide != Guide::Empty || blur.of.is_empty() || !blur.of.iter().all(person)
}

#[cfg(test)]
mod tests {
    use block_in_draw::Guide;
    use block_in_schema::{Blur, Detail, Likeness, Scene, Shot, from_json};

    use super::{blurs, hidden};

    fn scene(of: &[&str]) -> Scene {
        let mut scene = from_json(&std::fs::read("../../../../../examples/gate.scene.json").unwrap()).unwrap();
        let of = of.iter().map(|name| (*name).to_owned()).collect();
        scene.blurs = vec![Blur {
            of,
            start: 1.0,
            end: 2.0,
            ease: 0.5,
            amount: 0.8,
            head: false,
            tall: None,
            shot: None,
            does: "the hall turns over".into(),
        }];
        scene
    }

    #[test]
    fn the_words_say_what_the_soft_picture_hides() {
        let whole = blurs(&scene(&[]), Guide::Plain);
        assert!(whole.contains("out of focus from 0.5 to 2.5 seconds"), "{whole}");
        assert!(crate::prompt(&scene(&[]), Guide::Plain).contains("The hall turns over."));
        assert!(whole.contains("the finished film is sharp there"), "{whole}");
    }

    #[test]
    fn an_empty_guide_does_not_speak_of_people() {
        let mut scene = scene(&[]);
        scene.blurs[0].of = vec![scene.cast[0].id.clone()];
        assert!(blurs(&scene, Guide::Plain).contains("out of focus"));
        assert_eq!(blurs(&scene, Guide::Empty), "");
    }

    #[test]
    fn the_words_say_what_a_box_does_not_show() {
        let mut scene = scene(&[]);
        assert_eq!(super::shapes(&scene), "");
        let of = vec![scene.cast[0].id.clone()];
        let shot = Some(scene.shots[0].id.clone());
        scene.guide = vec![Detail { of, shot, shape: Some(Likeness::Box), ..Detail::default() }];
        let words = crate::prompt(&scene, Guide::Plain);
        let place = if scene.shots.len() == 1 { "the red one." } else { "the red one in shot 1." };
        assert!(words.contains(&format!("only an upright box: {place}")), "{words}");
        assert!(!crate::prompt(&scene, Guide::Jointed).contains("upright box"));
        scene.guide[0].shape = Some(Likeness::Body);
        assert!(crate::prompt(&scene, Guide::Plain).contains("Some have arms and legs"));
    }

    #[test]
    fn a_blur_of_one_shot_says_nothing_about_another() {
        let mut scene = scene(&[]);
        let (own, mut other) = (scene.shots[0].clone(), scene.shots[0].clone());
        other.id = "from-above".into();
        scene.blurs[0].shot = Some(own.id.clone());
        let says = |shot: &Shot| {
            let request = crate::paint(&scene, shot, 1.5, &crate::NANO_BANANA_3, true, &[]).unwrap();
            request.prompt.contains("The hall turns over.")
        };
        assert!(says(&own) && !says(&other));
        assert!(hidden(&scene, &own).len() == 1 && hidden(&scene, &other).is_empty());
    }
}
