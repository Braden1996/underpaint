//! What the actors are told. A video model plays what it can see in its mind, and takes every word at its word.

use block_in_schema::{Action, Performer, Scene, Shot};

use crate::{Finding, Rule, Severity};

/// Seconds that one thing needs before the next one starts. Six things in 4.2 seconds is the most that takes have
/// played in full.
const BEAT: f32 = 0.7;

/// Words that name a feeling. No camera can film one: it films what a feeling does to a body.
const FEELINGS: [&str; 24] = [
    "afraid",
    "angrily",
    "angry",
    "anxious",
    "anxiously",
    "calm",
    "confused",
    "desperate",
    "emotional",
    "happily",
    "happy",
    "hopeful",
    "nervous",
    "nervously",
    "sad",
    "sadly",
    "sadness",
    "scared",
    "shocked",
    "surprised",
    "tense",
    "thoughtful",
    "thoughtfully",
    "worried",
];

/// Words that a model plays to the letter, each with a way to say what was meant.
const LITERAL: [(&str, &str); 8] = [
    ("outstretched", "say what the hand does: \"offers the letter, elbow at the side\""),
    ("frozen", "say what stops, and what still moves: \"stops chewing, eyes on the door\""),
    ("freezes", "say what stops, and what still moves: \"stops chewing, eyes on the door\""),
    ("motionless", "nobody alive is: say how they breathe, or where the eyes go"),
    ("statue", "nobody alive is: say how they breathe, or where the eyes go"),
    ("robotic", "say what you want to see, not what you fear"),
    ("mannequin", "say what you want to see, not what you fear"),
    ("slow-motion", "say how heavy the movement is"),
];

pub(crate) fn check(scene: &Scene) -> Vec<Finding> {
    let mut found = Vec::new();
    for person in &scene.cast {
        for action in &person.actions {
            found.extend(unfilmed(scene, person, action));
            if let Some(told) = action.told() {
                found.extend(words(&person.id, action.time().0, told));
            }
        }
    }
    for shot in &scene.shots {
        if let Some(story) = &shot.story {
            found.extend(words(&shot.id, shot.from, story).into_iter().filter(|one| allowed(shot, one.rule)));
        }
        found.extend([silent(scene, shot), crowded(scene, shot)].into_iter().flatten());
    }
    found
}

fn allowed(shot: &Shot, rule: Rule) -> bool {
    !shot.allow.contains_key(rule.name())
}

fn words(who: &str, at: f32, told: &str) -> Vec<Finding> {
    let lower = told.to_lowercase();
    let split: Vec<&str> =
        lower.split(|sign: char| !sign.is_alphanumeric() && sign != '-').filter(|word| !word.is_empty()).collect();
    let has = |word: &str| split.contains(&word);
    let mut found = Vec::new();
    // "looks up, too calm" shows something. "very sad" does not.
    if split.len() < 5
        && let Some(word) = FEELINGS.iter().find(|word| has(word))
    {
        let message = format!("\"{told}\" names a feeling, and shows nothing");
        let fix = "write what it does to the breath, the eyes, the hands or the weight: \"swallows, and folds the paper too small\"";
        found.push(finding(Rule::OnlyAFeeling, (who, at), format!("{message} ({word})"), fix.to_owned()));
    }
    for (word, fix) in LITERAL.iter().filter(|(word, _)| has(word)) {
        let message = format!("a video model plays \"{word}\" to the letter");
        found.push(finding(Rule::LiteralWord, (who, at), message, (*fix).to_owned()));
    }
    found
}

/// A line that is cut off, or acting that no shot shows. The model never hears of either.
fn unfilmed(scene: &Scene, person: &Performer, action: &Action) -> Option<Finding> {
    let what = match action {
        Action::Say { line, .. } => format!("the line \"{line}\""),
        Action::Act { does, .. } | Action::Change { does, .. } => format!("\"{does}\""),
        Action::Walk { .. }
        | Action::Stunt { .. }
        | Action::Look { .. }
        | Action::Turn { .. }
        | Action::Hold { .. }
        | Action::Reach { .. }
        | Action::Give { .. }
        | Action::Strike { .. }
        | Action::Open { .. }
        | Action::Pose { .. } => return None,
    };
    let (start, end) = action.time();
    let last = scene.shots.iter().filter(|shot| shot.from < end).map(|shot| shot.from + shot.seconds);
    let last = last.fold(f32::MIN, f32::max);
    // An act may ring out over the cut. A line may not.
    let slack = if matches!(action, Action::Say { .. }) { 0.1 } else { (end - start) / 2.0 };
    (!scene.shots.is_empty() && end - slack > last).then(|| {
        let message =
            format!("{what} goes on until {end:.1} s, and the last shot that films it ends at {:.1} s", last.max(0.0));
        let mut one = finding(
            Rule::NeverFilmed,
            (&person.id, start),
            message,
            format!("let that shot last until {end:.1} s, or do it earlier"),
        );
        (one.measured, one.limit) = (Some(last.max(0.0)), Some(end));
        one
    })
}

/// Whether the shot is about a person that nobody told anything.
fn silent(scene: &Scene, shot: &Shot) -> Option<Finding> {
    let person = scene.cast.iter().find(|person| person.id == shot.of)?;
    let told = shot.story.is_some() || running(person, shot).any(|action| action.told().is_some());
    (!told && allowed(shot, Rule::NoActing)).then(|| {
        let message = format!("nobody tells {} how to act, so the model films somebody who waits", person.id);
        let fix = "add an \"act\", or a \"how\" to what they do: body, breath, weight, and what causes it";
        finding(Rule::NoActing, (&shot.id, shot.from), message, fix.to_owned())
    })
}

fn crowded(scene: &Scene, shot: &Shot) -> Option<Finding> {
    let counts = scene.cast.iter().map(|person| (person, running(person, shot).filter(|one| fills(one)).count()));
    let (person, count) = counts.max_by_key(|(_, count)| *count)?;
    let needs = f32::from(u16::try_from(count).unwrap_or(u16::MAX)) * BEAT;
    (count > 1 && needs > shot.seconds + 0.01 && allowed(shot, Rule::CrowdedShot)).then(|| {
        let message = format!("{} does {count} things in {:.1} seconds, so some are dropped", person.id, shot.seconds);
        let mut one = finding(
            Rule::CrowdedShot,
            (&shot.id, shot.from),
            message,
            format!("give the shot {needs:.1} seconds, or keep the one thing that matters"),
        );
        (one.measured, one.limit) = (Some(shot.seconds), Some(needs));
        one
    })
}

/// A look and a grip go on beside something else.
const fn fills(action: &Action) -> bool {
    !matches!(action, Action::Look { .. } | Action::Hold { .. } | Action::Turn { .. })
}

/// What somebody does while this shot is filmed.
fn running<'a>(person: &'a Performer, shot: &Shot) -> impl Iterator<Item = &'a Action> {
    let (first, last) = (shot.from, shot.from + shot.seconds);
    person.actions.iter().filter(move |action| {
        let (start, end) = action.time();
        // A sliver of something at a cut is not seen as a thing of its own.
        if end > start { start < last - 0.15 && end > first + 0.15 } else { (first..last).contains(&start) }
    })
}

fn finding(rule: Rule, (who, at): (&str, f32), message: String, fix: String) -> Finding {
    let who = who.to_owned();
    Finding { rule, severity: Severity::Warning, who, at, measured: None, limit: None, message, fix }
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Action, Scene, from_json};

    use super::check;
    use crate::Rule;

    fn acted(does: &str) -> Vec<Rule> {
        rules(|scene| {
            scene.cast[1].actions.push(Action::Act { does: does.to_owned(), start: 8.6, end: 9.0 });
        })
    }

    fn rules(change: impl Fn(&mut Scene)) -> Vec<Rule> {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        change(&mut scene);
        check(&scene).into_iter().map(|finding| finding.rule).collect()
    }

    #[test]
    fn a_body_is_direction_and_a_feeling_is_not() {
        assert_eq!(acted("is very sad"), [Rule::OnlyAFeeling]);
        assert_eq!(acted("swallows, and folds the paper too small"), []);
        assert_eq!(acted("looks up at last, too calm for a man who tells the truth"), []);
    }

    #[test]
    fn a_line_after_the_last_shot_is_found() {
        let late = rules(|scene| {
            scene.cast[0].actions.push(Action::Say {
                line: "Wait.".to_owned(),
                to: None,
                file: None,
                start: 16.8,
                end: 17.6,
                how: None,
            });
        });
        assert_eq!(late, [Rule::NeverFilmed]);
    }

    #[test]
    fn a_word_that_is_played_to_the_letter_is_found() {
        assert_eq!(acted("waits with an outstretched hand by the fire"), [Rule::LiteralWord]);
    }

    #[test]
    fn a_shot_without_direction_and_a_shot_with_too_much_are_found() {
        assert_eq!(rules(|scene| scene.shots[4].story = None), [Rule::NoActing]);
        let crowded = rules(|scene| {
            for start in [8.5, 8.8, 9.1, 9.4] {
                scene.cast[1].actions.push(Action::Act { does: "wipes one palm".to_owned(), start, end: start + 0.3 });
            }
        });
        assert_eq!(crowded, [Rule::CrowdedShot]);
    }
}
