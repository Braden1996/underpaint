//! Lines that a video model can put into a mouth: one voice at a time, from a mouth that the camera sees.

use block_in_facts::seen_of;
use block_in_motion::Stage;
use block_in_schema::{Action, Shot};

use crate::{Finding, Rule, Severity};

/// Seconds that one line may run into the next, as people do who cut each other off.
const OVER: f32 = 0.1;
/// The share of a body that is its head.
const HEAD: f32 = 0.13;
/// The least share of the picture for a head whose lips can be read. At 0.12 a paid take was in step, and smaller ones are untried.
const SMALL: f32 = 0.08;
/// Degrees from which on the camera sees the back of a head and no lips.
const AWAY: f32 = 120.0;

/// A line, by whom and when.
struct Said<'a> {
    who: &'a str,
    line: &'a str,
    recorded: bool,
    start: f32,
    end: f32,
}

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let mut lines: Vec<Said<'_>> = Vec::new();
    for person in &stage.scene().cast {
        lines.extend(person.actions.iter().filter_map(|action| {
            let Action::Say { line, file, start, end, .. } = action else { return None };
            Some(Said { who: &person.id, line, recorded: file.is_some(), start: *start, end: *end })
        }));
    }
    lines.sort_by(|one, other| one.start.total_cmp(&other.start));
    let over = lines.windows(2).filter_map(|pair| both(&pair[0], &pair[1]));
    over.chain(lines.iter().filter(|said| said.recorded).filter_map(|said| unseen(stage, said))).collect()
}

fn both(first: &Said<'_>, second: &Said<'_>) -> Option<Finding> {
    (first.who != second.who && second.start < first.end - OVER).then(|| Finding {
        rule: Rule::TalkOver,
        severity: Severity::Warning,
        who: second.who.to_owned(),
        at: second.start,
        measured: Some(first.end - second.start),
        limit: Some(OVER),
        message: format!("{} says \"{}\" while {} still says \"{}\"", second.who, second.line, first.who, first.line),
        fix: format!("begin it at {:.1} s", first.end),
    })
}

/// A recording that nobody can see spoken. It belongs into the soundtrack, and not into the request.
fn unseen(stage: &Stage<'_>, said: &Said<'_>) -> Option<Finding> {
    let middle = said.start.midpoint(said.end);
    let films = |shot: &&Shot| (shot.from..shot.from + shot.seconds).contains(&middle);
    let shot = stage.scene().shots.iter().find(films)?;
    let one = seen_of(stage, shot, middle, |_| false).into_iter().find(|one| one.name == said.who);
    // Somebody who is not in the picture at all has no mouth in it either.
    let head = one.as_ref().map_or(0.0, |one| one.tall * HEAD);
    let (message, fix, measured, limit) = match one.and_then(|one| one.turned) {
        Some(turned) if turned.abs() < AWAY && head >= SMALL => return None,
        Some(turned) if turned.abs() < AWAY => {
            let message =
                format!("the head of {} is {:.0} % of the picture, too small to read lips", said.who, head * 100.0);
            (message, "take a closer size", head, SMALL)
        }
        turned => {
            let message = format!("{} says \"{}\" and the camera does not see the mouth", said.who, said.line);
            (message, "film them from the front", turned.map_or(180.0, f32::abs), AWAY)
        }
    };
    Some(Finding {
        rule: Rule::UnseenMouth,
        severity: Severity::Warning,
        who: said.who.to_owned(),
        at: said.start,
        measured: Some(measured),
        limit: Some(limit),
        message,
        fix: format!("{fix}, or take `file` away and lay the recording under the picture in the soundtrack"),
    })
}

#[cfg(test)]
mod tests {
    use block_in_schema::from_json;

    use crate::{Rule, lint};

    /// Two people who face the camera and speak, one after the other. `shot` is its size and side, and `reply` when the second begins.
    fn rules(shot: [&str; 2], reply: f32) -> Vec<Rule> {
        rules_of("ada", shot, reply)
    }

    fn rules_of(of: &str, [size, from]: [&str; 2], reply: f32) -> Vec<Rule> {
        let text = format!(
            r#"{{ "version": 1, "id": "talk", "fps": 24, "look": "A bare stage",
            "cast": [ {{ "id": "ada", "height": 1.7, "at": [0, 0], "facing": 0, "actions": [
                {{ "kind": "say", "line": "What was that?", "to": "ben", "file": "what.mp3", "start": 1, "end": 2.2 }} ] }},
              {{ "id": "ben", "height": 1.8, "at": [0.9, 0], "facing": 0, "actions": [
                {{ "kind": "say", "line": "Behind us!", "to": "ada", "start": {reply}, "end": {} }} ] }} ],
            "shots": [ {{ "id": "both", "from": 0, "seconds": 5, "of": "{of}", "size": "{size}", "side": "{from}", "lens": 35 }} ] }}"#,
            reply + 1.0
        );
        let found = lint(&from_json(text.as_bytes()).unwrap());
        let own = [Rule::TalkOver, Rule::UnseenMouth, Rule::UnknownName];
        found.into_iter().map(|one| one.rule).filter(|rule| own.contains(rule)).collect()
    }

    #[test]
    fn one_after_the_other_and_near_is_quiet() {
        assert_eq!(rules(["medium", "front"], 2.6), []);
    }

    #[test]
    fn two_who_speak_at_once_are_found() {
        assert_eq!(rules(["medium", "front"], 1.5), [Rule::TalkOver]);
    }

    #[test]
    fn a_recording_that_no_lips_can_show_is_found() {
        assert_eq!(rules(["medium", "behind"], 2.6), [Rule::UnseenMouth]);
        assert_eq!(rules(["establishing", "front"], 2.6), [Rule::UnseenMouth]);
        // So close to one that the other, who speaks, is outside the picture.
        assert_eq!(rules_of("ben", ["extreme close", "front"], 2.6), [Rule::UnseenMouth]);
    }
}
