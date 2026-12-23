//! A foot that carries weight stays where it is.
//!
//! A recording goes a little faster or slower than the scene, so its feet would slide. While a
//! foot is down it is held in one place, and the difference is made up while it is in the air.

use glam::Vec3;
use underpaint_bank::{Joint, Pose};

use crate::choose::whole;
use crate::course::Course;
use crate::take::both;
use crate::time::smooth;

/// The heights of the ankle and of the ball of a foot that is flat on the ground.
const ANKLE: f32 = 0.066;
const BALL: f32 = 0.011;
/// How far a foot may be held back before it has to let go, as a share of the height. A body that
/// goes on takes its foot along, and does not fall into a split.
const HELD: f32 = 0.13;
/// The shortest time for which a foot counts as down, in beats.
const SHORT: usize = 3;
/// Beats that a foot stays up after it had to let go.
const SWING: usize = 5;

/// Both feet on the stage, in metres. The left one is first.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Feet {
    pub ankles: [Vec3; 2],
    pub balls: [Vec3; 2],
    /// How far the foot that was moved most was moved from where the recording has it.
    pub pulled: f32,
}

pub(crate) fn plant(course: &Course, poses: &[Pose], down: &[[[bool; 2]; 2]]) -> Vec<Feet> {
    let tall = course.tall;
    let mut feet: Vec<Feet> = poses
        .iter()
        .zip(&course.beats)
        .map(|(pose, beat)| Feet {
            ankles: both(beat.place, beat.facing, tall, pose, Joint::Ankle),
            balls: both(beat.place, beat.facing, tall, pose, Joint::Ball),
            pulled: 0.0,
        })
        .collect();
    for side in 0..2 {
        let carries: Vec<[bool; 2]> = down.iter().map(|feet| feet[side]).collect();
        let places: Vec<[Vec3; 2]> = feet.iter().map(|feet| [feet.ankles[side], feet.balls[side]]).collect();
        let shifts = shifts(&places, &stands(&carries, &places, tall), tall);
        for (feet, shift) in feet.iter_mut().zip(shifts) {
            feet.ankles[side] += shift;
            feet.balls[side] += shift;
            // No part of a foot goes into the ground.
            feet.ankles[side].z = feet.ankles[side].z.max(ANKLE * 0.9 * tall);
            feet.balls[side].z = feet.balls[side].z.max(BALL * tall);
            feet.pulled = feet.pulled.max(shift.truncate().length());
        }
    }
    feet
}

/// A time for which a foot is down: its beats, and at each the part that stays in place.
struct Stand {
    first: usize,
    /// 0 for the heel and 1 for the ball.
    parts: Vec<usize>,
}

fn stands(carries: &[[bool; 2]], places: &[[Vec3; 2]], tall: f32) -> Vec<Stand> {
    let mut found: Vec<Stand> = Vec::new();
    let mut open: Option<Stand> = None;
    let (mut slid, mut wait) = (Vec3::ZERO, 0);
    for beat in 0..=carries.len() {
        // One beat in the air between two on the ground is noise in the recording.
        let here = carries.get(beat).copied().unwrap_or_default();
        let around = beat > 0 && beat + 1 < carries.len() && carries[beat - 1] != [false; 2];
        let here = if here == [false; 2] && around { carries[beat + 1] } else { here };
        if here == [false; 2] || beat < wait {
            found.extend(open.take().filter(|stand| stand.parts.len() >= SHORT));
            continue;
        }
        let stand = open.get_or_insert_with(|| {
            slid = Vec3::ZERO;
            Stand { first: beat, parts: Vec::new() }
        });
        let before = stand.parts.last().copied().unwrap_or(0);
        let part = if here[before] { before } else { 1 - before };
        if !stand.parts.is_empty() {
            slid += places[beat][part] - places[beat - 1][part];
        }
        stand.parts.push(part);
        if slid.truncate().length() > HELD * tall {
            found.extend(open.take().filter(|stand| stand.parts.len() >= SHORT));
            wait = beat + SWING;
        }
    }
    found
}

/// How far the foot is moved at each beat.
fn shifts(places: &[[Vec3; 2]], stands: &[Stand], tall: f32) -> Vec<Vec3> {
    let mut shifts = vec![Vec3::ZERO; places.len()];
    for stand in stands {
        let mut shift = Vec3::ZERO;
        let mut sum = Vec3::ZERO;
        for (index, part) in stand.parts.iter().enumerate() {
            let beat = stand.first + index;
            if index > 0 {
                shift -= places[beat][*part] - places[beat - 1][*part];
            }
            shift.z = [ANKLE, BALL][*part] * tall - places[beat][*part].z;
            shifts[beat] = shift;
            sum += shift;
        }
        // The place is the one that the recording has in the middle of the stand.
        let middle = (sum / whole(stand.parts.len())).with_z(0.0);
        for shift in &mut shifts[stand.first..stand.first + stand.parts.len()] {
            *shift -= middle;
        }
    }
    let end = |stand: &Stand| stand.first + stand.parts.len() - 1;
    for pair in stands.windows(2) {
        let (from, to) = (end(&pair[0]), pair[1].first);
        for beat in from + 1..to {
            let share = smooth(whole(beat - from) / whole(to - from));
            shifts[beat] = shifts[from].lerp(shifts[to], share);
            // A foot that goes somewhere is lifted, also for a small step.
            let gone = |from: usize, to: usize| {
                (places[to][1] + shifts[to] - places[from][1] - shifts[from]).truncate().length()
            };
            let arc = 4.0 * share * (1.0 - share) * smooth(gone(from, to) / (0.12 * tall));
            let low = places[beat][0].z.min(places[beat][1].z + (ANKLE - BALL) * tall) + shifts[beat].z;
            shifts[beat].z += ((ANKLE + 0.022 * arc) * tall - low).max(0.0);
        }
    }
    if let (Some(first), Some(last)) = (stands.first(), stands.last()) {
        let (start, stop) = (first.first, end(last));
        let (early, late) = (shifts[start], shifts[stop]);
        shifts[..start].fill(early);
        shifts[stop + 1..].fill(late);
    }
    shifts
}
