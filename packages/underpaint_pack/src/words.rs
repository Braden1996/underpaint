//! Names, places and sizes as a reader would say them.

use underpaint_draw::COLOURS;
use underpaint_facts::{Seen, seen};
use underpaint_motion::Stage;
use underpaint_schema::{Scene, Shot};

/// The people in the picture, after this share of the shot.
pub(crate) fn visible(stage: &Stage<'_>, shot: &Shot, share: f32) -> Vec<Seen> {
    let all = seen(stage, shot, shot.seconds.mul_add(share, shot.from));
    all.into_iter().filter(|one| one.person).collect()
}

/// Everybody from left to right, with the colour in the guide.
pub(crate) fn people(scene: &Scene, seen: &[Seen]) -> String {
    if seen.is_empty() {
        return "nobody".to_owned();
    }
    let one = |one: &Seen| {
        let index = scene.cast.iter().position(|person| person.id == one.name).unwrap_or(usize::MAX);
        format!("{}, the {} figure, {}", named(&one.name), colour(index), one.words())
    };
    seen.iter().map(one).collect::<Vec<_>>().join("; ")
}

pub(crate) fn colour(person: usize) -> &'static str {
    COLOURS.get(person).map_or("grey", |(name, _)| *name)
}

/// Seconds without zeros that say nothing: 7.5, and 10. One stays 1.0, because "1 seconds" is wrong.
pub fn clock(time: f32) -> String {
    let text = format!("{time:.1}");
    text.strip_suffix(".0").filter(|whole| *whole != "1").map_or_else(|| text.clone(), str::to_owned)
}

/// A person by name, and a thing with its article.
pub(crate) fn subject(scene: &Scene, id: &str) -> String {
    if scene.cast.iter().any(|person| person.id == id) { named(id) } else { format!("the {}", plain(id)) }
}

/// A thing as a sentence names it. The "stool-goblin" that the goblin sits on is a stool.
pub(crate) fn owned(scene: &Scene, id: &str) -> String {
    let short = scene.cast.iter().find_map(|person| id.strip_suffix(person.id.as_str())?.strip_suffix('-'));
    plain(short.filter(|short| !short.is_empty()).unwrap_or(id))
}

pub(crate) fn plain(id: &str) -> String {
    id.replace('-', " ")
}

/// "stone-cross" as a reader would write it: "Stone cross".
pub fn named(id: &str) -> String {
    capital(&plain(id))
}

pub(crate) fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

/// With a full stop, when it has none.
pub fn sentence(text: &str) -> String {
    let text = text.trim();
    if text.ends_with(['.', '!', '?', '"']) { text.to_owned() } else { format!("{text}.") }
}

/// "a, b and c".
pub(crate) fn list(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}
