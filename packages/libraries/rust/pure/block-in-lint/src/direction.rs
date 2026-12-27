//! A check only for a physical promise made by the scene. No guessing from the English or the names.
use block_in_motion::Stage;
use block_in_schema::{Action, Direction, Pace, Pose, Spot};
use glam::Vec3;

use crate::{Finding, Rule, Severity};

fn fault(rule: Rule, who: &str, at: f32, message: String, fix: &str) -> Finding {
    Finding {
        rule,
        who: who.into(),
        severity: Severity::Error,
        at,
        message,
        fix: fix.into(),
        measured: None,
        limit: None,
    }
}

const fn limit(mut finding: Finding, measured: f32, bound: f32) -> Finding {
    finding.measured = Some(measured);
    finding.limit = Some(bound);
    finding
}

fn invalid(name: &str, reason: &str) -> Finding {
    fault(
        Rule::InvalidDirection,
        name,
        0.0,
        format!("cannot check {name}: {reason}"),
        "match the direction to the cast, props, actions and times of this scene",
    )
}

fn missing(name: &str, at: f32) -> Finding {
    fault(
        Rule::MissingLook,
        name,
        at,
        format!("{name} has no description or reference picture"),
        "set look or image, or resolve a library entry",
    )
}

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    if scene.direction.is_empty() {
        return vec![];
    }
    let mut found = Vec::new();
    let has = |text: &Option<String>| text.as_ref().is_some_and(|s| !s.trim().is_empty());
    for person in &scene.cast {
        if !has(&person.look) && !has(&person.image) && !has(&person.face) {
            found.push(missing(&person.id, 0.0));
        }
    }
    for intent in &scene.direction {
        if let Direction::Fixed { what, .. } = intent
            && let Some(prop) = scene.props.iter().find(|p| p.id == *what)
            && !has(&prop.look)
            && !has(&prop.image)
        {
            found.push(missing(what, 0.0));
        }
        if let Some(problem) = judge(stage, intent) {
            found.push(problem);
        }
    }
    found
}

fn judge(stage: &Stage<'_>, intent: &Direction) -> Option<Finding> {
    let scene = stage.scene();
    let who = match intent {
        Direction::Fixed { what, speed } => return fixed(stage, what, *speed),
        Direction::Cast { who, .. }
        | Direction::RunThrough { who, .. }
        | Direction::Assist { who, .. }
        | Direction::Support { who, .. }
        | Direction::Carry { who, .. }
        | Direction::OnCamera { who } => who,
    };
    let Some(person) = scene.cast.iter().find(|p| p.id == *who) else {
        return Some(invalid(who, "expected a cast member, even when drawn as a box"));
    };
    match intent {
        Direction::Fixed { .. } => None,
        Direction::Cast { height, .. } => {
            if *height <= 0.0 {
                return Some(invalid(who, "height must be positive"));
            }
            drift(who, 0.0, person.height, *height)
        }
        Direction::OnCamera { .. } => {
            (!person.actions.iter().any(|a| matches!(a, Action::Say { .. }))).then(|| invalid(who, "no spoken line"))
        }
        Direction::RunThrough { cause, .. } => {
            let Some(event) = scene.causes.iter().find(|c| c.id == *cause) else {
                return Some(invalid(cause, "unknown cause"));
            };
            let until = person
                .actions
                .iter()
                .filter_map(|a| {
                    let Action::Walk { pace: Pace::Run | Pace::Sprint, start, end, .. } = a else { return None };
                    (*start < event.at).then_some(*end)
                })
                .max_by(f32::total_cmp)
                .unwrap_or(0.0);
            let tolerance = 1.0 / f32::from(scene.fps.max(1));
            let gap = event.at - until;
            (gap > tolerance || until <= 0.0).then(|| {
                limit(
                    fault(
                        Rule::EarlyStop,
                        who,
                        until,
                        format!("{who} stops running {gap:.2} s before {cause}"),
                        "extend the run to the cause and keep the same pace",
                    ),
                    gap,
                    tolerance,
                )
            })
        }
        Direction::Assist { by, edge, .. } => {
            let Some(helper) = scene.cast.iter().find(|p| p.id == *by && by != who) else {
                return Some(invalid(by, "expected a different helper"));
            };
            let mut hangs = person
                .actions
                .iter()
                .filter_map(|a| {
                    let Action::Pose { pose: Pose::Hang, on: Some(place), end, .. } = a else { return None };
                    (place == edge).then_some(*end)
                })
                .peekable();
            if hangs.peek().is_none() {
                return Some(invalid(who, "no hang on this edge"));
            }
            for time in hangs {
                let grip = helper.actions.iter().any(|a| {
                    matches!(a, Action::Reach{spot:Spot::Wrist,at,start,end,..}
                    if at==who && *start<=time && *end>time)
                });
                if !grip {
                    return Some(fault(
                        Rule::MissingGrip,
                        by,
                        time,
                        format!("{by} has no grip on {who} at the lift over {edge}"),
                        "reach for their wrist before the hang ends and keep the grip through the lift",
                    ));
                }
            }
            None
        }
        Direction::Support { on, start, end, .. } => along(stage, who, on, [*start, *end], None),
        Direction::Carry { what, start, end, distance, .. } => {
            if *distance <= 0.0 {
                return Some(invalid(what, "carry distance must be positive"));
            }
            along(stage, who, what, [*start, *end], Some(*distance))
        }
    }
}

// Two percent leaves room for rounded dimensions.
fn drift(name: &str, at: f32, value: f32, target: f32) -> Option<Finding> {
    ((target - value).abs() > 0.02 * target).then(|| {
        limit(
            fault(
                Rule::ScaleDrift,
                name,
                at,
                format!("{name} changes size from {target:.2} to {value:.2} m"),
                "keep the same dimensions or declare a transformation by removing the size commitment",
            ),
            value,
            target,
        )
    })
}

fn fixed(stage: &Stage<'_>, what: &str, speed: f32) -> Option<Finding> {
    let scene = stage.scene();
    let Some((index, prop)) = scene.props.iter().enumerate().find(|(_, p)| p.id == what) else {
        return Some(invalid(what, "unknown prop"));
    };
    if speed <= 0.0 {
        return Some(invalid(what, "speed must be positive"));
    }
    for key in &prop.moves {
        if let Some(size) = key.size {
            for (value, target) in size.into_iter().zip(prop.size) {
                if let Some(change) = drift(what, key.time, value, target) {
                    return Some(change);
                }
            }
        }
    }
    let mut last: Option<(f32, Vec3)> = None;
    let mut times: Vec<_> = frames(stage, 0.0, stage.end()).chain(prop.moves.iter().map(|key| key.time)).collect();
    times.sort_by(f32::total_cmp);
    for time in times {
        let centre = stage.at(time).props[index].centre;
        if let Some((then, before)) = last
            && time > then
        {
            let distance = centre.distance(before);
            let measured = distance / (time - then);
            if distance > speed * (time - then) + 0.005 {
                return Some(limit(
                    fault(
                        Rule::PositionJump,
                        what,
                        time,
                        format!("{what} jumps {distance:.2} m in {:.3} s", time - then),
                        "add travel time or correct the positions or speed bound",
                    ),
                    measured,
                    speed,
                ));
            }
        }
        last = Some((time, centre));
    }
    None
}

fn frames(stage: &Stage<'_>, start: f32, end: f32) -> impl Iterator<Item = f32> {
    let fps = f32::from(stage.scene().fps.max(1));
    (0..=u16::MAX).map(move |i| start + f32::from(i) / fps).take_while(move |t| *t < end).chain([end])
}

fn along(stage: &Stage<'_>, who: &str, what: &str, [start, end]: [f32; 2], distance: Option<f32>) -> Option<Finding> {
    let scene = stage.scene();
    if start < 0.0 || end <= start || end > stage.end() + 0.001 {
        return Some(invalid(who, "interval outside the scene"));
    }
    let Some(index) = scene.props.iter().position(|p| p.id == what) else {
        return Some(invalid(what, "unknown prop"));
    };
    for time in frames(stage, start, end) {
        let moment = stage.at(time);
        let Some(body) = moment.people.iter().find(|p| p.id == who) else {
            return Some(invalid(who, "missing body"));
        };
        let solid = &moment.props[index];
        if let Some(bound) = distance {
            let gap = body.marks.chest.distance(solid.centre);
            if gap > bound {
                return Some(limit(
                    fault(
                        Rule::LostCarry,
                        what,
                        time,
                        format!("{what} is {gap:.2} m from {who} before release"),
                        "move it with the carrier until release or change the release time",
                    ),
                    gap,
                    bound,
                ));
            }
        } else {
            let local = solid.local(body.marks.waist);
            let half = solid.size / 2.0;
            let height = local.z - half.z;
            let over = (local.truncate().abs() - half.truncate()).max_element();
            if over > 0.05 || height < -0.1 || height > body.height * 0.65 {
                return Some(fault(
                    Rule::UnsupportedBody,
                    who,
                    time,
                    format!("{who} has no support from {what} beneath the waist"),
                    "keep the waist above the supporting surface or shorten the support interval",
                ));
            }
        }
    }
    None
}
