//! The way one person goes over the ground.

use glam::Vec2;
use underpaint_schema::{Action, Pace, Performer};

use crate::joint::{bearing_of, turn_between};
use crate::time::smooth;

/// Seconds that it takes to get up to speed, and to stop: two short steps.
const RAMP: f32 = 0.9;
/// Seconds in which somebody stops or starts to look at something with their whole body.
const TURN: f32 = 0.6;
/// Two walks with no more than this between them, in seconds, are one walk with a corner.
const JOIN: f32 = 0.25;
/// The seconds on each side of a corner in which it is rounded off.
const CORNER: f32 = 0.35;

/// Seconds that a body takes to turn this far. Nobody spins round in half a second.
pub(crate) fn turning(degrees: f32) -> f32 {
    0.4 + degrees.abs() / 140.0
}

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
    /// Seconds to get up to speed, and to stop. None at a corner.
    pub ramps: [f32; 2],
}

impl Walk {
    /// Metres done at this second.
    pub(crate) fn done(&self, time: f32) -> f32 {
        let whole = (self.end - self.start).max(1e-3);
        let gone = (time - self.start).clamp(0.0, whole);
        let [early, late] = self.ramps;
        let speed = self.length / (whole - f32::midpoint(early, late));
        if gone < early {
            speed * gone * gone / (2.0 * early)
        } else if gone <= whole - late {
            speed * (gone - early / 2.0)
        } else {
            let left = whole - gone;
            (speed * left * left / late).mul_add(-0.5, self.length)
        }
    }
}

/// One time that the body turns round.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Turn {
    start: f32,
    seconds: f32,
    to: f32,
}

#[derive(Debug, Clone)]
pub(crate) struct Track {
    at: Vec2,
    facing: f32,
    walks: Vec<Walk>,
    turns: Vec<Turn>,
    looks: Vec<(f32, String)>,
}

impl Track {
    pub(crate) fn new(person: &Performer) -> Self {
        let mut from = Vec2::from(person.at);
        // Each turn: when it is meant to happen, how much of it comes before that, and where to.
        let mut turns: Vec<(f32, f32, f32)> = Vec::new();
        let mut track =
            Self { at: from, facing: person.facing, walks: Vec::new(), turns: Vec::new(), looks: Vec::new() };
        for action in &person.actions {
            match action {
                Action::Walk { to, pace, start, end, .. } => {
                    let to = Vec2::from(*to);
                    let length = from.distance(to);
                    let bearing = bearing_of(to - from);
                    turns.push((*start, 0.55, bearing));
                    let ramp = RAMP.min((end - start).max(0.0) / 3.0);
                    let mut walk =
                        Walk { start: *start, end: *end, from, to, pace: *pace, bearing, length, ramps: [ramp; 2] };
                    if let Some(last) = track.walks.last_mut()
                        && start - last.end < JOIN
                        && turn_between(last.bearing, bearing).abs() < 100.0
                    {
                        (last.ramps[1], last.end, walk.ramps[0]) = (0.0, *start, 0.0);
                    }
                    track.walks.push(walk);
                    from = to;
                }
                Action::Look { at, start, .. } => track.looks.push((*start, at.clone())),
                Action::Turn { to, start, .. } => turns.push((*start, 0.0, *to)),
                // People look at what their hands are about to do.
                Action::Reach { at, start, .. }
                | Action::Strike { at, start, .. }
                | Action::Give { to: at, start, .. } => {
                    track.looks.push((start - TURN, at.clone()));
                }
                Action::Open { prop, start, .. } => track.looks.push((start - TURN, prop.clone())),
                Action::Hold { .. }
                | Action::Pose { .. }
                | Action::Say { .. }
                | Action::Change { .. }
                | Action::Act { .. } => {}
            }
        }
        turns.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut facing = person.facing;
        for (at, early, to) in turns {
            let seconds = turning(turn_between(facing, to));
            track.turns.push(Turn { start: at - early * seconds, seconds, to });
            facing = to;
        }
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
        let corner = self.walks.windows(2).map(|pair| pair[1].start).find(|corner| {
            let joined = self.walks.iter().any(|walk| walk.start.total_cmp(corner).is_eq() && walk.ramps[0] <= 0.0);
            joined && (time - corner).abs() < CORNER
        });
        let Some(corner) = corner else { return self.line(time) };
        let share = (time - corner + CORNER) / (2.0 * CORNER);
        let (from, turn, to) = (self.line(corner - CORNER), self.line(corner), self.line(corner + CORNER));
        from.lerp(turn, share).lerp(turn.lerp(to, share), share)
    }

    /// The place without rounded corners.
    fn line(&self, time: f32) -> Vec2 {
        self.walk(time).map_or(self.at, |walk| walk.from.lerp(walk.to, walk.done(time) / walk.length.max(1e-3)))
    }

    /// The bearing of the body, before it turns to something it looks at.
    pub(crate) fn heading(&self, time: f32) -> f32 {
        self.turns.iter().fold(self.facing, |bearing, turn| {
            let share = smooth((time - turn.start) / turn.seconds);
            turn_between(bearing, turn.to).mul_add(share, bearing)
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

    /// What they look at, and since when.
    pub(crate) fn gaze(&self, time: f32) -> Option<(&str, f32)> {
        let last = self.looks.iter().filter(|(start, _)| *start <= time).max_by(|a, b| a.0.total_cmp(&b.0));
        last.map(|(start, name)| (name.as_str(), time - start))
    }
}
