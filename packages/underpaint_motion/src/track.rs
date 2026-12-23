//! The way one person goes over the ground.

use glam::Vec2;
use underpaint_schema::{Action, Pace, Performer};

use crate::joint::{bearing_of, turn_between};
use crate::time::smooth;

/// Seconds that it takes to get up to speed, and to stop.
const RAMP: f32 = 0.45;
/// Seconds that a turn of the body takes.
const TURN: f32 = 0.6;

/// One straight walk.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Walk {
    pub start: f32,
    pub end: f32,
    pub from: Vec2,
    pub to: Vec2,
    pub pace: Pace,
    pub bearing: f32,
    pub length: f32,
}

impl Walk {
    /// Metres done at this second.
    pub(crate) fn done(&self, time: f32) -> f32 {
        let whole = (self.end - self.start).max(1e-3);
        let gone = (time - self.start).clamp(0.0, whole);
        let ramp = RAMP.min(whole / 4.0);
        let speed = self.length / (whole - ramp);
        if gone < ramp {
            speed * gone * gone / (2.0 * ramp)
        } else if gone < whole - ramp {
            speed * (gone - ramp / 2.0)
        } else {
            let left = whole - gone;
            (speed * left * left / ramp).mul_add(-0.5, self.length)
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Track {
    at: Vec2,
    facing: f32,
    walks: Vec<Walk>,
    /// Each time the body turns: the middle of the turn, and the bearing after it.
    turns: Vec<(f32, f32)>,
    looks: Vec<(f32, String)>,
}

impl Track {
    pub(crate) fn new(person: &Performer) -> Self {
        let mut from = Vec2::from(person.at);
        let mut track =
            Self { at: from, facing: person.facing, walks: Vec::new(), turns: Vec::new(), looks: Vec::new() };
        for action in &person.actions {
            match action {
                Action::Walk { to, pace, start, end } => {
                    let to = Vec2::from(*to);
                    let length = from.distance(to);
                    let bearing = bearing_of(to - from);
                    track.turns.push((*start, bearing));
                    track.walks.push(Walk { start: *start, end: *end, from, to, pace: *pace, bearing, length });
                    from = to;
                }
                Action::Look { at, start } => track.looks.push((*start, at.clone())),
                Action::Turn { to, start } => track.turns.push((start + TURN / 2.0, *to)),
                // People look at what their hands are about to do.
                Action::Reach { at, start, .. }
                | Action::Strike { at, start, .. }
                | Action::Give { to: at, start, .. } => {
                    track.looks.push((start - TURN, at.clone()));
                }
                Action::Open { prop, start, .. } => track.looks.push((start - TURN, prop.clone())),
                Action::Hold { .. } | Action::Pose { .. } | Action::Say { .. } => {}
            }
        }
        track.turns.sort_by(|a, b| a.0.total_cmp(&b.0));
        track
    }

    pub(crate) fn end(&self) -> f32 {
        self.walks.last().map_or(0.0, |walk| walk.end)
    }

    /// The walk that is going on, or the last one that ended.
    pub(crate) fn walk(&self, time: f32) -> Option<&Walk> {
        self.walks.iter().rev().find(|walk| walk.start <= time)
    }

    pub(crate) fn place(&self, time: f32) -> Vec2 {
        self.walk(time).map_or(self.at, |walk| walk.from.lerp(walk.to, walk.done(time) / walk.length.max(1e-3)))
    }

    /// The bearing of the body, before it turns to something it looks at.
    pub(crate) fn heading(&self, time: f32) -> f32 {
        self.turns.iter().fold(self.facing, |bearing, (middle, to)| {
            let share = smooth((time - middle + TURN / 2.0) / TURN);
            turn_between(bearing, *to).mul_add(share, bearing)
        })
    }

    /// 0 in the middle of a walk, 1 when standing still.
    pub(crate) fn stands(&self, time: f32) -> f32 {
        let busy = self.walks.iter().map(|walk| {
            let into = smooth((time - walk.start + TURN) / TURN);
            let out = smooth((time - walk.end) / TURN);
            into * (1.0 - out)
        });
        1.0 - busy.fold(0.0, f32::max)
    }

    /// What they look at, and how completely they have turned to it.
    pub(crate) fn gaze(&self, time: f32) -> Option<(&str, f32)> {
        let last = self.looks.iter().filter(|(start, _)| *start <= time).max_by(|a, b| a.0.total_cmp(&b.0));
        last.map(|(start, name)| (name.as_str(), smooth((time - start) / TURN)))
    }
}
