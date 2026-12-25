//! What has to be the same after a cut: the room, and the things in people's hands.

use underpaint_facts::{behind, seen};
use underpaint_motion::Stage;
use underpaint_schema::{Action, Shot, Size};

use crate::{Finding, Rule, Severity};

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let mut found = unseen(stage);
    found.extend(unknown(stage));
    found
}

fn finding(rule: Rule, (who, at): (&str, f32), message: String, fix: String) -> Finding {
    let who = who.to_owned();
    Finding { rule, severity: Severity::Warning, who, at, measured: None, limit: None, message, fix }
}

/// Changes of a thing that are done outside every picture, and seen in a later one.
fn unseen(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let mut found = Vec::new();
    for person in &scene.cast {
        for action in &person.actions {
            let Action::Change { prop, does, start, end, .. } = action else { continue };
            // The end of it is what tells a viewer that the thing is different now.
            let late = (end - 0.05).max(*start);
            let films = |shot: &&Shot| {
                (shot.from..shot.from + shot.seconds).contains(&late)
                    && seen(stage, shot, late).iter().any(|one| one.name == person.id)
            };
            let later = scene.shots.iter().find(|shot| {
                shot.from + shot.seconds > *end && {
                    let time = shot.seconds.mul_add(0.5, shot.from).max(end + 0.05);
                    seen(stage, shot, time.min(shot.from + shot.seconds)).iter().any(|one| one.name == *prop)
                }
            });
            if let Some(later) = later.filter(|_| !scene.shots.iter().any(|shot| films(&shot)))
                && !later.allow.contains_key(Rule::ChangesUnseen.name())
            {
                let message = format!(
                    "{} \"{does}\" where no shot shows it, so the {prop} is suddenly different in \"{}\"",
                    person.id, later.id
                );
                let fix =
                    format!("do it inside a shot that shows {}, or let that shot last until {end:.1} s", person.id);
                found.push(finding(Rule::ChangesUnseen, (&person.id, *start), message, fix));
            }
        }
    }
    found
}

/// Shots whose walls have no words, in a scene that goes back to the same room.
fn unknown(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    if scene.shots.len() < 2 {
        return Vec::new();
    }
    let close = |shot: &&Shot| !matches!(shot.size, Size::ExtremeClose);
    let shots = scene.shots.iter().filter(close).filter(|shot| shot.image.is_none());
    shots
        .filter(|shot| !shot.allow.contains_key(Rule::UnknownBackground.name()))
        .filter_map(|shot| {
            let all = behind(stage, shot, shot.seconds.mul_add(0.5, shot.from));
            let blank = all.surfaces.iter().find(|(name, share)| {
                let prop = scene.props.iter().find(|prop| prop.id == *name);
                *share > 0.3 && prop.is_some_and(|prop| prop.look.is_none())
            })?;
            let message = format!(
                "\"{}\" fills {:.0}% of the background, and nothing says how it looks",
                blank.0,
                blank.1 * 100.0
            );
            let fix = format!("give \"{}\" a \"look\", or the shot an \"image\" of the place from its camera", blank.0);
            let mut one = finding(Rule::UnknownBackground, (&shot.id, shot.from), message, fix);
            (one.measured, one.limit) = (Some(blank.1), Some(0.3));
            Some(one)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Action, Scene, from_json};

    use super::check;
    use crate::Rule;

    fn letter() -> Scene {
        from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap()
    }

    fn rules(scene: &Scene) -> Vec<Rule> {
        check(&underpaint_motion::Stage::new(scene)).into_iter().map(|one| one.rule).collect()
    }

    #[test]
    fn a_seal_that_breaks_between_two_shots_is_found() {
        let mut scene = letter();
        let shot = scene.shots.iter().find(|shot| shot.id == "denies").unwrap().clone();
        let change = |start: f32| Action::Change {
            prop: "letter".to_owned(),
            does: "breaks the seal".to_owned(),
            front: None,
            look: Some("open".to_owned()),
            start,
            end: start + 0.4,
        };
        scene.shots.retain(|one| one.id == "denies");
        scene.cast[1].actions.push(change(shot.from - 1.0));
        assert_eq!(rules(&scene), [Rule::ChangesUnseen]);
        scene.cast[1].actions.pop();
        scene.cast[1].actions.push(change(shot.from + 0.2));
        assert_eq!(rules(&scene), []);
    }

    #[test]
    fn a_wall_without_words_is_found() {
        let mut scene = letter();
        for prop in &mut scene.props {
            prop.look = None;
        }
        assert!(rules(&scene).contains(&Rule::UnknownBackground));
    }
}
