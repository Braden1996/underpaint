//! Running on a path. Work in the support's coordinates, including when the support is a wall.
//! A single clock drives both legs, the pelvis, trunk and arms. A step has a fixed foothold
//! before any joint is bent. Its opposite leg recovers between two such footholds.

use std::f32::consts::{PI, TAU};

use block_in_bank::{Joint, Pose, RATE};
use glam::{Vec2, Vec3};

use crate::choose::whole;
use crate::course::Course;
use crate::joint::{forward, right_of};
use crate::limbs::{BALL_RADIUS, BALL_RISE, SLOPE};
use crate::plant::Feet;
use crate::sprint::drive;
use crate::take::hermite;
use crate::time::{lerp, smooth};
use crate::track::Track;

const SIDES: [(usize, f32); 2] = [(0, -1.0), (1, 1.0)];

#[derive(Clone, Copy, Debug)]
struct Pulse {
    phase: f32,
    /// Heights per second.
    speed: f32,
    /// How much of the pose is solved here, fading back to the recording at either end.
    weight: f32,
    planted: [bool; 2],
}

#[derive(Clone, Debug)]
pub(crate) struct Gait(Vec<Pulse>);

impl Gait {
    pub(crate) fn new(
        course: &Course,
        person: usize,
        track: &Track,
        protect: &[[f32; 2]],
        down: &[[[bool; 2]; 2]],
    ) -> Self {
        let mut phase = if person.is_multiple_of(2) { 0.0 } else { 0.32 };
        let saved = protected_steps(protect, down);
        let free = |i| track.tumble(whole(i) / RATE).is_none() && !saved.get(i).copied().unwrap_or_default();
        let running = |i| course.at(i).runs && free(i);
        let pulse = |i: usize| {
            let speed = course.speed(i);
            // Bridge short corners between two joined runs. Stay clear of the recording
            // for the entire preparation and recovery of a stunt, including interpolation.
            let gap = (1..=5).any(|d| running(i.saturating_sub(d))) && (1..=5).any(|d| running(i + d));
            let clear = (0..=6).take_while(|&d| free(i.saturating_sub(d)) && free(i + d)).count();
            // Keep a braking or pivoting step through a momentary stop.
            let moving = speed.max(course.speed(i.saturating_sub(3))).max(course.speed(i + 3));
            let weight = if running(i) || gap {
                smooth((moving - 0.4) / 0.65) * smooth((whole(clear) - 2.0) / 5.0)
            } else {
                0.0
            };
            // Shorter runners need more steps to cover the same ground. The first
            // gains in speed come from longer steps, then from a quicker recovery.
            let cadence = (2.35 + 0.44 * speed).clamp(2.5, 4.8);
            let rate = cadence / (2.0 * RATE);
            // Contact lasts until the hips have covered roughly 0.45 heights. This
            // keeps the leg within reach at both ends, with flight between steps.
            let duration = (0.45 * RATE / speed.max(0.1)).clamp(2.0, 0.78 * RATE / cadence);
            let planted = [0.0_f32, 0.5].map(|late| {
                let cycle = phase + late;
                let half = duration * rate * 0.5;
                (-half..half).contains(&(cycle - cycle.round()))
            });
            let now = Pulse { phase, speed, weight, planted };
            phase = (phase + rate).fract();
            now
        };
        Self((0..course.beats.len()).map(pulse).collect())
    }

    pub(crate) fn active(&self, beat: usize) -> bool {
        self.0[beat].weight >= 0.5
    }

    pub(crate) fn weight(&self, beat: usize, share: f32) -> f32 {
        lerp(self.0[beat].weight, self.0[(beat + 1).min(self.0.len() - 1)].weight, share)
    }

    /// Find a torso recording at a pace in the bank. Let the solver supply the
    /// remaining stride length. Keep the original path, bearings and turn costs.
    pub(crate) fn matching(&self, course: &Course) -> Option<Course> {
        let extend = |i: usize| self.active(i) && self.0[i].speed > 1.35 && !course.at(i).sprints;
        if !(0..self.0.len()).any(extend) {
            return None;
        }
        let mut path = course.clone();
        for (i, beat) in path.beats.iter_mut().enumerate() {
            beat.sprints |= extend(i);
        }
        Some(path)
    }

    pub(crate) fn mix(&self, beat: usize, old: &Pose, new: &Pose) -> Pose {
        let weight = self.0[beat].weight;
        if weight <= 0.0 {
            return *old;
        }
        Pose(std::array::from_fn(|point| old.0[point].lerp(new.0[point], weight)))
    }

    pub(crate) fn planted(&self, beat: usize, side: usize) -> bool {
        self.0.get(beat).is_some_and(|p| p.weight >= 0.5 && p.planted[side])
    }

    /// The stance runs from half a beat before the first grounded sample until
    /// half a beat past the last. Keep the foot still even between samples.
    pub(crate) fn progress(&self, beat: usize, side: usize, share: f32) -> f32 {
        let leave = |t: f32| {
            let x = (2.0 * t - 1.0).max(0.0);
            x * (1.5 - 0.5 * x)
        };
        match (self.planted(beat, side), self.planted(beat + 1, side)) {
            (true, false) => leave(share),
            (false, true) => 1.0 - leave(1.0 - share),
            _ => share,
        }
    }

    pub(crate) fn solve(&self, path: &Course, poses: &mut [Pose], down: &mut [[[bool; 2]; 2]], feet: &mut [Feet]) {
        let mut planned = vec![Feet::default(); feet.len()];
        for (side, sign) in SIDES {
            self.steps(path, side, sign, &mut planned);
        }
        for (beat, pulse) in self.0.iter().enumerate() {
            if pulse.weight <= 0.0 {
                continue;
            }
            let moved = pulse.body(path, beat, &poses[beat], &planned[beat]);
            poses[beat] = self.mix(beat, &poses[beat], &moved);
            for (side, _) in SIDES {
                let carrying = self.active(beat) && pulse.planted[side];
                let weight = if carrying { 1.0 } else { pulse.weight };
                let at = &mut feet[beat];
                at.ankles[side] = at.ankles[side].lerp(planned[beat].ankles[side], weight);
                at.balls[side] = at.balls[side].lerp(planned[beat].balls[side], weight);
                if self.active(beat) {
                    down[beat][side] = [false, carrying];
                }
            }
        }
    }

    fn steps(&self, path: &Course, side: usize, sign: f32, feet: &mut [Feet]) {
        let last = feet.len().saturating_sub(1);
        let mut before = Step::new(path, sign, 0, 0);
        let mut i = 0;
        while i <= last {
            let first = i;
            while i < last && !self.0[i].planted[side] {
                i += 1;
            }
            let land = i;
            while i < last && self.0[i + 1].planted[side] {
                i += 1;
            }
            let step = Step::new(path, sign, land, i);
            for beat in first..=i {
                let (ball, ahead, slope) = if beat < land {
                    self.0[beat].swing(path, beat, before, step)
                } else {
                    // The heel comes up at push-off while the forefoot stays put.
                    let push = smooth(whole(beat - land) / whole((i - land).max(1)));
                    (step.ball, step.ahead, 0.68 + 0.34 * push)
                };
                let (drop, reach) = libm::sincosf(slope);
                // Roll the heel about the rig's actual contact point.
                let (along, high) = libm::sincosf(slope - SLOPE);
                let ball = ball - (ahead * along + Vec3::Z * high) * (BALL_RISE * path.tall);
                feet[beat].balls[side] = ball;
                feet[beat].ankles[side] = ball - (ahead * reach - Vec3::Z * drop) * (0.087 * path.tall);
            }
            before = step;
            i += 1;
        }
    }
}

#[derive(Clone, Copy)]
struct Step {
    first: usize,
    last: usize,
    ball: Vec3,
    ahead: Vec3,
}

impl Step {
    fn new(path: &Course, sign: f32, first: usize, last: usize) -> Self {
        let (a, b) = (path.at(first), path.at(last));
        let ahead = (forward(a.facing) + forward(b.facing)).normalize_or(forward(a.facing));
        let right = ahead.cross(Vec3::Z);
        // Centre the ankle's reach between the hips at touchdown and lift-off.
        let centre = a.place.midpoint(b.place).extend(0.0);
        let ball = centre + (right * (sign * 0.037) + ahead * 0.055 + Vec3::Z * BALL_RADIUS) * path.tall;
        Self { first, last, ball, ahead }
    }
}

fn velocity(path: &Course, beat: usize) -> Vec2 {
    let start = beat.saturating_sub(1);
    (path.at(beat + 1).place - path.at(start).place) / whole(beat + 1 - start)
}

impl Pulse {
    fn effort(self) -> f32 {
        smooth((self.speed - 1.1) / 3.2)
    }

    /// A recovery between two fixed contacts. Travel with the hips around corners.
    /// Match the negative velocity of the hips at both ends for a still landing.
    fn swing(self, path: &Course, beat: usize, from: Step, to: Step) -> (Vec3, Vec3, f32) {
        let (a, b) = (from.last, to.first);
        let duration = whole(b - a);
        let t = whole(beat - a) / duration;
        let relative = |i, p| p - path.at(i).place.extend(0.0);
        let tangent = |i| (-velocity(path, i) * duration).clamp_length_max(1.55 * path.tall).extend(0.0);
        let arc = hermite(relative(a, from.ball), relative(b, to.ball), tangent(a), tangent(b), t);
        let lift = libm::sinf(PI * t * (1.0 + 0.44 * (1.0 - t)));
        let high = lift * lift * lerp(0.105, 0.23, self.effort()) * smooth(self.speed / 1.1);
        let roll = 1.02 - 0.34 * smooth(t) + 0.62 * libm::sinf(TAU * t) * lift;
        let ahead = from.ahead.lerp(to.ahead, t).normalize_or(forward(path.at(beat).facing));
        (path.at(beat).place.extend(high * path.tall) + arc, ahead, roll)
    }

    /// Hips compress at mid-stance and transfer weight to the bearing leg. The
    /// trunk banks into acceleration while the shoulders counterturn the pelvis.
    fn body(self, path: &Course, beat: usize, base: &Pose, feet: &Feet) -> Pose {
        let mut pose = *base;
        let cycle = TAU * self.phase;
        let (swing, load) = libm::sincosf(cycle);
        let power = self.effort();
        let here = path.at(beat);
        let (right, ahead) = (right_of(here.facing), forward(here.facing));
        let local = |v: Vec3| Vec3::new(v.dot(right), v.dot(ahead), v.z);
        let turn = (velocity(path, beat + 3) - velocity(path, beat.saturating_sub(3))) * (RATE * RATE / 6.0);
        let lean = local(turn.extend(0.0)).clamp_length_max(7.0) * 0.032;
        let rise = lerp(0.012, 0.019, power);
        let hips = Vec3::new(-load * lerp(0.017, 0.009, power), 0.0, 0.509 - rise * libm::cosf(2.0 * cycle));
        pose.0[Joint::Hips as usize] = hips;
        pose.0[Joint::Pelvis as usize] = Vec3::new(1.0, swing * (0.12 + 0.09 * power), -0.075 * load).normalize();
        let up = Vec3::new(lean.x + 0.03 * load, lean.y + lerp(0.11, 0.26, power), 1.0).normalize();
        let spine = |joint| {
            let offset = base.at(joint) - base.at(Joint::Hips);
            hips + up * offset.length() + Vec3::Y * 0.14 * offset.y
        };
        for joint in [Joint::Waist, Joint::Chest, Joint::Neck, Joint::Skull] {
            pose.0[joint as usize] = spine(joint);
        }
        let across = Vec3::new(1.0, -swing * (0.14 + 0.12 * power), load * 0.048).normalize();
        for (side, sign) in SIDES {
            let shoulder = base.pair(Joint::Shoulder, side) - base.at(Joint::Neck);
            let place = spine(Joint::Neck) + across * shoulder.x + up * shoulder.z;
            drive(&mut pose, side, sign, place, -sign * swing * lerp(0.53, 1.0, power));
            let point = |p| local(p - here.place.extend(0.0)) / path.tall;
            let ankle = point(feet.ankles[side]);
            pose.0[Joint::Ankle as usize + side] = ankle;
            pose.0[Joint::Ball as usize + side] = point(feet.balls[side]);
            pose.0[Joint::Knee as usize + side] = hips.midpoint(ankle) + Vec3::new(sign * 0.007, 0.16, 0.0);
        }
        pose
    }
}

/// Protect each *whole* recorded stance that touches an impact. Otherwise an edit
/// outside the window can still change the anchor or the IK strength inside it.
fn protected_steps(protect: &[[f32; 2]], down: &[[[bool; 2]; 2]]) -> Vec<bool> {
    if protect.is_empty() {
        return Vec::new();
    }
    let guarded = |i| {
        let t = whole(i) / RATE;
        protect.iter().any(|&[a, b]| t >= a - 0.5 / RATE && t <= b + 0.5 / RATE)
    };
    let mut fixed: Vec<_> = (0..down.len()).map(guarded).collect();
    for side in 0..2 {
        let mut start = 0;
        for span in down.chunk_by(|a, b| a[side][1] == b[side][1]) {
            let end = start + span.len();
            if span[0][side][1] && (start..end).any(guarded) {
                fixed[start..end].fill(true);
            }
            start = end;
        }
    }
    fixed
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use block_in_schema::from_json;
    use glam::Vec2;

    use crate::{Part, Stage};

    #[test]
    fn a_fast_run_transfers_weight_without_dragging_or_retiming_a_stunt() {
        let mut scene = from_json(
            br#"{"version":1,"id":"sprint","fps":24,
                "props":[{"id":"wall","at":[0,0],"size":[0.01,0.01,0.01],
                "moves":[{"time":0,"tilt":[0,0],"at":[0,0]},{"time":4,"tilt":[0,90],"at":[8,3]}]}],
                "cast":[{"id":"one","height":1.7,"at":[0,0],"facing":0,"on":"wall","actions":[
                {"kind":"walk","to":[0,20],"pace":"run","start":0,"end":4},
                {"kind":"stunt","stunt":"stumble","to":[0,23],"start":4,"end":5}]}],
                "shots":[{"id":"go","of":"one","from":0,"seconds":5,"size":"full","lens":24}]}"#,
        )
        .unwrap();
        let before = scene.clone();
        scene.motion.stride.push("one".into());
        let old = Stage::new(&before);
        let new = Stage::new(&scene);
        let strain = |stage: &Stage<'_>| stage.strain("one", 1.0, 2.4).unwrap().0;
        assert!(strain(&old) > 0.9 && strain(&new) < 0.9);
        assert!(!new.walking(999, 1.0));
        let mut steps = BTreeSet::new();
        let mut previous = [None; 2];
        let mut samples = 0;
        let mut opposite = 0;
        let mut high = 0.0_f32;
        let mut low = f32::MAX;
        for frame in 0_u16..120 {
            let t = f32::from(frame) / 24.0;
            let (first, now) = (old.at(t), new.at(t));
            assert_eq!(first.people[0].place, now.people[0].place);
            if t >= 4.0 {
                assert_eq!(first, now);
            }
            if !(1.0..3.5).contains(&t) {
                continue;
            }
            for foot in new.footfalls(&now, t) {
                steps.insert((foot.side, foot.step));
                assert!(foot.gap.abs() < 0.005, "{t} {foot:?}");
                let at = Vec2::from(foot.at);
                if let Some((step, from)) = previous[foot.side].replace((foot.step, at))
                    && step == foot.step
                {
                    assert!(at.distance(from) < 0.002, "{t} {foot:?}");
                    samples += 1;
                }
            }
            let runner = new.uncarried(0, t, [None; 2]);
            let hip = runner.bones[0].from.z;
            high = high.max(hip);
            low = low.min(hip);
            let mut legs = runner.bones.iter().filter(|b| b.part == Part::Shin);
            let knees = legs.next().unwrap().from.y - legs.next().unwrap().from.y;
            opposite += usize::from(knees * (runner.hands[0].y - runner.hands[1].y) < 0.0);
            for bone in runner.bones.iter().filter(|b| b.part == Part::Shin) {
                assert!((bone.to.distance(bone.from) - 0.246 * runner.trunk).abs() < 0.0001);
            }
        }
        assert!(high - low > 0.025 && high - low < 0.14, "{low} {high}");
        assert!(opposite >= 39, "{opposite}");
        assert!(steps.len() >= 8 && samples >= 17, "{steps:?} {samples}");
        let later = new.at(1.28);
        let _ = new.at(0.0);
        assert_eq!(later, new.at(1.28));
        scene.motion.feet.push("one".into());
        let mut planted = before;
        planted.motion.feet.clone_from(&scene.motion.feet);
        let old = Stage::new(&planted);
        scene.motion.protect.push([1.31, 2.14]);
        let guarded = Stage::new(&scene);
        for t in [1.31, 1.37, 2.0, 2.14] {
            assert_eq!(old.at(t), guarded.at(t));
        }
        assert_ne!(old.at(2.74), guarded.at(2.74));
    }
}
