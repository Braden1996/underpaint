//! Where somebody looks: the eyes and the head go first, and the body follows.

use glam::Vec3;
use underpaint_schema::Performer;

use crate::act::Posture;
use crate::joint::{bearing_of, turn_between};
use crate::time::smooth;
use crate::track::{Track, turning};

/// How far the head turns before the body has to follow, and how far it can turn at all.
const HEAD_EASY: f32 = 35.0;
const HEAD_MOST: f32 = 70.0;
/// Seconds that the head takes, and seconds after which the body follows.
const HEAD: f32 = 0.45;
const LATER: f32 = 0.15;

/// Which way somebody faces and looks.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Attention {
    /// The bearing of the body.
    pub facing: f32,
    /// The bearing of the face.
    pub gaze: f32,
    /// How far the face is up, in radians.
    pub nod: f32,
    /// How completely they look at something, from 0 to 1.
    pub share: f32,
}

/// `look` is the place looked at, and the seconds since it was first looked at.
pub(crate) fn attend(
    person: &Performer,
    track: &Track,
    time: f32,
    posture: &Posture,
    look: Option<(Vec3, f32)>,
) -> Attention {
    let heading = track.heading(time);
    let Some((at, since)) = look else {
        return Attention { facing: heading, gaze: heading, nod: 0.0, share: 0.0 };
    };
    let low = posture.sit.max(posture.kneel).max(posture.lie);
    let eyes = track.place(time).extend(person.height * (0.93 - 0.35 * low));
    let gap = at - eyes;
    let turn = turn_between(heading, bearing_of(gap.truncate()));
    let share = smooth(since / HEAD) * (1.0 - posture.lie);
    let excess = (turn.abs() - HEAD_EASY).max(0.0).copysign(turn);
    let followed = smooth((since - LATER) / turning(excess));
    let body = excess * followed * track.stands(time) * (1.0 - low);
    let head = ((turn - body) * share).clamp(-HEAD_MOST, HEAD_MOST);
    let nod = libm::atan2f(gap.z, gap.truncate().length().max(0.3)).clamp(-0.5, 0.4) * share;
    Attention { facing: heading + body, gaze: heading + body + head, nod, share }
}
