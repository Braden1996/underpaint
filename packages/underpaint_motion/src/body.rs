//! One person as a jointed stand-in.

use glam::{Vec2, Vec3};
use underpaint_schema::{Pace, Performer};

use crate::gait::{self, Step};
use crate::joint::{bearing_of, bend, forward, right_of, turn_between};
use crate::time::{lerp, smooth};
use crate::track::Track;

/// Which part of the body a bone is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Trunk,
    Neck,
    Head,
    Nose,
    Thigh,
    Shin,
    Foot,
    Shoulder,
    UpperArm,
    Forearm,
    Hand,
}

/// A round limb between two joints.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bone {
    pub part: Part,
    pub from: Vec3,
    pub to: Vec3,
    pub from_radius: f32,
    pub to_radius: f32,
}

/// Places on the middle line of the body that a camera frames by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marks {
    pub crown: Vec3,
    pub brow: Vec3,
    pub eyes: Vec3,
    pub chin: Vec3,
    pub shoulders: Vec3,
    pub chest: Vec3,
    pub waist: Vec3,
    pub thighs: Vec3,
    pub feet: Vec3,
}

/// One person at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Figure {
    pub id: String,
    pub height: f32,
    /// Where they stand on the ground.
    pub place: Vec3,
    /// The bearing of the chest.
    pub facing: f32,
    /// The bearing of the face.
    pub gaze: f32,
    pub marks: Marks,
    /// Left, then right.
    pub hands: [Vec3; 2],
    pub bones: Vec<Bone>,
}

/// How far the head turns before the body has to follow, and how far it can turn at all.
const HEAD_EASY: f32 = 35.0;
const HEAD_MOST: f32 = 70.0;

struct Frame {
    ahead: Vec3,
    right: Vec3,
}

pub(crate) fn pose(
    person: &Performer,
    track: &Track,
    time: f32,
    look: Option<(Vec3, f32)>,
    carries: [bool; 2],
    index: usize,
) -> Figure {
    let tall = person.height;
    let ground = track.place(time);
    let heading = track.heading(time);
    let stands = track.stands(time);
    let eyes = ground.extend(tall * 0.93);
    let turn = look.map_or(0.0, |(at, share)| turn_between(heading, bearing_of((at - eyes).truncate())) * share);
    let body_turn = (turn.abs() - HEAD_EASY).max(0.0).copysign(turn) * stands;
    let facing = heading + body_turn;
    let gaze = facing + (turn - body_turn).clamp(-HEAD_MOST, HEAD_MOST);
    let nod = look.map_or(0.0, |(at, share)| {
        let flat = (at - eyes).truncate().length().max(0.3);
        libm::atan2f(at.z - eyes.z, flat).clamp(-0.5, 0.4) * share
    });

    let steps = feet(track, time, tall);
    let frame = Frame { ahead: forward(facing), right: right_of(facing) };
    let (ankles, toes) = plant(ground, &frame, &steps, tall, turning(track, time, body_turn, look));

    // Slow breathing, out of step from person to person, so that nobody freezes.
    let breath = libm::sinf(time.mul_add(1.5, [0.0, 2.1, 4.0, 5.2][index % 4]));
    let moving = 1.0 - stands;
    let runs = track.walk(time).is_some_and(|walk| walk.pace == Pace::Run);
    let lean = frame.ahead * tall * moving * if runs { 0.09 } else { 0.025 };
    let hips_at = hips(ground, &frame, &ankles, tall, moving * if runs { 0.03 } else { 0.0 });
    let stride = (steps[1].along - steps[0].along) / tall;
    let level = |share: f32, forward: f32| hips_at + Vec3::Z * tall * (share - 0.53) + lean * forward;
    let sway = frame.right * (breath * 0.004 * stands * tall);

    let waist = level(0.60, 0.2) + sway;
    let chest = level(0.72, 0.6) + sway + Vec3::Z * (breath * 0.0025);
    let neck = level(0.825, 1.0) + sway + Vec3::Z * (breath * 0.0025);
    // The skull is stiff: when the face goes up, the crown goes back.
    let level_face = forward(gaze);
    let face = level_face * libm::cosf(nod) + Vec3::Z * libm::sinf(nod);
    let tilt = Vec3::Z * libm::cosf(nod) - level_face * libm::sinf(nod);
    let chin = neck + Vec3::Z * tall * 0.045 + face * tall * 0.012;
    let crown = neck + tilt * tall * 0.175 + face * tall * 0.008;
    let eyes = neck + tilt * tall * 0.108 + face * tall * 0.05;

    let mut bones = Vec::with_capacity(18);
    let mut limb = |part: Part, from: Vec3, to: Vec3, a: f32, b: f32| {
        bones.push(Bone { part, from, to, from_radius: a * tall, to_radius: b * tall });
    };
    limb(Part::Trunk, hips_at, waist, 0.078, 0.066);
    limb(Part::Trunk, waist, chest, 0.066, 0.084);
    limb(Part::Neck, neck - Vec3::Z * tall * 0.02, chin, 0.036, 0.034);
    limb(Part::Head, chin + tilt * tall * 0.032 + face * tall * 0.008, crown - tilt * tall * 0.057, 0.041, 0.052);
    // A small nose, so that a still shows which way the head is turned.
    limb(
        Part::Nose, eyes + face * tall * 0.006 + tilt * tall * 0.004,
        eyes - tilt * tall * 0.024 + face * tall * 0.02,
        0.006,
        0.0095,
    );

    let mut hands = [Vec3::ZERO; 2];
    for (side, sign) in [(0_usize, -1.0_f32), (1, 1.0)] {
        let twist = frame.ahead * (stride * sign * 0.05 * tall);
        let hip = hips_at + frame.right * (sign * 0.052 * tall);
        let knee = bend(hip, ankles[side], tall * 0.245, tall * 0.245, toes[side] - ankles[side]);
        limb(Part::Thigh, hip, knee, 0.052, 0.034);
        limb(Part::Shin, knee, ankles[side], 0.034, 0.022);
        limb(Part::Foot, ankles[side] - Vec3::Z * tall * 0.01, toes[side], 0.024, 0.017);

        let shoulder = neck + frame.right * (sign * 0.106 * tall) - Vec3::Z * tall * 0.028 - twist;
        let swing = (if side == 0 { stride } else { -stride } * 0.62).clamp(-0.6, 0.6);
        let hand = if carries[side] {
            shoulder + (frame.ahead * 0.21 + frame.right * (sign * 0.035) - Vec3::Z * 0.17) * tall
        } else {
            let bent = if runs { 0.10 } else { 0.012 + 0.03 * moving };
            let down = -Vec3::Z * (0.322 - bent) * libm::cosf(swing);
            let out = frame.ahead * (0.322 * libm::sinf(swing) + 0.02 + bent * 0.6) + frame.right * (sign * 0.03);
            shoulder + (down + out) * tall
        };
        let elbow = bend(
            shoulder,
            hand,
            tall * 0.168,
            tall * 0.158,
            -frame.ahead - Vec3::Z * 0.2 + frame.right * (sign * 0.35),
        );
        limb(Part::Shoulder, neck + Vec3::Z * tall * 0.004, shoulder, 0.024, 0.035);
        limb(Part::UpperArm, shoulder, elbow, 0.034, 0.025);
        limb(Part::Forearm, elbow, hand, 0.025, 0.018);
        let palm = (hand - elbow).normalize_or(Vec3::NEG_Z);
        limb(Part::Hand, hand, hand + palm * tall * 0.055, 0.02, 0.017);
        limb(Part::Trunk, chest + Vec3::Z * tall * 0.01, shoulder - Vec3::Z * tall * 0.012, 0.076, 0.036);
        hands[side] = hand + palm * tall * 0.045;
    }

    let marks = Marks {
        crown,
        brow: eyes + tilt * tall * 0.03,
        eyes,
        chin,
        shoulders: neck,
        chest,
        waist,
        thighs: hips_at - Vec3::Z * tall * 0.16,
        feet: ground.extend(0.0),
    };
    Figure { id: person.id.clone(), height: tall, place: ground.extend(0.0), facing, gaze, marks, hands, bones }
}

/// Both feet, measured along the walk from where the hips are.
fn feet(track: &Track, time: f32, tall: f32) -> [Step; 2] {
    track.walk(time).map_or([Step::REST; 2], |walk| {
        let done = walk.done(time);
        let stride = gait::stride(walk, tall);
        [0, 1].map(|foot| {
            let step = gait::step(foot, done, stride, walk.length);
            Step { along: step.along - done, ..step }
        })
    })
}

/// How much each foot is lifted because the body turns round on the spot.
fn turning(track: &Track, time: f32, body_turn: f32, look: Option<(Vec3, f32)>) -> f32 {
    let before = track.heading(time - 0.05);
    let after = track.heading(time + 0.05);
    let looks = look.map_or(0.0, |(_, share)| if body_turn.abs() > 5.0 { 4.0 * share * (1.0 - share) } else { 0.0 });
    (turn_between(before, after).abs() / 20.0).min(1.0).max(looks) * track.stands(time)
}

/// Ankles and toes, from where each foot is planted.
fn plant(ground: Vec2, frame: &Frame, steps: &[Step; 2], tall: f32, shuffle: f32) -> ([Vec3; 2], [Vec3; 2]) {
    let mut ankles = [Vec3::ZERO; 2];
    let mut toes = [Vec3::ZERO; 2];
    for (side, sign) in [(0_usize, -1.0_f32), (1, 1.0)] {
        let step = steps[side];
        let lift = step.lift.mul_add(tall, shuffle * 0.03 * if side == 0 { 1.0 } else { 0.5 });
        let flat = ground.extend(lift) + frame.ahead * step.along + frame.right * (sign * 0.05 * tall);
        let toe_out = (frame.ahead + frame.right * (sign * 0.12)).normalize_or(Vec3::Y);
        let (sin, cos) = libm::sincosf(step.pitch.to_radians());
        // The heel rises round the ball of the foot. The toes rise round the heel.
        let (pivot, back) = if step.pitch > 0.0 { (0.085 * tall, -0.085 * tall) } else { (-0.03 * tall, 0.03 * tall) };
        let high = 0.042 * tall;
        let at = |along: f32, up: f32| {
            flat + toe_out * (pivot + along * cos + up * sin) + Vec3::Z * (up * cos - along * sin)
        };
        ankles[side] = at(back, high);
        let toe = if step.pitch > 0.0 { 0.025 * tall } else { 0.14 * tall };
        toes[side] = at(toe, 0.017 * tall);
    }
    (ankles, toes)
}

/// The middle of the hips: over the feet, and no higher than both legs can reach.
fn hips(ground: Vec2, frame: &Frame, ankles: &[Vec3; 2], tall: f32, crouch: f32) -> Vec3 {
    let leg = tall * 0.49 * 0.992;
    let mut high = tall * (0.518 - crouch);
    for (side, sign) in [(0_usize, -1.0_f32), (1, 1.0)] {
        let hip = ground.extend(0.0) + frame.right * (sign * 0.052 * tall);
        let apart = (ankles[side] - hip).truncate().length_squared();
        let reach = ankles[side].z + (leg * leg - apart).max(0.01).sqrt();
        // A soft minimum, so that the hips do not jerk when the weight changes legs.
        let blend = smooth((high - reach) / (0.02 * tall) + 0.5);
        high = lerp(high, high.min(reach), blend);
    }
    ground.extend(high)
}
