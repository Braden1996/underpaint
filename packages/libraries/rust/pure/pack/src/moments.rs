//! The acting of one shot as sentences, and when each one starts.

use block_in_schema::Shot;

use crate::deed::Deed;
use crate::deeds::stop;
use crate::voices::timed;
use crate::words::{capital, clock, sentence};

/// A shot this long says when things happen. In a shorter one their order is enough. One run of 17 seconds that was told
/// second by second came back in step with its plan.
const LONG: f32 = 8.0;

/// What happens in a shot. `hidden` is what the soft parts of the guide do not show. `film` is the second of the film at which it starts.
pub(crate) fn told(shot: &Shot, deeds: &[Deed], hidden: &[(f32, String)], film: f32) -> Vec<String> {
    let spoken = deeds.iter().any(|deed| timed(&deed.does));
    if !spoken && shot.seconds < LONG && shot.events.is_empty() && hidden.is_empty() {
        in_order(deeds)
    } else {
        by_the_clock(shot, deeds, hidden, film)
    }
}

/// Two things that one person does in a row make one sentence, so that they run into each other.
fn in_order(deeds: &[Deed]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut open: Option<&str> = None;
    for deed in deeds {
        let spoken = deed.does.contains('"');
        if let Some(last) = lines.last_mut().filter(|_| open == Some(&deed.who) && !spoken) {
            last.pop();
            last.extend([", then ", &deed.does, stop(&deed.does)]);
            open = None;
        } else {
            lines.push(format!("{} {}{}", deed.who, deed.does, stop(&deed.does)));
            open = (!spoken).then_some(&deed.who);
        }
    }
    lines
}

/// Each moment with its second. Things that start together share one.
fn by_the_clock(shot: &Shot, deeds: &[Deed], hidden: &[(f32, String)], film: f32) -> Vec<String> {
    let last = shot.from + shot.seconds;
    let mut all: Vec<(f32, String)> =
        deeds.iter().map(|deed| (deed.start, format!("{} {}{}", deed.who, deed.does, stop(&deed.does)))).collect();
    let events = shot.events.iter().filter(|event| (shot.from..last).contains(&event.time));
    all.extend(events.map(|event| (event.time, sentence(&capital(event.what.trim())))));
    all.extend(hidden.iter().map(|(time, what)| (*time, sentence(&capital(what.trim())))));
    all.sort_by(|a, b| a.0.max(shot.from).total_cmp(&b.0.max(shot.from)));
    let mut before = None;
    all.into_iter()
        .map(|(time, line)| {
            let when = clock((time - shot.from).max(0.0) + film);
            let line = if before.as_ref() == Some(&when) {
                line
            } else if time < shot.from + 0.1 {
                format!("From the start: {line}")
            } else {
                format!("At {when} seconds: {line}")
            };
            before = Some(when);
            line
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use block_in_draw::Guide;
    use block_in_schema::from_json;

    /// The words for somebody who runs round a corner and rolls, in a shot of so many seconds.
    fn words(seconds: u8, more: &str) -> String {
        let text = format!(
            r#"{{ "version": 1, "id": "run", "fps": 24, "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0,
            "actions": [ {{ "kind": "walk", "to": [0, 9], "pace": "run", "start": 0, "end": 3 }},
            {{ "kind": "walk", "to": [6, 9], "pace": "run", "start": 3, "end": 5 }},
            {{ "kind": "stunt", "stunt": "roll", "to": [9, 9], "start": 5, "end": 6 }} ] }} ],
            "shots": [ {{ "id": "runs", "from": 0, "seconds": {seconds}, "of": "red", "size": "full", "lens": 28{more} }} ] }}"#
        );
        crate::prompt(&from_json(text.as_bytes()).unwrap(), Guide::Plain)
    }

    #[test]
    fn a_long_shot_says_when_things_happen() {
        let long = words(9, "");
        assert!(long.contains("From the start: Red runs"), "{long}");
        assert!(long.contains("At 3 seconds: Red takes the corner to the right"), "{long}");
        assert!(long.contains("At 5 seconds: Red drops onto one shoulder, rolls sideways"), "{long}");
        assert!(!words(7, "").contains("seconds: Red"));
    }

    #[test]
    fn an_event_is_told_in_its_place() {
        let told = words(7, r#", "events": [ { "time": 5.5, "what": "the door hits the floor" } ]"#);
        assert!(told.contains("At 5.5 seconds: The door hits the floor."), "{told}");
    }

    #[test]
    fn nobody_is_told_to_lie_on_their_back() {
        assert!(!words(9, "").contains("back,"));
        assert!(
            words(9, "")
                .contains("From 5 to 6 seconds the red solid softens into a block with faded edges: Red is rolling")
        );
    }
}
