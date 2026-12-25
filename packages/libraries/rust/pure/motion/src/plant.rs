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
}

pub(crate) fn plant(course: &Course, poses: &[Pose], down: &[[[bool; 2]; 2]]) -> Vec<Feet> {
    let tall = course.tall;
    let mut feet: Vec<Feet> = poses
        .iter()
        .zip(&course.beats)
        .map(|(pose, beat)| Feet {
            ankles: both(beat.place, beat.facing, tall, pose, Joint::Ankle),
            balls: both(beat.place, beat.facing, tall, pose, Joint::Ball),
        })
        .collect();
    for side in 0..2 {
        let carries: Vec<[bool; 2]> = down.iter().map(|feet| feet[side]).collect();
        let places: Vec<[Vec3; 2]> = feet.iter().map(|feet| [feet.ankles[side], feet.balls[side]]).collect();
        let shifts = shifts(&places, &stands(&carries, &places, tall), tall);
        for (feet, shift) in feet.iter_mut().zip(shifts) {
            let long = feet.ankles[side].distance(feet.balls[side]);
            feet.ankles[side] += shift[0];
            feet.balls[side] += shift[1];
            // A foot keeps its length. The ball stays, and the heel gives way.
            let back = (feet.ankles[side] - feet.balls[side]).normalize_or(Vec3::Z);
            feet.ankles[side] = feet.balls[side] + back * long;
            // No part of a foot goes into the ground.
            feet.ankles[side].z = feet.ankles[side].z.max(ANKLE * 0.9 * tall);
            feet.balls[side].z = feet.balls[side].z.max(BALL * tall);
        }
    }
    feet
}

/// A time for which a foot is down: its first beat, and which parts carry weight at each beat, the
/// heel and the ball.
struct Stand {
    first: usize,
    parts: Vec<[bool; 2]>,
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
        if !stand.parts.is_empty() {
            let part = usize::from(!here[0]);
            slid += places[beat][part] - places[beat - 1][part];
        }
        stand.parts.push(here);
        if slid.truncate().length() > HELD * tall {
            found.extend(open.take().filter(|stand| stand.parts.len() >= SHORT));
            wait = beat + SWING;
        }
    }
    found
}

/// How far the heel and the ball are moved at each beat.
fn shifts(places: &[[Vec3; 2]], stands: &[Stand], tall: f32) -> Vec<[Vec3; 2]> {
    let mut shifts = vec![[Vec3::ZERO; 2]; places.len()];
    for stand in stands {
        let mut shift = [Vec3::ZERO; 2];
        let mut sum = Vec3::ZERO;
        for (index, down) in stand.parts.iter().enumerate() {
            let beat = stand.first + index;
            let before = shift;
            for part in (0..2).filter(|part| index > 0 && down[*part]) {
                shift[part] -= places[beat][part] - places[beat - 1][part];
            }
            for part in (0..2).filter(|part| down[*part]) {
                shift[part].z = [ANKLE, BALL][part] * tall - places[beat][part].z;
            }
            // The part that is up goes along with the one that is down.
            for part in (0..2).filter(|part| !down[*part]) {
                let other = 1 - part;
                shift[part] = (shift[part] + shift[other] - before[other]).with_z(shift[other].z);
            }
            shifts[beat] = shift;
            sum += shift[1];
        }
        // The place is the one that the recording has in the middle of the stand.
        let middle = (sum / whole(stand.parts.len())).with_z(0.0);
        for shift in &mut shifts[stand.first..stand.first + stand.parts.len()] {
            *shift = shift.map(|part| part - middle);
        }
    }
    let end = |stand: &Stand| stand.first + stand.parts.len() - 1;
    for pair in stands.windows(2) {
        let (from, to) = (end(&pair[0]), pair[1].first);
        for beat in from + 1..to {
            let share = smooth(whole(beat - from) / whole(to - from));
            shifts[beat] = [0, 1].map(|part| shifts[from][part].lerp(shifts[to][part], share));
            // A foot that goes somewhere is lifted, also for a small step.
            let gone = |from: usize, to: usize| {
                (places[to][1] + shifts[to][1] - places[from][1] - shifts[from][1]).truncate().length()
            };
            let arc = 4.0 * share * (1.0 - share) * smooth(gone(from, to) / (0.045 * tall));
            let [ankle, ball] = [0, 1].map(|part| places[beat][part].z + shifts[beat][part].z);
            let up = ((ANKLE + 0.022 * arc) * tall - ankle.min(ball + (ANKLE - BALL) * tall)).max(0.0);
            shifts[beat] = shifts[beat].map(|part| part + Vec3::Z * up);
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
