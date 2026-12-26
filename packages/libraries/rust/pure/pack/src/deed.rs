//! One thing that somebody does, and how much it matters.

use block_in_schema::{Action, Pace, Pose, Scene, Shot, Spot};
use serde::Serialize;

use crate::deeds::stop;
use crate::words::clock;

/// What a film crew calls it. All four together are the action of a scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Craft {
    /// Where somebody goes and how they stand: walks, turns, sits down.
    Blocking,
    /// What hands do with things and people.
    Business,
    /// Looks, faces and bodies.
    Performance,
    Dialogue,
}

impl Craft {
    pub(crate) const fn of(action: &Action) -> Self {
        match action {
            Action::Walk { .. } | Action::Stunt { .. } | Action::Turn { .. } | Action::Pose { .. } => Self::Blocking,
            Action::Hold { .. }
            | Action::Reach { .. }
            | Action::Give { .. }
            | Action::Strike { .. }
            | Action::Open { .. }
            | Action::Change { .. } => Self::Business,
            Action::Look { .. } | Action::Act { .. } => Self::Performance,
            Action::Say { .. } => Self::Dialogue,
        }
    }
}

/// One thing that somebody does in the picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Deed {
    /// Their name, as a reader would write it.
    pub who: String,
    /// "walks up to Wren, slowly": what they do, and then how.
    pub does: String,
    pub craft: Craft,
    /// The words of a spoken line.
    pub line: Option<String>,
    /// The scene's clock. A thing that is done at once has no end.
    pub start: f32,
    pub end: Option<f32>,
    /// How much the film loses without it. From `MINE` on it stays, whatever the length of the words.
    pub(crate) weight: u8,
    /// The pace of a walk.
    pub(crate) pace: Option<Pace>,
}

impl Deed {
    /// With the seconds of the finished film, for somebody who looks at a take.
    pub(crate) fn timed(&self, shot: &Shot, film: f32) -> String {
        // No earlier and no later than the shot.
        let at = |time: f32| clock(time.clamp(shot.from, shot.from + shot.seconds) - shot.from + film);
        let when = self.end.map_or_else(
            || format!("At {} seconds", at(self.start)),
            |end| format!("From {} to {} seconds", at(self.start), at(end)),
        );
        format!("{when} {} {}{}", self.who, self.does, stop(&self.does))
    }
}

/// The least weight of what a person wrote for the film: a line, an act, how something is done. A machine may leave out
/// its own words, and never these.
pub(crate) const MINE: u8 = 8;

/// How much the film loses when nobody tells the model about it.
pub(crate) fn weight(scene: &Scene, action: &Action) -> u8 {
    match action {
        Action::Say { .. } => MINE + 2,
        // These change the story: something is hit, given, opened or fallen over.
        // And without the hands on an edge or a wrist, a model films somebody who floats beside the wall.
        Action::Strike { .. }
        | Action::Give { .. }
        | Action::Open { .. }
        | Action::Stunt { .. }
        | Action::Pose { pose: Pose::Hang, .. }
        | Action::Reach { spot: Spot::Wrist, .. } => MINE + 1,
        Action::Pose { pose: Pose::Prone, on: Some(_), .. } => MINE,
        _ if action.told().is_some() => MINE,
        Action::Act { .. } | Action::Change { .. } => MINE,
        Action::Pose { pose: Pose::Crouch | Pose::Bow, .. } => MINE - 2,
        // Whoever sits, kneels or falls ends somewhere else than they began.
        Action::Reach { .. } | Action::Pose { .. } => MINE - 1,
        Action::Hold { .. } => MINE - 3,
        Action::Turn { .. } => MINE - 4,
        Action::Look { at, .. } if scene.cast.iter().any(|person| person.id == *at) => MINE - 4,
        Action::Look { .. } => MINE - 5,
        // The guide shows where everybody goes.
        Action::Walk { .. } => MINE - 6,
    }
}
