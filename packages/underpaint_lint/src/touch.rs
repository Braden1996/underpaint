//! Hands get where they go, seats are under those who sit, and lines can be said in time.

use glam::Vec2;
use underpaint_motion::{Meeting, Stage, forward};
use underpaint_schema::{Action, Hand, Performer, Pose, Scene};

use crate::{Finding, Rule, Severity};

/// How near a hand has to come, in metres.
const NEAR: f32 = 0.04;
/// How far somebody stands from what they reach for, as a share of their height.
const ARM: f32 = 0.33;
/// The most words that a person says in a second and is still understood.
const FAST: f32 = 3.6;

pub(crate) fn check(scene: &Scene) -> Vec<Finding> {
    let stage = Stage::new(scene);
    let mut found: Vec<Finding> = stage.meetings().iter().filter_map(|meeting| missed(scene, meeting)).collect();
    for person in &scene.cast {
        for action in &person.actions {
            match action {
                Action::Pose { pose: Pose::Sit, on: Some(on), start, .. } => {
                    found.extend(beside(&stage, person, on, *start));
                }
                Action::Say { line, start, end } => found.extend(rushed(person, line, (*start, *end))),
                Action::Give { prop, start, .. } if !holds(person, prop, *start) => found.push(Finding {
                    rule: Rule::NotHeld,
                    severity: Severity::Error,
                    who: person.id.clone(),
                    at: *start,
                    measured: None,
                    limit: None,
                    message: format!("{} gives away \"{prop}\" without holding it", person.id),
                    fix: format!("add a hold of \"{prop}\" that goes on after {start:.1} s"),
                }),
                _ => {}
            }
        }
    }
    found
}

fn holds(person: &Performer, name: &str, time: f32) -> bool {
    person.actions.iter().any(|action| {
        matches!(action, Action::Hold { prop, start, end, .. } if prop == name && *start <= time && time <= *end)
    })
}

fn missed(scene: &Scene, meeting: &Meeting) -> Option<Finding> {
    if meeting.gap <= NEAR {
        return None;
    }
    let height = scene.cast.iter().find(|person| person.id == meeting.who)?.height;
    let away = (meeting.from - meeting.to).normalize_or(Vec2::NEG_Y);
    let stand = meeting.to + away * (ARM * height);
    let hand = if meeting.hand == Hand::Left { "left" } else { "right" };
    let near = stand.distance(meeting.from) < 0.12;
    Some(Finding {
        rule: Rule::OutOfReach,
        severity: Severity::Error,
        who: meeting.who.clone(),
        at: meeting.time,
        measured: Some(meeting.gap),
        limit: Some(NEAR),
        message: format!("the {hand} hand stops {:.2} m short of \"{}\"", meeting.gap, meeting.what),
        fix: if near {
            "face it, use the other hand, or crouch or kneel first".to_owned()
        } else {
            format!("stand at [{:.2}, {:.2}] by then", stand.x, stand.y)
        },
    })
}

fn beside(stage: &Stage<'_>, person: &Performer, on: &str, start: f32) -> Option<Finding> {
    let moment = stage.at(start + 1.0);
    let seat = moment.props.iter().find(|prop| prop.id == on)?;
    let figure = moment.people.iter().find(|figure| figure.id == person.id)?;
    let hips = figure.bones.first()?.from;
    let local = seat.local(hips).abs();
    let over = local.x <= seat.size.x / 2.0 && local.y <= seat.size.y / 2.0;
    // Backs the person up to the seat, in the direction in which they already face.
    let stand = seat.centre.truncate() + forward(figure.facing).truncate() * (0.25 * person.height);
    (!over).then(|| Finding {
        rule: Rule::MissesSeat,
        severity: Severity::Error,
        who: person.id.clone(),
        at: start,
        measured: None,
        limit: None,
        message: format!("{} sits down beside \"{on}\" and not on it", person.id),
        fix: format!("stand at [{:.2}, {:.2}], with the seat behind the knees", stand.x, stand.y),
    })
}

fn rushed(person: &Performer, line: &str, (start, end): (f32, f32)) -> Option<Finding> {
    let words = line.split_whitespace().count();
    let words = f32::from(u16::try_from(words).unwrap_or(u16::MAX));
    let speed = words / (end - start).max(0.1);
    (speed > FAST).then(|| Finding {
        rule: Rule::RushedLine,
        severity: Severity::Warning,
        who: person.id.clone(),
        at: start,
        measured: Some(speed),
        limit: Some(FAST),
        message: format!("{words:.0} words in {:.1} s is {speed:.1} words a second", end - start),
        fix: format!("end the line at {:.1} s, or cut words", start + words / 2.8),
    })
}
