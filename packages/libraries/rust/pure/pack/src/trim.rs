//! Fewer words for the same film. What a sentence says already goes first. Then goes what the film loses least by, until the
//! words fit the model. Nothing that a person wrote is ever left out.

use underpaint_schema::Shot;

use crate::deed::{Deed, MINE};
use crate::phrases::goes;
use crate::words::clock;

/// A sentence about a shot that is no acting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Line {
    /// The same scale as that of a deed.
    pub weight: u8,
    pub text: String,
}

impl Line {
    pub(crate) const fn always(text: String) -> Self {
        Self { weight: u8::MAX, text }
    }
}

/// One shot, in parts that can go one by one.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Part<'a> {
    pub shot: &'a Shot,
    /// The second of the film at which it starts.
    pub start: f32,
    pub lines: Vec<Line>,
    pub deeds: Vec<Deed>,
    /// What happens where the guide is soft.
    pub hidden: Vec<(f32, String)>,
}

/// Seconds between two things that belong to one moment.
const MOMENT: f32 = 0.5;

/// Leaves out what the sentences beside it say already.
pub(crate) fn tidy(mut deeds: Vec<Deed>) -> Vec<Deed> {
    // "Red ducks as the door bursts" is the crouch.
    let acts: Vec<(String, f32)> =
        deeds.iter().filter(|deed| deed.weight == MINE).map(|deed| (deed.who.clone(), deed.start)).collect();
    deeds.retain(|deed| {
        deed.does != "crouches down"
            || !acts.iter().any(|(who, start)| *who == deed.who && (start - deed.start).abs() < MOMENT)
    });
    // Somebody who runs goes on running until a sentence says something else.
    let mut going: Vec<(String, &'static str, f32)> = Vec::new();
    deeds.retain(|deed| {
        let last = going.iter().position(|(who, ..)| *who == deed.who);
        let Some(pace) = deed.pace else {
            if deed.weight >= MINE - 2 && deed.weight < MINE {
                going.retain(|(who, ..)| *who != deed.who);
            }
            return true;
        };
        let (way, end) = (goes(pace), deed.end.unwrap_or(deed.start));
        let on = last.map(|index| going.swap_remove(index));
        going.push((deed.who.clone(), way, end));
        !(deed.does == way && on.is_some_and(|(_, before, until)| before == way && deed.start - until < 1.0))
    });
    together(deeds)
}

/// Two people who do the same in one moment share a sentence.
fn together(deeds: Vec<Deed>) -> Vec<Deed> {
    let mut all: Vec<Deed> = Vec::new();
    for deed in deeds {
        let same = |one: &&mut Deed| {
            one.who != deed.who && one.does == deed.does && deed.line.is_none() && deed.start - one.start < MOMENT
        };
        match all.last_mut().filter(same) {
            Some(one) => {
                one.does = format!("{}, and so does {}", one.does, deed.who);
                one.weight = one.weight.max(deed.weight);
                // A third who joins them starts a new sentence.
                one.pace = None;
            }
            None => all.push(deed),
        }
    }
    all
}

/// Takes one sentence out: the lightest. Of two that weigh the same, what stands in the room goes first, and then what stands
/// closest to something else of the same person. The answer says what it was. Nothing is taken when all that is left is the
/// camera, who is who, and what a person wrote.
pub(crate) fn lighter(shots: &mut [Part<'_>]) -> Option<String> {
    let mut found: Option<(u8, f32, usize, usize, bool)> = None;
    let mut look = |weight: u8, room: f32, at: usize, index: usize, deed: bool| {
        if weight < MINE && found.is_none_or(|(least, less, ..)| (weight, room) < (least, less)) {
            found = Some((weight, room, at, index, deed));
        }
    };
    for (at, part) in shots.iter().enumerate() {
        for (index, line) in part.lines.iter().enumerate() {
            look(line.weight, 0.0, at, index, false);
        }
        for (index, deed) in part.deeds.iter().enumerate() {
            let others = part.deeds.iter().enumerate().filter(|(other, one)| *other != index && one.who == deed.who);
            let alone = others.map(|(_, one)| (one.start - deed.start).abs()).fold(f32::INFINITY, f32::min);
            look(deed.weight, alone, at, index, true);
        }
    }
    let (_, _, at, index, deed) = found?;
    let part = shots.get_mut(at)?;
    if !deed {
        return Some(format!("{} s: {}", clock(part.start), part.lines.remove(index).text));
    }
    let deed = part.deeds.remove(index);
    let time = (deed.start - part.shot.from).max(0.0) + part.start;
    Some(format!("{} s: {} {}", clock(time), deed.who, deed.does))
}

#[cfg(test)]
mod tests {
    use underpaint_draw::Guide;
    use underpaint_schema::{Scene, from_json};

    use crate::{SEEDANCE_2_5, Video, Words};

    /// Two people run with a helper for their eyes, and one ducks.
    fn run() -> Scene {
        let legs = r#"{ "kind": "walk", "to": [0, 9], "pace": "run", "start": 0, "end": 3 },
            { "kind": "walk", "to": [0, 18], "pace": "run", "start": 3, "end": 6 }"#;
        let text = format!(
            r#"{{ "version": 1, "id": "run", "fps": 24, "props": [ {{ "id": "see-door", "at": [0, 30], "size": [0.04, 0.04,
            0.04], "guide": [] }} ], "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "actions": [
            {{ "kind": "look", "at": "see-door", "start": 1 }}, {legs}, {{ "kind": "look", "at": "blue", "start": 2 }},
            {{ "kind": "act", "does": "ducks under a pipe", "start": 4, "end": 4.6 }},
            {{ "kind": "pose", "pose": "crouch", "start": 4.1, "end": 4.7 }} ] }}, {{ "id": "blue", "height": 1.8, "at": [1, 0],
            "facing": 0, "actions": [ {legs} ] }} ],
            "shots": [ {{ "id": "runs", "from": 0, "seconds": 9, "of": "red", "size": "full", "lens": 28 }} ] }}"#
        );
        from_json(text.as_bytes()).unwrap()
    }

    fn words(most: usize) -> Words {
        crate::write(&run(), Guide::Plain, &Video { words: most, ..SEEDANCE_2_5 })
    }

    #[test]
    fn a_run_is_told_once_and_a_helper_for_the_eyes_never() {
        let told = words(400).text;
        assert!(told.contains("Red runs, and so does Blue. At 2 seconds: Red looks at Blue."), "{told}");
        assert_eq!(told.matches(" runs").count(), 1, "{told}");
        assert!(!told.contains("door") && !told.contains("crouches"), "{told}");
    }

    #[test]
    fn what_the_guide_shows_goes_before_a_look_and_an_act_stays() {
        let long = words(400).text.split_whitespace().count();
        let one = words(long - 1);
        assert_eq!(one.left_out, ["0 s: Red runs, and so does Blue"]);
        assert!(one.text.contains("Red looks at Blue"), "{}", one.text);
        let none = words(20);
        assert_eq!(none.left_out.len(), 2);
        assert!(none.text.contains("ducks under a pipe"), "{}", none.text);
    }
}
