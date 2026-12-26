//! Spoken lines in a request: who says what to whom, and the recording that gives the voice and moves the lips.

use block_in_schema::{Action, Scene};

use crate::deed::Deed;
use crate::words::named;

/// What the service calls a recording that goes with a request.
pub(crate) const ROLE: &str = "audio_references";

/// A recording that goes with the request of a scene.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recorded<'a> {
    pub who: &'a str,
    pub line: &'a str,
    /// Its path from the scene file.
    pub file: &'a str,
    /// The second at which the line begins, on the clock of the scene.
    pub start: f32,
    /// Seconds that the scene gives the line.
    pub seconds: f32,
}

/// The recordings of all lines that begin in a shot, each once, in the order in which they are spoken. The first one is audio 1.
pub fn recorded(scene: &Scene) -> Vec<Recorded<'_>> {
    let filmed = |start: f32| scene.shots.iter().any(|shot| (shot.from..shot.from + shot.seconds).contains(&start));
    let mut all: Vec<Recorded<'_>> = Vec::new();
    for person in &scene.cast {
        all.extend(person.actions.iter().filter_map(|action| {
            let Action::Say { line, file: Some(file), start, end, .. } = action else { return None };
            filmed(*start).then_some(Recorded { who: &person.id, line, file, start: *start, seconds: end - start })
        }));
    }
    all.sort_by(|one, other| one.start.total_cmp(&other.start));
    let mut found: Vec<Recorded<'_>> = Vec::new();
    for one in all {
        if !found.iter().any(|other| other.file == one.file) {
            found.push(one);
        }
    }
    found
}

/// Says of every line that has a recording which one it is.
pub(crate) fn numbered(scene: &Scene, mut deeds: Vec<Deed>) -> Vec<Deed> {
    let all = recorded(scene);
    for deed in &mut deeds {
        let Some(line) = &deed.line else { continue };
        let own = scene.cast.iter().filter(|person| named(&person.id) == deed.who).flat_map(|person| &person.actions);
        let file = own.into_iter().find_map(|action| {
            let Action::Say { line: said, file, start, .. } = action else { return None };
            file.as_ref().filter(|_| said == line && (start - deed.start).abs() < 0.01)
        });
        if let Some(number) = file.and_then(|file| all.iter().position(|one| one.file == file)) {
            let quote = format!(": \"{line}\"");
            deed.does = deed.does.replacen(&quote, &format!(", in the voice of audio {}{quote}", number + 1), 1);
        }
    }
    deeds
}

/// Whether a sentence names a recording, and so has to come at its second.
pub(crate) fn timed(does: &str) -> bool {
    does.contains(", in the voice of audio ")
}

/// How lines are spoken, for a scene that has some. A paid take in which this was said had each word on the right lips.
pub(crate) fn said(scene: &Scene) -> &'static str {
    let speaks = |action: &Action| matches!(action, Action::Say { .. });
    match scene.cast.iter().flat_map(|person| &person.actions).any(speaks) {
        true if scene.cast.len() > 1 => {
            " Only one person speaks at a time, and the lips form each word. Whoever does not speak keeps their mouth closed."
        }
        true => " The lips form each word.",
        false => "",
    }
}

#[cfg(test)]
mod tests {
    use block_in_draw::Guide;
    use block_in_schema::{Action, Scene, from_json};

    use crate::{Media, VIDEOS, pack};

    fn talk() -> Scene {
        from_json(
            br#"{ "version": 1, "id": "talk", "fps": 24, "picture": [1280, 548], "look": "A bare stage",
            "cast": [ { "id": "ada", "height": 1.7, "at": [0, 0], "facing": 0, "look": "a red coat", "actions": [
                { "kind": "look", "at": "ben", "start": 1, "end": 2.2 },
                { "kind": "say", "line": "What was that?", "to": "ben", "file": "what.mp3", "start": 1, "end": 2.2 } ] },
              { "id": "ben", "height": 1.8, "at": [0.9, 0], "facing": 0, "look": "a blue coat", "actions": [
                { "kind": "say", "line": "Behind us!", "to": "ada", "file": "behind.mp3", "start": 3, "end": 4 } ] } ],
            "shots": [ { "id": "both", "from": 0, "seconds": 5, "of": "ada", "size": "medium", "lens": 35 } ] }"#,
        )
        .unwrap()
    }

    #[test]
    fn every_line_has_its_recording_its_second_and_its_listener() {
        let request = pack(&talk(), Guide::Plain, &VIDEOS[1], &[(0.0, "first.png".to_owned())]).unwrap().request;
        let voices: Vec<&Media> = request.medias.iter().filter(|one| one.role == super::ROLE).collect();
        assert_eq!(voices.iter().map(|one| one.file.as_str()).collect::<Vec<_>>(), ["what.mp3", "behind.mp3"]);
        let text = request.prompt;
        let first = "At 1.0 seconds: Ada turns to Ben and says, in the voice of audio 1: \"What was that?\"";
        assert!(text.contains(first), "{text}");
        assert!(
            text.contains("At 3 seconds: Ben turns to Ada and says, in the voice of audio 2: \"Behind us!\""),
            "{text}"
        );
        assert!(text.contains("Only one person speaks at a time"), "{text}");
        assert!(!text.contains("glances at"), "the look is told twice: {text}");
    }

    #[test]
    fn a_line_without_a_recording_sends_none() {
        let mut scene = talk();
        for action in scene.cast.iter_mut().flat_map(|person| &mut person.actions) {
            if let Action::Say { file, .. } = action {
                *file = None;
            }
        }
        let request = pack(&scene, Guide::Plain, &VIDEOS[1], &[]).unwrap().request;
        assert!(request.medias.iter().all(|one| one.role != super::ROLE) && !request.prompt.contains("audio 1"));
    }
}
