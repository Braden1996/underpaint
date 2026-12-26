//! First the cause, then what follows from it. Nobody reacts to what has not happened yet, and nobody lets it pass.

use block_in_motion::Stage;
use block_in_schema::{Action, Cause, Performer};
use glam::Vec3;

use crate::{Finding, Rule, Severity};

/// Seconds that a body needs before it moves after a push or a shock.
const NOTICE: f32 = 0.1;
/// What starts this long before a cause belongs to something else.
const EARLY: f32 = 0.6;
/// Seconds in which an answer has to come.
const LATE: f32 = 1.5;
/// Degrees that a floor may lean before gravity does, so that rounding is no fault.
const LEAN: f32 = 6.0;
/// Metres from the nearest hand or foot to a thing that somebody kicks or pulls.
const REACH: f32 = 0.75;

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let mut found = Vec::new();
    for cause in &scene.causes {
        found.extend(order(&scene.causes, cause));
        found.extend(far(stage, cause));
        let people = scene.cast.iter().filter(|person| cause.answers.contains(&person.id));
        found.extend(people.filter_map(|person| answers(cause, person)));
        if cause.gravity.is_some() {
            found.extend(scene.cast.iter().filter_map(|person| leans(stage, cause, person)));
        }
    }
    found
}

fn finding(
    rule: Rule,
    severity: Severity,
    who: &str,
    (at, by, limit): (f32, f32, f32),
    message: String,
    fix: String,
) -> Finding {
    Finding { rule, severity, who: who.to_owned(), at, measured: Some(by), limit: Some(limit), message, fix }
}

/// A cause that comes before its own cause.
fn order(all: &[Cause], cause: &Cause) -> Option<Finding> {
    let first = all.iter().find(|one| Some(&one.id) == cause.after.as_ref()).filter(|first| first.at > cause.at)?;
    let message =
        format!("\"{}\" follows from \"{}\", and comes {:.2} s before it", cause.id, first.id, first.at - cause.at);
    let fix = format!("move \"{}\" to {:.2} s or later", cause.id, first.at + NOTICE);
    Some(finding(Rule::BeforeItsCause, Severity::Error, &cause.id, (cause.at, first.at - cause.at, 0.0), message, fix))
}

/// What somebody does by themselves. A line or a breath may well start just before.
const fn starts(action: &Action) -> Option<f32> {
    match action {
        Action::Walk { start, .. }
        | Action::Stunt { start, .. }
        | Action::Look { start, .. }
        | Action::Turn { start, .. }
        | Action::Reach { start, .. }
        | Action::Strike { start, .. }
        | Action::Open { start, .. }
        | Action::Pose { start, .. }
        | Action::Act { start, .. } => Some(*start),
        Action::Hold { .. } | Action::Give { .. } | Action::Change { .. } | Action::Say { .. } => None,
    }
}

/// Somebody who reacts too early, or not at all.
fn answers(cause: &Cause, person: &Performer) -> Option<Finding> {
    let times = || person.actions.iter().filter_map(starts);
    // Whoever does it themselves has to start before it.
    let early = times().find(|time| (cause.at - EARLY..cause.at + NOTICE - 0.01).contains(time) && *time > 0.0);
    if let Some(time) = early.filter(|_| cause.by.as_ref() != Some(&person.id)) {
        let (by, when) = (cause.at + NOTICE - time, cause.at + 0.2);
        let gap = if time < cause.at {
            format!("{:.2} s before", cause.at - time)
        } else {
            "at the very moment of".to_owned()
        };
        let message =
            format!("{} does something new {gap} \"{}\", as if they knew: {}", person.id, cause.id, cause.does);
        let fix = format!("start it at {when:.2} s, 0.2 s after the cause: a body needs 0.1 to 0.2 s to notice");
        return Some(finding(Rule::BeforeItsCause, Severity::Error, &person.id, (time, by, 0.0), message, fix));
    }
    let late = times().any(|time| (cause.at..=cause.at + LATE).contains(&time));
    (!late).then(|| {
        let message = format!("{} does nothing about \"{}\": {}", person.id, cause.id, cause.does);
        let fix = format!(
            "from {:.2} s on let them do something that costs them: a faster run, a stumble, a look right behind, a turn to the other one",
            cause.at + 0.2
        );
        finding(Rule::DoesNotReact, Severity::Warning, &person.id, (cause.at, LATE, LATE), message, fix)
    })
}

/// Somebody who kicks or pulls a thing that is out of their reach.
fn far(stage: &Stage<'_>, cause: &Cause) -> Option<Finding> {
    let (by, of) = (cause.by.as_ref()?, cause.of.as_ref()?);
    let moment = stage.at(cause.at);
    let person = moment.people.iter().find(|person| person.id == *by)?;
    let near = |place: Vec3| {
        let prop = moment.props.iter().find(|prop| prop.id == *of);
        let body = || moment.people.iter().find(|other| other.id == *of).map(|other| other.marks.chest.distance(place));
        prop.map(|prop| (prop.local(place).abs() - prop.size / 2.0).max(Vec3::ZERO).length()).or_else(body)
    };
    let gap = person.bones.iter().flat_map(|bone| [bone.from, bone.to]).filter_map(near).fold(f32::INFINITY, f32::min);
    (gap.is_finite() && gap > REACH).then(|| {
        let message = format!("{by} is {gap:.2} m from \"{of}\" when they do it: {}", cause.does);
        let fix = format!("bring {by} to \"{of}\" by {:.2} s, or let something nearer do it", cause.at);
        finding(Rule::OutOfReach, Severity::Error, by, (cause.at, gap, REACH), message, fix)
    })
}

/// Somebody whose floor turns before gravity does.
fn leans(stage: &Stage<'_>, cause: &Cause, person: &Performer) -> Option<Finding> {
    let raft = person.on.as_ref()?;
    let over = cause.gravity.map_or(0.0, |pull| pull.over).max(0.2);
    let ups = |time: f32| {
        let own = stage.at(time).props.into_iter().find(|prop| prop.id == *raft)?.axes[2];
        Some((own, -stage.pull(time).normalize_or(Vec3::NEG_Z)))
    };
    let (own, real) = ups(cause.at - 1.0)?;
    let turned = |from: Vec3, to: Vec3| libm::acosf(from.dot(to).clamp(-1.0, 1.0)).to_degrees();
    let looks = (0_u8..=16).map(|look| f32::from(look) / 16.0 * (over + 0.5) + cause.at - 0.5);
    let early = looks.filter_map(|time| {
        let (now, down) = ups(time)?;
        Some((time, turned(own, now) - turned(real, down)))
    });
    let (time, by) = early.max_by(|a, b| a.1.total_cmp(&b.1)).filter(|(_, by)| *by > LEAN)?;
    let message = format!(
        "{} is turned {by:.0} degrees farther than gravity at {time:.2} s, and so leans before the room does",
        person.id
    );
    let fix = format!(
        "let the floor under them follow gravity: take it from `tipping([{}], ...)`, which is 0.15 s behind gravity",
        cause.id
    );
    Some(finding(Rule::BeforeItsCause, Severity::Error, &person.id, (time, by, LEAN), message, fix))
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::{Scene, from_json};

    use super::check;
    use crate::Rule;

    fn found(actions: &str, cause: &str) -> Vec<Rule> {
        let text = format!(
            r#"{{ "version": 1, "id": "shock", "fps": 24, "props": [ {{ "id": "wedge", "at": [0.4, 3], "size": [0.3, 0.3, 0.3], "body": {{}} }} ],
            "causes": [ {{ "id": "bang", "at": 3, "does": "a shot rings out"{cause} }} ],
            "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "actions": [ {actions} ] }} ],
            "shots": [ {{ "id": "all", "from": 0, "seconds": 6, "of": "red", "size": "wide", "lens": 28 }} ] }}"#
        );
        let scene: Scene = from_json(text.as_bytes()).unwrap();
        check(&Stage::new(&scene)).into_iter().map(|finding| finding.rule).collect()
    }

    fn runs(start: f32) -> String {
        format!(r#"{{ "kind": "walk", "to": [0, 9], "pace": "run", "start": {start}, "end": {} }}"#, start + 2.5)
    }

    #[test]
    fn nobody_runs_from_a_shot_before_it_and_somebody_has_to_run() {
        let answers = r#", "answers": ["red"]"#;
        assert_eq!(found(&runs(2.8), answers), [Rule::BeforeItsCause]);
        assert_eq!(found(&runs(3.0), answers), [Rule::BeforeItsCause]);
        assert_eq!(found(&runs(3.2), answers), []);
        assert_eq!(found("", answers), [Rule::DoesNotReact]);
        assert_eq!(found("", ""), []);
    }

    #[test]
    fn a_kick_needs_somebody_who_is_near() {
        let kick = r#", "by": "red", "of": "wedge""#;
        assert_eq!(found("", kick), [Rule::OutOfReach]);
        let there = r#"{ "kind": "walk", "to": [0, 2.8], "pace": "walk", "start": 0, "end": 2.4 }"#;
        assert_eq!(found(there, kick), []);
    }
}
