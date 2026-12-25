//! What the soft parts of a guide mean: the scene's own blurs, in words.

use underpaint_draw::Guide;
use underpaint_schema::{Blur, Scene};

use crate::words::{capital, clock, colour, list, named, plain, sentence};

/// Things that are named one by one. More than that are "and the things round them".
const NAMED: usize = 5;

/// Says for each blur that a shot shows what is soft, when, and what really happens there.
pub(crate) fn blurs(scene: &Scene, guide: Guide) -> String {
    let mut lines = Vec::new();
    let mut film = 0.0;
    for shot in &scene.shots {
        let last = shot.from + shot.seconds;
        let mut blurs: Vec<&Blur> = scene.blurs.iter().collect();
        blurs.sort_by(|a, b| a.start.total_cmp(&b.start));
        for blur in blurs {
            let (start, end) = blur.span();
            if end <= shot.from || start >= last || blur.amount <= 0.0 {
                continue;
            }
            let Some(who) = who(scene, blur, guide) else { continue };
            let at = |time: f32| clock((time.clamp(shot.from, last) - shot.from) + film);
            lines.push(format!(
                " From {} to {} seconds {who} out of focus. What happens there: {}",
                at(start),
                at(end),
                sentence(&capital(&blur.does)),
            ));
        }
        film += shot.seconds;
    }
    if lines.is_empty() {
        return String::new();
    }
    lines.push(
        " What is out of focus is no look and no shape to copy: the finished film is sharp there. It marks only roughly \
         where things are, how big they are and how fast they go. Every detail of it comes from these words."
            .to_owned(),
    );
    lines.concat()
}

fn who(scene: &Scene, blur: &Blur, guide: Guide) -> Option<String> {
    if blur.of.is_empty() {
        return Some("the whole picture goes".to_owned());
    }
    let mut names = Vec::new();
    for name in &blur.of {
        match scene.cast.iter().position(|person| person.id == *name) {
            Some(index) if guide == Guide::Plain => {
                names.push(format!("the {} solid ({})", colour(index), named(name)));
            }
            // The empty guide shows nobody.
            Some(_) => {}
            None => names.push(format!("the {}", plain(name))),
        }
    }
    if names.len() > NAMED {
        names.truncate(NAMED - 1);
        names.push("the things round them".to_owned());
    }
    match names.len() {
        0 => None,
        1 => Some(format!("{} goes", list(&names))),
        _ => Some(format!("{} go", list(&names))),
    }
}

#[cfg(test)]
mod tests {
    use underpaint_draw::Guide;
    use underpaint_schema::{Blur, Scene, from_json};

    use super::blurs;

    fn scene(of: &[&str]) -> Scene {
        let mut scene = from_json(&std::fs::read("../../../../../examples/gate.scene.json").unwrap()).unwrap();
        let of = of.iter().map(|name| (*name).to_owned()).collect();
        scene.blurs =
            vec![Blur { of, start: 1.0, end: 2.0, ease: 0.5, amount: 0.8, does: "the hall turns over".into() }];
        scene
    }

    #[test]
    fn the_words_say_what_the_soft_picture_hides() {
        let whole = blurs(&scene(&[]), Guide::Plain);
        assert!(
            whole.contains("the whole picture goes out of focus. What happens there: The hall turns over."),
            "{whole}"
        );
        assert!(whole.contains("the finished film is sharp there"), "{whole}");
    }

    #[test]
    fn an_empty_guide_does_not_speak_of_people() {
        let mut scene = scene(&[]);
        scene.blurs[0].of = vec![scene.cast[0].id.clone()];
        assert!(blurs(&scene, Guide::Plain).contains("solid ("));
        assert_eq!(blurs(&scene, Guide::Empty), "");
    }
}
