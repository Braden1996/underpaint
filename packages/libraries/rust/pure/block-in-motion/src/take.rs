//! One person's movement through the whole scene, put together from recordings.

use block_in_bank::{Joint, Pose, RATE};
use glam::{Vec2, Vec3};

use crate::choose::{HOLD, Moment, choose, whole};
use crate::course::Course;
use crate::joint::{forward, right_of};
use crate::locomotion::Gait;
use crate::plant::{Feet, plant};
use crate::sprint::sprint;
use crate::time::smooth;

/// Beats in which a body goes over from one recording to another.
const BLEND: usize = 9;

/// The body at every beat, and where the feet are on the stage.
#[derive(Debug, Clone)]
pub(crate) struct Take {
    pub(crate) plants: Vec<[Option<crate::stance::Plant>; 2]>,
    poses: Vec<Pose>,
    feet: Vec<Feet>,
    gait: Option<Gait>,
    /// How far each chosen recording is from the way of the scene.
    astray: Vec<f32>,
}

/// A body at one moment, in metres. Places are on the stage, except where it says otherwise.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Recorded {
    /// As recorded: from the ground under the person and the way they face, as shares of the height.
    pub pose: Pose,
    pub feet: Feet,
    /// Share of a solved stride in the blend with the recording.
    pub stride: f32,
}

impl crate::Stage<'_> {
    /// How far any recording is from the way that this person goes between two seconds, and when
    /// most. 0 is a way that people go, and from 1 on nobody goes like that.
    pub fn strain(&self, name: &str, start: f32, end: f32) -> Option<(f32, f32)> {
        let index = self.scene.cast.iter().position(|person| person.id == name)?;
        self.takes.get(index).map(|take| take.strain(start, end))
    }
}

impl Take {
    pub(crate) fn new(
        course: &Course,
        manner: u8,
        person: usize,
        stride: bool,
        track: &crate::track::Track,
        protect: &[[f32; 2]],
    ) -> Self {
        let mut chosen = choose(course, manner, person);
        let (mut poses, mut down) = blend(&chosen, course.beats.len());
        sprint(course, person, &mut poses, &mut down);
        let mut feet = plant(course, &poses, &down);
        let gait = stride.then(|| Gait::new(course, person, track, protect, &down));
        if let Some(gait) = &gait {
            // Keep the original recordings through stunts and stops. For the moving
            // body, find a recording from which the new stride can take over.
            if let Some(path) = gait.matching(course) {
                let adapted = choose(&path, manner, person);
                let (running, _) = blend(&adapted, course.beats.len());
                for (i, (base, run)) in poses.iter_mut().zip(running).enumerate() {
                    *base = gait.mix(i, base, &run);
                }
                for (i, (base, run)) in chosen.iter_mut().zip(adapted).enumerate() {
                    if gait.active(i * HOLD) {
                        *base = run;
                    }
                }
            }
            gait.solve(course, &mut poses, &mut down, &mut feet);
        }
        let plants = crate::stance::anchors(&feet, &down);
        Self { poses, feet, plants, gait, astray: chosen.iter().map(|moment| moment.astray).collect() }
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a time that is not negative")]
    pub(crate) fn at(&self, time: f32) -> Recorded {
        let last = self.poses.len().saturating_sub(1);
        let beat = (time * RATE).clamp(0.0, whole(last));
        let (index, share) = (beat as usize, beat.fract());
        let near = [index.saturating_sub(1), index, (index + 1).min(last), (index + 2).min(last)];
        let poses = near.map(|beat| &self.poses[beat]);
        let feet = near.map(|beat| &self.feet[beat]);
        let progress = [0, 1].map(|side| self.gait.as_ref().map_or(share, |gait| gait.progress(index, side, share)));
        let foot = |side: usize, points: [Vec3; 4]| {
            // The air on either side cannot pull a planted foot off its anchor.
            if self.gait.as_ref().is_some_and(|g| g.planted(index, side) && g.planted(index + 1, side)) {
                points[1].lerp(points[2], share)
            } else {
                flat_curve(points, progress[side])
            }
        };
        Recorded {
            stride: self.gait.as_ref().map_or(0.0, |gait| gait.weight(index, share)),
            pose: Pose(std::array::from_fn(|point| curve(poses.map(|pose| pose.0[point]), share))),
            feet: Feet {
                ankles: [0, 1].map(|side| foot(side, feet.map(|feet| feet.ankles[side]))),
                balls: [0, 1].map(|side| foot(side, feet.map(|feet| feet.balls[side]))),
            },
        }
    }

    /// How far the recordings are from the way of the scene between two seconds, and when most.
    pub(crate) fn strain(&self, start: f32, end: f32) -> (f32, f32) {
        let times = self.astray.iter().enumerate().map(|(step, astray)| (*astray, whole(step * HOLD) / RATE));
        times
            .filter(|(_, time)| (start..=end).contains(time))
            .fold((0.0, start), |most, one| if one.0 > most.0 { one } else { most })
    }
}

/// A smooth line through four places at even times.
fn curve(at: [Vec3; 4], share: f32) -> Vec3 {
    hermite(at[1], at[2], (at[2] - at[0]) / 2.0, (at[3] - at[1]) / 2.0, share)
}

/// The same, but what stood still before or after a moment has no speed at that moment.
fn flat_curve(at: [Vec3; 4], share: f32) -> Vec3 {
    let still = |one: Vec3, two: Vec3| one.distance_squared(two) < 1e-6;
    if still(at[1], at[2]) {
        return at[1].lerp(at[2], share);
    }
    let first = if still(at[0], at[1]) { Vec3::ZERO } else { (at[2] - at[0]) / 2.0 };
    let second = if still(at[2], at[3]) { Vec3::ZERO } else { (at[3] - at[1]) / 2.0 };
    hermite(at[1], at[2], first, second, share)
}

pub(crate) fn hermite(from: Vec3, to: Vec3, first: Vec3, second: Vec3, x: f32) -> Vec3 {
    let (x2, x3) = (x * x, x * x * x);
    from * (2.0 * x3 - 3.0 * x2 + 1.0) + to * (3.0 * x2 - 2.0 * x3) + first * (x3 - 2.0 * x2 + x) + second * (x3 - x2)
}

/// Plays the chosen moments one after the other. Where the recording changes, the difference
/// between the two bodies is there at first and then goes away.
fn blend(chosen: &[Moment], beats: usize) -> (Vec<Pose>, Vec<[[bool; 2]; 2]>) {
    let nothing = Pose([Vec3::ZERO; Pose::COUNT]);
    let mut poses = Vec::with_capacity(beats);
    let mut down = Vec::with_capacity(beats);
    let (mut rest, mut since) = (nothing, BLEND);
    let left = |since: usize| 1.0 - smooth(whole(since) / whole(BLEND));
    for (index, moment) in chosen.iter().enumerate() {
        if let Some(before) = index.checked_sub(1).map(|index| chosen[index].after(HOLD))
            && !before.is(moment)
        {
            let (old, new, share) = (before.pose(), moment.pose(), left(since));
            rest = Pose(std::array::from_fn(|point| old.0[point] + rest.0[point] * share - new.0[point]));
            since = 0;
        }
        for beat in 0..HOLD.min(beats - poses.len()) {
            let now = moment.after(beat);
            let (pose, share) = (now.pose(), left(since));
            poses.push(Pose(std::array::from_fn(|point| pose.0[point] + rest.0[point] * share)));
            down.push(now.down());
            since += 1;
        }
    }
    (poses, down)
}

/// Where a place on a recorded body is on the stage.
pub(crate) fn staged(ground: Vec2, facing: f32, tall: f32, point: Vec3) -> Vec3 {
    ground.extend(0.0) + (right_of(facing) * point.x + forward(facing) * point.y + Vec3::Z * point.z) * tall
}

/// A pair of places on a recorded body on the stage.
pub(crate) fn both(ground: Vec2, facing: f32, tall: f32, pose: &Pose, joint: Joint) -> [Vec3; 2] {
    [0, 1].map(|side| staged(ground, facing, tall, pose.pair(joint, side)))
}
