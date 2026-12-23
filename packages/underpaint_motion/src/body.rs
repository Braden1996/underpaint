//! One person as a jointed stand-in.

use glam::{Quat, Vec2, Vec3};
use underpaint_schema::{Grip, Pace, Performer};

use crate::act::{Posture, Touch};
use crate::gait::{self, Step};
use crate::joint::{bearing_of, forward, right_of, turn_between};
use crate::limbs::{Body, Gait, settle};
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
    /// The way that something points which each hand holds by its base.
    pub points: [Vec3; 2],
    /// The way that the front of the chest and the face point.
    pub chest: Vec3,
    pub face: Vec3,
    /// How open the mouth is, from 0 to 1.
    pub jaw: f32,
    pub bones: Vec<Bone>,
}

/// How far the head turns before the body has to follow, and how far it can turn at all.
const HEAD_EASY: f32 = 35.0;
const HEAD_MOST: f32 = 70.0;

/// The ways ahead and to the right on the ground.
pub(crate) struct Frame {
    pub ahead: Vec3,
    pub right: Vec3,
}

/// Everything about one moment that does not follow from the walk.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Cue {
    /// What is looked at, and how completely.
    pub look: Option<(Vec3, f32)>,
    /// How each hand holds something.
    pub grips: [Option<Grip>; 2],
    pub touches: [Option<Touch>; 2],
    pub posture: Posture,
    /// The place under the hips of somebody who sits or lies.
    pub seat: Option<Vec3>,
    /// How hard they were just hit, and from which way.
    pub jolt: Vec3,
    /// Metres to the body of somebody who stands in front. A held thing stays on this side of them.
    pub room: Option<f32>,
    /// Their place in the cast.
    pub index: usize,
}

pub(crate) fn pose(person: &Performer, track: &Track, time: f32, cue: &Cue) -> Figure {
    let tall = person.height;
    let ground = track.place(time);
    let heading = track.heading(time);
    let stands = track.stands(time);
    let posture = &cue.posture;
    let low = posture.sit.max(posture.kneel).max(posture.lie);
    let level_eyes = ground.extend(tall * 0.35_f32.mul_add(-low, 0.93));
    let turn =
        cue.look.map_or(0.0, |(at, share)| turn_between(heading, bearing_of((at - level_eyes).truncate())) * share);
    let body_turn = (turn.abs() - HEAD_EASY).max(0.0).copysign(turn) * stands * (1.0 - low);
    let facing = heading + body_turn;
    let gaze = facing + (turn - body_turn).clamp(-HEAD_MOST, HEAD_MOST) * (1.0 - posture.lie);
    let nod = cue.look.map_or(0.0, |(at, share)| {
        let flat = (at - level_eyes).truncate().length().max(0.3);
        libm::atan2f(at.z - level_eyes.z, flat).clamp(-0.5, 0.4) * share * (1.0 - posture.lie)
    });

    let steps = feet(track, time, tall);
    let frame = Frame { ahead: forward(facing), right: right_of(facing) };
    let shuffle = turning(track, time, body_turn, cue.look) * (1.0 - low);
    let (mut ankles, mut toes) = plant(ground, &frame, &steps, tall, shuffle);

    // Slow breathing, out of step from person to person, so that nobody freezes.
    let breath = libm::sinf(time.mul_add(1.5, [0.0, 2.1, 4.0, 5.2][cue.index % 4]));
    let moving = 1.0 - stands;
    let runs = track.walk(time).is_some_and(|walk| walk.pace == Pace::Run);
    let lean = frame.ahead * tall * moving * if runs { 0.09 } else { 0.025 };
    let hips_at = hips(ground, &frame, &ankles, tall, moving * if runs { 0.03 } else { 0.0 });
    let torso = settle(cue, &frame, hips_at, tall, (&mut ankles, &mut toes));
    let stride = (steps[1].along - steps[0].along) / tall;
    let level = |share: f32, forward: f32| torso.hips + torso.up * tall * (share - 0.53) + lean * forward;
    let sway = frame.right * (breath * 0.004 * stands * tall);

    let waist = level(0.60, 0.2) + sway;
    let chest = level(0.72, 0.6) + sway + Vec3::Z * (breath * 0.0025);
    let neck = level(0.825, 1.0) + sway + Vec3::Z * (breath * 0.0025);
    // The skull is stiff: when the face goes up, the crown goes back.
    let level_face = forward(gaze);
    let head = Quat::IDENTITY.lerp(torso.turn, torso.stiff);
    let face = head * (level_face * libm::cosf(nod) + Vec3::Z * libm::sinf(nod));
    let tilt = head * (Vec3::Z * libm::cosf(nod) - level_face * libm::sinf(nod));
    let chin = neck + Vec3::Z.lerp(torso.up, torso.stiff) * tall * 0.045 + face * tall * 0.012;
    let crown = neck + tilt * tall * 0.175 + face * tall * 0.008;
    let eyes = neck + tilt * tall * 0.108 + face * tall * 0.05;

    let mut bones = Vec::with_capacity(25);
    let mut limb = |part: Part, from: Vec3, to: Vec3, a: f32, b: f32| {
        bones.push(Bone { part, from, to, from_radius: a * tall, to_radius: b * tall });
    };
    limb(Part::Trunk, torso.hips, waist, 0.078, 0.066);
    limb(Part::Trunk, waist, chest, 0.066, 0.084);
    limb(Part::Neck, neck + torso.up * tall * 0.004, chin, 0.034, 0.034);
    limb(Part::Head, chin + tilt * tall * 0.032 + face * tall * 0.008, crown - tilt * tall * 0.057, 0.041, 0.052);
    // A small nose, so that a still shows which way the head is turned.
    let bridge = eyes + face * tall * 0.006 + tilt * tall * 0.004;
    limb(Part::Nose, bridge, eyes - tilt * tall * 0.024 + face * tall * 0.02, 0.006, 0.0095);

    let mut hands = [Vec3::ZERO; 2];
    let mut points = [Vec3::Z; 2];
    let gait = Gait { stride, moving, runs };
    for (side, sign) in [(0_usize, -1.0_f32), (1, 1.0)] {
        let body = Body { cue, frame: &frame, torso: &torso, tall, side, sign };
        body.leg(ankles[side], toes[side], low, &mut limb);
        limb(Part::Trunk, chest + torso.up * tall * 0.01, body.shoulder(neck, stride), 0.076, 0.036);
        (hands[side], points[side]) = body.arm(neck, &gait, &mut limb);
    }

    let marks = Marks {
        crown,
        brow: eyes + tilt * tall * 0.03,
        eyes,
        chin,
        shoulders: neck,
        chest,
        waist,
        thighs: torso.hips - Vec3::Z * tall * 0.16,
        feet: ground.extend(0.0),
    };
    let place = ground.extend(0.0);
    let id = person.id.clone();
    Figure {
        id,
        height: tall,
        place,
        facing,
        gaze,
        marks,
        hands,
        points,
        chest: torso.ahead,
        face,
        jaw: posture.jaw,
        bones,
    }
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
