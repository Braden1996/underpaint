//! Somebody who runs as fast as they can.
//!
//! The recordings hold nobody who does: the fastest of them goes 2.8 metres in a second, and played faster it still looks
//! like a jog. So the legs and arms of a sprint are worked out here, from what sprinters do: the foot lands under the body
//! and leaves the ground far behind it, the heel comes up to the hips, the knee goes up to them in front, and the elbows
//! drive. The rest of the body stays the recorded one.

use block_in_bank::{Joint, Pose, RATE};
use glam::Vec3;

use crate::choose::whole;
use crate::course::{Course, beats};
use crate::time::{lerp, smooth};

/// Metres in a second at which a sprint starts to look like one, and those that it takes to be nothing else.
const FROM: f32 = 3.8;
const WIDE: f32 = 1.6;
/// Beats on each side over which the change of gait is spread.
const SPREAD: usize = 3;
/// The fastest that the recordings are asked for, as heights in a second.
const RECORDED: f32 = 1.35;

/// One moment of a leg: the share of the stride, the ankle ahead of the hips and above the ground, and how far the toes
/// point down, in degrees.
type Key = [f32; 4];

const LEG: [Key; 9] = [
    [0.0, 0.13, 0.075, 28.0],
    [0.12, -0.08, 0.062, 30.0],
    [0.25, -0.31, 0.12, 72.0],
    [0.38, -0.33, 0.33, 112.0],
    [0.52, -0.1, 0.39, 88.0],
    [0.66, 0.13, 0.35, 48.0],
    [0.8, 0.28, 0.24, 16.0],
    [0.92, 0.24, 0.12, 16.0],
    [1.0, 0.13, 0.075, 28.0],
];
/// The share of a stride in which a foot carries the body.
const DOWN: f32 = 0.25;
/// From the ankle to the ball of the foot, and the parts of an arm, as shares of the height.
const FOOT: f32 = 0.075;
const ARM: [f32; 2] = [0.168, 0.15];

impl Course {
    /// Heights that somebody goes in a second at this beat.
    pub(crate) fn speed(&self, beat: usize) -> f32 {
        let (from, to) = (beat.saturating_sub(2), beat + 2);
        let far = self.at(from).place.distance(self.at(to).place) / self.tall;
        far * RATE / whole(to - from)
    }

    /// How far this beat belongs to a sprint, from 0 to 1.
    fn flat_out(&self, beat: usize) -> f32 {
        let own = |beat: usize| {
            let here = self.at(beat);
            if here.sprints { smooth((self.speed(beat) * self.tall - FROM) / WIDE) } else { 0.0 }
        };
        let near = beat.saturating_sub(SPREAD)..=beat + SPREAD;
        let count = whole(near.clone().count());
        near.map(own).sum::<f32>() / count
    }

    /// The share of the way that the recordings are asked for. In a sprint they go along as fast as they can.
    pub(crate) fn asked(&self, beat: usize) -> f32 {
        let later = beat + beats(1.0);
        if !(beat..=later).step_by(5).any(|beat| self.at(beat).sprints) {
            return 1.0;
        }
        let gone = self.at(beat).place.distance(self.at(later).place) / self.tall;
        RECORDED / gone.max(RECORDED)
    }
}

/// Puts the legs and arms of a sprint in the place of the recorded ones, wherever somebody sprints.
pub(crate) fn sprint(course: &Course, person: usize, poses: &mut [Pose], down: &mut [[[bool; 2]; 2]]) {
    // Two people never step together.
    let mut stride = if person.is_multiple_of(2) { 0.0 } else { 0.31 };
    for (beat, (pose, down)) in poses.iter_mut().zip(down).enumerate() {
        let share = course.flat_out(beat);
        if share <= 0.0 {
            continue;
        }
        // Faster means longer steps first, and more of them after that.
        let metres = course.speed(beat) * course.tall;
        let steps = (metres - 5.0).mul_add(0.3, 3.3).clamp(2.8, 4.6);
        stride += steps / 2.0 / RATE;
        let new = posed(pose, stride);
        *pose = Pose(std::array::from_fn(|point| pose.0[point].lerp(new.0[point], share)));
        if share > 0.5 {
            *down = [0.0, 0.5].map(|late| [false, (stride + late).fract() < DOWN]);
        }
    }
}

fn posed(recorded: &Pose, stride: f32) -> Pose {
    let mut pose = *recorded;
    // Each step throws the body up a little, and it comes down on the next one.
    let bob = -0.014 * libm::cosf((stride * 2.0 - DOWN).fract() * std::f32::consts::TAU);
    let hips = recorded.at(Joint::Hips);
    let up = Vec3::Z * (0.515 + bob - hips.z);
    for joint in [Joint::Hips, Joint::Waist, Joint::Chest, Joint::Neck, Joint::Skull] {
        pose.0[joint as usize] += up;
    }
    let hips = pose.at(Joint::Hips);
    for (side, late, sign) in [(0, 0.0, -1.0_f32), (1, 0.5, 1.0)] {
        let [ahead, high, toes] = leg((stride + late).fract());
        let ankle = Vec3::new(sign * 0.035, hips.y + ahead, high);
        let (sin, cos) = libm::sincosf(toes.to_radians());
        pose.0[Joint::Ankle as usize + side] = ankle;
        pose.0[Joint::Ball as usize + side] = ankle + Vec3::new(0.0, cos, -sin) * FOOT;
        // The knee is always ahead of the line from the hips to the ankle.
        pose.0[Joint::Knee as usize + side] = ankle.midpoint(hips) + Vec3::Y * 0.12;
        // An arm goes with the other leg.
        let swing = -libm::sinf((stride + late + 0.13).fract() * std::f32::consts::TAU);
        let shoulder = recorded.pair(Joint::Shoulder, side) + up - Vec3::Y * (0.028 * swing);
        drive(&mut pose, side, sign, shoulder, swing);
    }
    pose
}

/// An arm swings from the shoulder, closing the elbow in front and opening it behind.
pub(crate) fn drive(pose: &mut Pose, side: usize, sign: f32, shoulder: Vec3, swing: f32) {
    let share = swing.mul_add(0.5, 0.5);
    let angle = lerp(-1.15, 0.6, share);
    let (back, down) = libm::sincosf(-angle);
    let elbow = shoulder + Vec3::new(sign * 0.12, -back, -down).normalize() * ARM[0];
    let (fore_sin, fore_cos) = libm::sincosf(angle + lerp(1.35, 1.85, share));
    let fore = Vec3::new(-sign * 0.12 * swing.max(0.0), fore_sin, -fore_cos).normalize();
    pose.0[Joint::Shoulder as usize + side] = shoulder;
    pose.0[Joint::Elbow as usize + side] = elbow;
    pose.0[Joint::Wrist as usize + side] = elbow + fore * ARM[1];
    pose.0[Joint::Fingers as usize + side] = fore;
}

/// A smooth line through the keys of the leg.
fn leg(share: f32) -> [f32; 3] {
    let last = LEG.len() - 1;
    let from = LEG.iter().rposition(|key| key[0] <= share).unwrap_or(0).min(last - 1);
    let around =
        [if from == 0 { last - 1 } else { from - 1 }, from, from + 1, if from + 2 > last { 1 } else { from + 2 }];
    let [before, here, next, after] = around.map(|index| LEG[index]);
    let long = next[0] - here[0];
    let x = ((share - here[0]) / long).clamp(0.0, 1.0);
    let (x2, x3) = (x * x, x * x * x);
    [1, 2, 3].map(|part| {
        let early = if from == 0 { LEG[last][0] - before[0] } else { here[0] - before[0] };
        let late = if from + 2 > last { after[0] } else { after[0] - next[0] };
        let first = (next[part] - before[part]) / (early + long) * long;
        let second = (after[part] - here[part]) / (long + late) * long;
        here[part] * (2.0 * x3 - 3.0 * x2 + 1.0)
            + next[part] * (3.0 * x2 - 2.0 * x3)
            + first * (x3 - 2.0 * x2 + x)
            + second * (x3 - x2)
    })
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Scene, from_json};

    use crate::Stage;

    fn scene(pace: &str, far: f32) -> Scene {
        let text = format!(
            r#"{{ "version": 1, "id": "run", "fps": 24, "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "actions": [
                {{ "kind": "walk", "to": [0, 6.8], "pace": "run", "start": 0, "end": 2 }},
                {{ "kind": "walk", "to": [0, {far}], "pace": "{pace}", "start": 2, "end": 6 }} ] }} ],
            "shots": [ {{ "id": "all", "from": 0, "seconds": 6, "of": "red", "size": "full", "lens": 28 }} ] }}"#
        );
        from_json(text.as_bytes()).unwrap()
    }

    /// The most that the ankles of somebody are apart, and the highest that a knee gets, as shares of the height.
    fn form(scene: &Scene) -> (f32, f32) {
        let stage = Stage::new(scene);
        let looks = (0..60).map(|look| stage.at(3.4 + crate::choose::whole(look) / 40.0));
        looks.fold((0.0, 0.0), |(wide, high): (f32, f32), moment| {
            let person = &moment.people[0];
            let shins: Vec<_> = person.bones.iter().filter(|bone| bone.part == crate::Part::Shin).collect();
            let apart = shins[0].to.distance(shins[1].to) / 1.7;
            (wide.max(apart), high.max(shins[0].from.z.max(shins[1].from.z) / 1.7))
        })
    }

    #[test]
    fn a_sprint_has_long_strides_and_high_knees_and_a_run_has_not() {
        let (run, sprint) = (form(&scene("run", 21.0)), form(&scene("sprint", 36.0)));
        assert!(sprint.0 > 0.55 && sprint.1 > 0.4, "{sprint:?}");
        assert!(sprint.0 > run.0 * 1.25 && sprint.1 > run.1 * 1.1, "{sprint:?} {run:?}");
    }

    #[test]
    fn nobody_goes_from_a_run_to_a_sprint_in_one_step() {
        let scene = scene("sprint", 36.0);
        let stage = Stage::new(&scene);
        let speed =
            |time: f32| (stage.at(time + 0.05).people[0].place.y - stage.at(time - 0.05).people[0].place.y) * 10.0;
        assert!((3.0..4.5).contains(&speed(1.4)), "{}", speed(1.4));
        assert!(speed(2.9) > 7.0, "{}", speed(2.9));
        for step in 0..30 {
            let time = 1.2 + crate::choose::whole(step) / 20.0;
            assert!((speed(time + 0.1) - speed(time)) * 10.0 < 6.0, "{time}: {} {}", speed(time), speed(time + 0.1));
        }
        assert!(stage.strain("red", 1.6, 5.0).unwrap().0 < 0.9, "{:?}", stage.strain("red", 1.6, 5.0));
    }
}
