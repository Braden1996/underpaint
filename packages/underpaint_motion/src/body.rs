//! One person as a jointed stand-in.

use glam::{Quat, Vec2, Vec3};
use underpaint_schema::{Grip, Pace, Performer};

use crate::act::{Posture, Touch};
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

struct Frame {
    ahead: Vec3,
    right: Vec3,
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
    /// Their place in the cast.
    pub index: usize,
}

/// The upper body: where the hips are, and how it leans.
struct Torso {
    hips: Vec3,
    up: Vec3,
    ahead: Vec3,
    /// How far the head goes with a lean, from 0 to 1.
    stiff: f32,
    turn: Quat,
}

pub(crate) fn pose(person: &Performer, track: &Track, time: f32, cue: &Cue) -> Figure {
    let tall = person.height;
    let ground = track.place(time);
    let heading = track.heading(time);
    let stands = track.stands(time);
    let posture = &cue.posture;
    let low = posture.sit.max(posture.kneel).max(posture.lie);
    let eyes = ground.extend(tall * 0.35_f32.mul_add(-low, 0.93));
    let turn = cue.look.map_or(0.0, |(at, share)| turn_between(heading, bearing_of((at - eyes).truncate())) * share);
    let body_turn = (turn.abs() - HEAD_EASY).max(0.0).copysign(turn) * stands * (1.0 - low);
    let facing = heading + body_turn;
    let gaze = facing + (turn - body_turn).clamp(-HEAD_MOST, HEAD_MOST) * (1.0 - posture.lie);
    let nod = cue.look.map_or(0.0, |(at, share)| {
        let flat = (at - eyes).truncate().length().max(0.3);
        libm::atan2f(at.z - eyes.z, flat).clamp(-0.5, 0.4) * share * (1.0 - posture.lie)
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
    for (side, sign) in [(0_usize, -1.0_f32), (1, 1.0)] {
        let twist = frame.ahead * (stride * sign * 0.05 * tall);
        let hip = torso.hips + frame.right * (sign * 0.052 * tall);
        let ahead_of_foot = (toes[side] - ankles[side]).lerp(frame.ahead + Vec3::Z * posture.lie, low);
        let knee = bend(hip, ankles[side], tall * 0.245, tall * 0.245, ahead_of_foot);
        limb(Part::Thigh, hip, knee, 0.052, 0.034);
        limb(Part::Shin, knee, ankles[side], 0.034, 0.022);
        limb(Part::Foot, ankles[side] - Vec3::Z * tall * 0.01, toes[side], 0.024, 0.017);

        let shoulder = neck + frame.right * (sign * 0.106 * tall) - torso.up * tall * 0.018 - twist;
        let swing = (if side == 0 { stride } else { -stride } * 0.62).clamp(-0.6, 0.6);
        let hang = (-Vec3::Z).lerp(-torso.up, torso.stiff);
        let grip = cue.grips[side].filter(|_| posture.lie < 0.3);
        let rest = match grip {
            Some(Grip::Hang) => torso.ahead * 0.21 + frame.right * (sign * 0.035) + hang * 0.17,
            Some(Grip::Point) => torso.ahead * 0.17 + frame.right * (sign * 0.05) + hang * 0.2,
            Some(Grip::Upright) => torso.ahead * 0.2 + frame.right * (sign * 0.07) + hang * 0.1,
            None => {
                let bent = if runs { 0.10 } else { 0.012 + 0.03 * moving };
                let down = hang * (0.322 - bent) * libm::cosf(swing);
                // The hands of somebody who sits lie on the thighs.
                let ahead = 0.322_f32.mul_add(libm::sinf(swing), 0.02 + bent * 0.6) + 0.17 * posture.sit;
                down * (1.0 - 0.12 * posture.sit) + torso.ahead * ahead + frame.right * (sign * 0.03)
            }
        };
        let mut hand = arm(&torso, frame.right * sign, shoulder, shoulder + rest * tall, cue.touches[side], tall);
        let out = -torso.ahead + hang * 0.2 + frame.right * (sign * 0.35);
        let mut elbow = bend(shoulder, hand, tall * 0.168, tall * 0.158, out);
        // The palm follows the forearm, so the wrist moves until the palm is there.
        if let Some(touch) = cue.touches[side].filter(|touch| touch.share > 0.0) {
            for _ in 0..6 {
                let palm = hand + (hand - elbow).normalize_or(Vec3::NEG_Z) * tall * PALM;
                let wish = hand + (touch.place - palm) * touch.share.powi(4);
                hand = shoulder + (wish - shoulder).clamp_length(0.07 * tall, ARM * tall);
                elbow = bend(shoulder, hand, tall * 0.168, tall * 0.158, out);
            }
        }
        limb(Part::Shoulder, neck + torso.up * tall * 0.008, shoulder, 0.033, 0.035);
        limb(Part::UpperArm, shoulder, elbow, 0.034, 0.025);
        limb(Part::Forearm, elbow, hand, 0.025, 0.018);
        let palm = (hand - elbow).normalize_or(Vec3::NEG_Z);
        let closed = cue.grips[side].is_some() || cue.touches[side].is_some_and(|touch| touch.fist);
        let flat = cue.touches[side].map_or(0.0, |touch| touch.share);
        let inward = -frame.right * sign;
        let knuckles = hand + palm * tall * 0.048;
        // Closed round something, flat against something, or loose.
        let curl = if closed {
            inward * 0.026 - palm * 0.012
        } else {
            (palm * 0.04 + inward * 0.016).lerp(torso.up * 0.045, flat)
        };
        limb(Part::Hand, hand, knuckles, 0.0165, 0.0195);
        limb(Part::Hand, knuckles, knuckles + curl * tall, 0.0165, 0.011);
        let thumb = (palm.cross(inward) * sign).normalize_or(torso.ahead);
        let root = hand + (palm * 0.014 + thumb * 0.012) * tall;
        limb(Part::Hand, root, root + (palm * 0.028 + thumb * 0.012 + inward * 0.012) * tall, 0.0095, 0.007);
        limb(Part::Trunk, chest + torso.up * tall * 0.01, shoulder - torso.up * tall * 0.012, 0.076, 0.036);
        hands[side] = hand + palm * tall * PALM;
        // A blade is held up and ahead, goes back over the shoulder, and then follows the arm.
        let touch = cue.touches[side].unwrap_or(Touch { place: Vec3::ZERO, share: 0.0, back: 0.0, fist: false });
        let ready = (torso.ahead * 0.8 + torso.up * 0.55).lerp(torso.up - torso.ahead * 0.7, touch.back);
        points[side] = ready.lerp((touch.place - shoulder).normalize_or(palm), touch.share).normalize_or(Vec3::Z);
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
    Figure { id, height: tall, place, facing, gaze, marks, hands, points, chest: torso.ahead, face, jaw: posture.jaw, bones }
}

/// From the wrist to the middle of the palm, as a share of the height.
const PALM: f32 = 0.045;
/// The longest that an arm gets, from the shoulder to the wrist.
const ARM: f32 = 0.322;

/// Bends the body into its pose, and moves the feet of somebody who kneels or lies.
fn settle(cue: &Cue, frame: &Frame, hips: Vec3, tall: f32, feet: (&mut [Vec3; 2], &mut [Vec3; 2])) -> Torso {
    let posture = &cue.posture;
    let mut at = hips;
    let mut go = |to: Vec3, share: f32| at = at.lerp(to, share);
    let floor = hips.with_z(0.0);
    go(floor - frame.ahead * 0.07 * tall + Vec3::Z * 0.27 * tall, posture.crouch);
    go(floor + Vec3::Z * 0.29 * tall, posture.kneel);
    let seat = cue.seat.unwrap_or(floor - frame.ahead * 0.25 * tall + Vec3::Z * 0.2 * tall);
    go(seat + Vec3::Z * 0.075 * tall, posture.sit);
    let bed = cue.seat.map_or(0.0, |seat| seat.z);
    go(floor - frame.ahead * 0.47 * tall + Vec3::Z * (0.08 * tall + bed), posture.lie);
    let (ankles, toes) = feet;
    for (side, sign) in [(0_usize, -1.0_f32), (1, 1.0)] {
        let line = floor + frame.right * (sign * 0.055 * tall);
        let back = line - frame.ahead * 0.21 * tall + Vec3::Z * 0.05 * tall;
        ankles[side] = ankles[side].lerp(back, posture.kneel);
        toes[side] = toes[side].lerp(back - frame.ahead * 0.07 * tall - Vec3::Z * 0.03 * tall, posture.kneel);
        let flat = line + Vec3::Z * (0.045 * tall + bed);
        ankles[side] = ankles[side].lerp(flat, posture.lie);
        toes[side] = toes[side].lerp(flat + (Vec3::Z + frame.right * (sign * 0.5)) * 0.1 * tall, posture.lie);
    }
    // To a place out of reach, the body leans first.
    let far = cue.touches.iter().zip([-1.0, 1.0]).filter_map(|(touch, sign)| {
        let touch = (*touch)?;
        let lean = lean_to(at + frame.right * (sign * 0.106 * tall), touch.place, frame, tall);
        Some(lean * touch.share - 0.12 * touch.back)
    });
    let reach = far.fold(0.0, |most: f32, lean| if lean.abs() > most.abs() { lean } else { most });
    let hit = cue.jolt.dot(frame.ahead);
    let lean = 0.72 * posture.bow + 0.42 * posture.crouch + 0.05 * posture.sit + reach + 0.3 * hit;
    let lean = lerp(lean, -1.53, posture.lie);
    let turn = Quat::from_axis_angle(frame.right, -lean);
    let stiff = smooth((lean.abs() - 0.6) / 0.6).max(posture.bow * 0.6).max(hit.abs() * 0.7);
    Torso { hips: at, up: turn * Vec3::Z, ahead: turn * frame.ahead, stiff, turn }
}

/// How far a body leans, in radians, before its arm is long enough. To a place that stays out of
/// reach it leans as far as that helps: to a high place not at all, because the shoulder sinks.
fn lean_to(hips: Vec3, place: Vec3, frame: &Frame, tall: f32) -> f32 {
    const STEPS: u8 = 24;
    let short = |lean: f32| {
        let (sin, cos) = libm::sincosf(lean);
        let shoulder = hips + (Vec3::Z * cos + frame.ahead * sin) * (0.277 * tall);
        (shoulder.distance(place) - (ARM + PALM) * tall * 0.985).max(0.0)
    };
    let mut best = (short(0.0), 0.0);
    for step in 1..=STEPS {
        let lean = f32::from(step) * 0.03;
        let left = short(lean);
        if best.0 <= 0.0 || left >= best.0 {
            break;
        }
        best = (left, lean);
    }
    best.1
}

/// Where the wrist is, between its rest and what it reaches for.
fn arm(torso: &Torso, out: Vec3, shoulder: Vec3, rest: Vec3, touch: Option<Touch>, tall: f32) -> Vec3 {
    let Some(touch) = touch else { return rest };
    let drawn = shoulder + (out * 0.12 - torso.ahead * 0.12 + torso.up * 0.14) * tall;
    let ready = rest.lerp(drawn, touch.back);
    let away = touch.place - shoulder;
    let far = away.length().max(1e-3);
    let wrist = shoulder + away / far * (far - PALM * tall).clamp(0.07 * tall, ARM * tall);
    // On an arc and not on a line, so that a hand goes round the body and not through it.
    let arc = (torso.ahead * 0.5 + out * 0.5) * (0.07 * tall * 4.0 * touch.share * (1.0 - touch.share));
    ready.lerp(wrist, touch.share) + arc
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
