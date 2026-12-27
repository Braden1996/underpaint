//! The way one person goes over the ground.

use block_in_schema::{Action, Ground, Pace, Performer};
use glam::Vec2;

use crate::joint::{bearing_of, turn_between};
use crate::time::smooth;
use crate::tumble::Tumble;

/// Seconds that it takes to get up to speed, and to stop: two short steps.
const RAMP: f32 = 0.9;
/// The same for a sprint, and the seconds on each side of the moment at which a run becomes one.
const DRIVE: f32 = 1.5;
const SHIFT: f32 = 0.65;
/// Seconds in which somebody stops or starts to look at something with their whole body.
const TURN: f32 = 0.6;
/// Two walks with no more than this between them, in seconds, are one walk with a corner.
const JOIN: f32 = 0.25;
/// The seconds on each side of a corner in which it is rounded off.
const CORNER: f32 = 0.35;

/// Seconds in which the head comes back from a glance.
pub(crate) const BACK: f32 = 0.35;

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
    /// Seconds on each side of the corner to the next walk in which it is rounded off. A body that has to get faster needs
    /// longer than one that only turns.
    fn rounded(&self, next: &Self) -> f32 {
        if self.pace == next.pace || ![self.pace, next.pace].contains(&Pace::Sprint) {
            return CORNER;
        }
        SHIFT.min((self.end - self.start) / 2.0).min((next.end - next.start) / 2.0)
    }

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
    pub drag: crate::drag::Travel,
    at: Vec2,
    facing: f32,
    walks: Vec<Walk>,
    turns: Vec<Turn>,
    /// When each look starts, when it ends, and what it goes to.
    looks: Vec<(f32, f32, String)>,
    tumbles: Vec<Tumble>,
}

impl Track {
    /// Already in stride when the scene opens. Do not brake for a floor that has yet to fall.
    pub(crate) fn through(&mut self, at: f32) {
        for walk in &mut self.walks {
            if walk.pace.runs() && walk.start < at && walk.end >= at {
                if walk.start == 0.0 {
                    walk.ramps[0] = 0.0;
                }
                if (walk.end - at).abs() < 0.001 {
                    walk.ramps[1] = 0.0;
                }
            }
        }
    }

    pub(crate) fn new(person: &Performer, cast: &[Performer]) -> Self {
        let mut from = Vec2::from(person.at);
        // Each turn: when it is meant to happen, how much of it comes before that, and where to.
        let mut turns: Vec<(f32, f32, f32)> = Vec::new();
        let mut track = Self {
            drag: crate::drag::Travel::default(),
            at: from,
            facing: person.facing,
            walks: Vec::new(),
            turns: Vec::new(),
            looks: Vec::new(),
            tumbles: Vec::new(),
        };
        for action in &person.actions {
            match action {
                Action::Walk { to, pace, start, end, .. } => {
                    let facing = turns.last().map_or(person.facing, |turn| turn.2);
                    from = track.goes(from, *to, *pace, (*start, *end), &mut turns);
                    if turns.last().is_some_and(|turn| turn_between(facing, turn.2).abs() > 90.0)
                        && crate::drag::backing(person, cast, *start)
                    {
                        turns.pop();
                    }
                }
                // A roll comes out of a run and goes on into the next one.
                Action::Stunt { stunt, to, start, end, .. } => {
                    let length = from.distance(Vec2::from(*to));
                    track.tumbles.push(Tumble { stunt: *stunt, start: *start, end: *end, length });
                    from = track.goes(from, *to, Pace::Run, (*start, *end), &mut turns);
                }
                Action::Look { at, start, end, .. } => {
                    track.looks.push((*start, end.unwrap_or(f32::INFINITY), at.clone()));
                }
                Action::Turn { to, start, .. } => turns.push((*start, 0.0, *to)),
                // People look at what their hands are about to do.
                Action::Reach { at, start, .. }
                | Action::Strike { at, start, .. }
                | Action::Give { to: at, start, .. } => {
                    track.looks.push((start - TURN, f32::INFINITY, at.clone()));
                }
                Action::Open { prop, start, .. } => {
                    track.looks.push((start - TURN, f32::INFINITY, prop.clone()));
                }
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

    /// Adds a straight way, and gives back where it ends. `turns` gets the bearing.
    fn goes(
        &mut self,
        from: Vec2,
        to: Ground,
        pace: Pace,
        (start, end): (f32, f32),
        turns: &mut Vec<(f32, f32, f32)>,
    ) -> Vec2 {
        let to = Vec2::from(to);
        let length = from.distance(to);
        let bearing = bearing_of(to - from);
        turns.push((start, 0.55, bearing));
        let ramp = if pace == Pace::Sprint { DRIVE } else { RAMP }.min((end - start).max(0.0) / 3.0);
        let mut walk = Walk { start, end, from, to, pace, bearing, length, ramps: [ramp; 2] };
        if let Some(last) = self.walks.last_mut()
            && start - last.end < JOIN
            && turn_between(last.bearing, bearing).abs() < 100.0
        {
            (last.ramps[1], last.end, walk.ramps[0]) = (0.0, start, 0.0);
        }
        self.walks.push(walk);
        to
    }

    pub(crate) fn end(&self) -> f32 {
        self.walks.last().map_or(0.0, |walk| walk.end)
    }

    /// The stunt that somebody is in, gets low for, or gets up from.
    pub(crate) fn tumble(&self, time: f32) -> Option<&Tumble> {
        self.tumbles.iter().rev().find(|one| one.start - 0.3 <= time && time <= one.end + 0.8)
    }

    /// The walk that is going on, or the last one that ended.
    pub(crate) fn walk(&self, time: f32) -> Option<&Walk> {
        self.walks.iter().rev().find(|walk| walk.start <= time)
    }

    pub(crate) fn place(&self, time: f32) -> Vec2 {
        self.path(time) + self.drag.offset(time, &self.walks)
    }

    fn path(&self, time: f32) -> Vec2 {
        let corner = self.walks.windows(2).find_map(|pair| {
            let (before, after) = (pair.first()?, pair.last()?);
            let wide = before.rounded(after);
            (after.ramps[0] <= 0.0 && (time - after.start).abs() < wide).then_some((after.start, wide))
        });
        let Some((corner, wide)) = corner else { return self.line(time) };
        let share = (time - corner + wide) / (2.0 * wide);
        let (from, turn, to) = (self.line(corner - wide), self.line(corner), self.line(corner + wide));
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

    /// What they look at, since when, and until when.
    pub(crate) fn gaze(&self, time: f32) -> Option<(&str, f32, f32)> {
        // The eyes need a moment to come back from a glance.
        let gone = |end: f32| end + BACK;
        let now = self.looks.iter().filter(|(start, end, _)| *start <= time && time < gone(*end));
        let (start, end, name) = now.max_by(|a, b| a.0.total_cmp(&b.0))?;
        // After a glance the older look starts again.
        let glances = self.looks.iter().filter(|(other, end, _)| other > start && gone(*end) <= time);
        let since = glances.map(|(_, end, _)| gone(*end)).fold(*start, f32::max);
        Some((name.as_str(), time - since, end - time))
    }
}
