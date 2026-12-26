//! What a body does, in words that a person could play.

use block_in_motion::{Stage, bearing_of, forward, turn_between};
use block_in_schema::{Action, Manner, Pace, Performer, Pose, Stunt};
use glam::Vec2;

/// Which way somebody turns who runs on round a corner, if this is one.
pub(crate) fn corner(person: &Performer, start: f32, to: [f32; 2]) -> Option<&'static str> {
    let (mut from, mut here) = (None, Vec2::from(person.at));
    for action in &person.actions {
        let (Action::Walk { to: next, start: begins, end, .. } | Action::Stunt { to: next, start: begins, end, .. }) =
            action
        else {
            continue;
        };
        if begins.total_cmp(&start).is_ge() {
            break;
        }
        from = (start - end < 0.3).then_some(here);
        here = Vec2::from(*next);
    }
    let turn = turn_between(bearing_of(here - from?), bearing_of(Vec2::from(to) - here));
    (turn.abs() > 35.0).then_some(if turn > 0.0 { "right" } else { "left" })
}

/// Whether what somebody looks at is behind them.
pub(crate) fn behind(stage: &Stage<'_>, person: &Performer, at: &str, time: f32) -> bool {
    let moment = stage.at(time);
    let Some(me) = moment.people.iter().find(|one| one.id == person.id) else { return false };
    let place = moment.people.iter().find(|one| one.id == at).map(|one| one.place);
    let place = place.or_else(|| moment.props.iter().find(|prop| prop.id == at).map(|prop| prop.centre));
    place.is_some_and(|place| (place - me.place).dot(forward(me.facing)) < 0.0)
}

/// A stunt. Each one names the part of the body that goes first and what it touches.
pub(crate) const fn tumbles(stunt: Stunt) -> &'static str {
    match stunt {
        Stunt::Roll => "drops onto one shoulder, rolls sideways along the ground and comes up again",
        Stunt::Slide => {
            "throws both feet out ahead without slowing down, lands on the outside of one thigh and shoots along the ground boots first, leaning far back, the body long and low"
        }
        Stunt::Dive => "dives headlong, lands on both hands and tucks one shoulder under",
        Stunt::Stumble => "catches a foot, pitches forward and saves it with two quick steps",
    }
}

pub(crate) const fn poses(pose: Pose) -> &'static str {
    match pose {
        Pose::Bow => "bows",
        Pose::Crouch => "crouches down",
        Pose::Kneel => "goes down on both knees",
        Pose::Sit => "sits down",
        Pose::Ride => "gets on and rides",
        Pose::Lie => "falls and lies on their back",
        Pose::Prone => "goes flat on their front",
        Pose::Hang => "drops and hangs by both hands",
    }
}

/// The same poses, for somebody who is in them when the shot starts.
pub(crate) const fn rests(pose: Pose) -> &'static str {
    match pose {
        Pose::Bow => "stands bowed",
        Pose::Crouch => "crouches",
        Pose::Kneel => "kneels",
        Pose::Sit => "sits",
        Pose::Ride => "rides",
        Pose::Lie => "lies on their back",
        Pose::Prone => "lies flat on their front, the hips and legs on the floor",
        Pose::Hang => "hangs by both hands",
    }
}

pub(crate) const fn goes(pace: Pace) -> &'static str {
    match pace {
        Pace::Stroll => "strolls",
        Pace::Walk => "walks",
        Pace::Run => "runs",
        Pace::Sprint => "sprints flat out",
    }
}

/// How somebody carries themselves, in words.
pub(crate) const fn carries(manner: Manner) -> Option<&'static str> {
    match manner {
        Manner::Plain => None,
        Manner::Heavy => Some("moves broadly and slowly, as a big body does"),
        Manner::Hurried => Some("leans forward and takes quick steps"),
        Manner::Old => Some("is bent and takes short, careful steps"),
        Manner::Proud => Some("walks with the chest out and the head high"),
        Manner::Sad => Some("walks with the head down and the arms loose"),
        Manner::Angry => Some("moves hard and tense, in anger"),
        Manner::Drunk => Some("is drunk and unsteady, also when standing"),
        Manner::Limping => Some("limps and spares the left leg"),
    }
}
