//! People who run, and what becomes of them. A video model copies an even run and a limp fall faithfully.

use underpaint_schema::{Action, Pace, Performer, Pose, Scene, Shot};

use crate::{Finding, Rule, Severity};

/// Seconds that somebody runs before something has to happen to them. Guides for these models ask for one thing every
/// 2 to 4 seconds.
const EVEN: f32 = 5.0;
/// Seconds after a run in which a body still goes on.
const STILL: f32 = 0.5;

pub(crate) fn check(scene: &Scene) -> Vec<Finding> {
    let falls = scene.cast.iter().flat_map(limp);
    let runs = scene.shots.iter().flat_map(|shot| scene.cast.iter().filter_map(|person| even(person, shot)));
    falls.chain(runs).collect()
}

/// The seconds of each run.
fn runs(person: &Performer) -> impl Iterator<Item = (f32, f32)> {
    person.actions.iter().filter_map(|action| {
        let Action::Walk { pace: Pace::Run, start, end, .. } = action else { return None };
        Some((*start, *end))
    })
}

fn limp(person: &Performer) -> impl Iterator<Item = Finding> {
    let falls = person.actions.iter().filter_map(|action| {
        let Action::Pose { pose: Pose::Lie, on: None, start, .. } = action else { return None };
        Some(*start)
    });
    // Somebody who is hit goes down as they like.
    falls.filter(|time| runs(person).any(|(start, end)| start < *time && *time < end + STILL)).map(|time| Finding {
        rule: Rule::LimpFall,
        severity: Severity::Warning,
        who: person.id.clone(),
        at: time,
        measured: None,
        limit: None,
        message: format!("{} runs, and then lies flat on their back: a model films a doll that is let go", person.id),
        fix: "take a stunt in its place: \"roll\", \"slide\" or \"dive\" to where the body ends, then \"crouch\""
            .to_owned(),
    })
}

/// The first long stretch of a run in this shot in which this person does nothing else.
fn even(person: &Performer, shot: &Shot) -> Option<Finding> {
    if shot.allow.contains_key(Rule::EvenRun.name()) {
        return None;
    }
    let (first, last) = (shot.from, shot.from + shot.seconds);
    // Each new stretch of the way is a corner, and that is something that happens.
    runs(person).find_map(|(start, end)| {
        let (start, end) = (start.max(first), end.min(last));
        let mut times: Vec<f32> = person
            .actions
            .iter()
            .filter(|action| !matches!(action, Action::Walk { .. } | Action::Hold { .. }))
            .map(|action| action.time().0)
            .filter(|time| (start..end).contains(time))
            .collect();
        times.sort_by(f32::total_cmp);
        times.push(end);
        let mut since = start;
        let (from, long) = times.into_iter().find_map(|time| {
            let gap = (since, time - since);
            since = time;
            (gap.1 > EVEN).then_some(gap)
        })?;
        Some(Finding {
            rule: Rule::EvenRun,
            severity: Severity::Warning,
            who: person.id.clone(),
            at: from,
            measured: Some(long),
            limit: Some(EVEN),
            message: format!(
                "{} runs for {long:.1} s and nothing happens to them, so the model films a loop",
                person.id
            ),
            fix: format!(
                "at {:.1} s let them look back, stumble, take a corner or \"act\", with its cause",
                from + long / 2.0
            ),
        })
    })
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Scene, from_json};

    use super::check;
    use crate::Rule;

    fn found(more: &str) -> Vec<Rule> {
        let text = format!(
            r#"{{ "version": 1, "id": "run", "fps": 24, "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0,
            "actions": [ {{ "kind": "walk", "to": [0, 24], "pace": "run", "start": 0, "end": 8 }}{more} ] }} ],
            "shots": [ {{ "id": "runs", "from": 0, "seconds": 11, "of": "red", "size": "full", "lens": 28 }} ] }}"#
        );
        let scene: Scene = from_json(text.as_bytes()).unwrap();
        check(&scene).into_iter().map(|finding| finding.rule).collect()
    }

    #[test]
    fn what_runs_behind_somebody_is_not_in_their_way() {
        // The wolf is where they run at the middle of their way, and behind them at every moment.
        let text = |moves: &str| {
            format!(
                r#"{{ "version": 1, "id": "run", "fps": 24, "props": [ {{ "id": "wolf", "at": [0, 9], "size": [0.6, 1, 1]{moves} }} ],
                "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0,
                "actions": [ {{ "kind": "walk", "to": [0, 24], "pace": "run", "start": 0, "end": 8 }} ] }} ],
                "shots": [ {{ "id": "runs", "from": 0, "seconds": 9, "of": "red", "size": "full", "lens": 28 }} ] }}"#
            )
        };
        let hit = |moves: &str| {
            let scene: Scene = from_json(text(moves).as_bytes()).unwrap();
            crate::lint(&scene).iter().any(|finding| matches!(finding.rule, Rule::WalkThrough | Rule::InsideProp))
        };
        assert!(hit(""));
        let behind = r#", "moves": [ { "time": 0, "at": [0, -4] }, { "time": 9, "at": [0, 20] } ]"#;
        assert!(!hit(behind));
        let through = r#", "moves": [ { "time": 0, "at": [0, 24] }, { "time": 9, "at": [0, 0] } ]"#;
        assert!(hit(through));
    }

    #[test]
    fn a_long_run_needs_something_that_happens() {
        assert_eq!(found(""), [Rule::EvenRun]);
        let act = r#", { "kind": "act", "does": "clips the wall with a shoulder", "start": 4, "end": 4.6 }"#;
        assert_eq!(found(act), []);
    }

    #[test]
    fn a_run_does_not_end_flat_on_the_back() {
        let act = r#", { "kind": "act", "does": "clips the wall", "start": 4, "end": 4.6 }"#;
        let lie = r#", { "kind": "pose", "pose": "lie", "start": 7.9, "end": 11 }"#;
        assert_eq!(found(&format!("{act}{lie}")), [Rule::LimpFall]);
        let roll = r#", { "kind": "stunt", "stunt": "roll", "to": [0, 27], "start": 8, "end": 9.2 }"#;
        assert_eq!(found(&format!("{act}{roll}")), []);
    }
}
