//! The poses of a body, and its arms and legs.

use glam::{Quat, Vec3};
use underpaint_schema::Grip;

use crate::act::Touch;
use crate::body::{Cue, Frame, Part};
use crate::joint::bend;
use crate::time::{lerp, smooth};

/// The upper body: where the hips are, and how it leans.
pub(crate) struct Torso {
    pub hips: Vec3,
    pub up: Vec3,
    pub ahead: Vec3,
    /// How far the head goes with a lean, from 0 to 1.
    pub stiff: f32,
    pub turn: Quat,
}

/// From the wrist to the middle of the palm, as a share of the height.
const PALM: f32 = 0.045;
/// The longest that an arm gets, from the shoulder to the wrist.
const ARM: f32 = 0.322;

/// Bends the body into its pose, and moves the feet of somebody who kneels or lies.
pub(crate) fn settle(cue: &Cue, frame: &Frame, hips: Vec3, tall: f32, feet: (&mut [Vec3; 2], &mut [Vec3; 2])) -> Torso {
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

/// How a walk goes at this moment.
pub(crate) struct Gait {
    /// How far the right foot is ahead of the left, as a share of the height.
    pub stride: f32,
    /// 0 for somebody who stands, 1 for somebody who walks.
    pub moving: f32,
    pub runs: bool,
}

/// One side of a body: 0 and -1 for the left, 1 and 1 for the right.
pub(crate) struct Body<'a> {
    pub cue: &'a Cue,
    pub frame: &'a Frame,
    pub torso: &'a Torso,
    pub tall: f32,
    pub side: usize,
    pub sign: f32,
}

/// Takes a limb: its part, both ends, and the radius at both ends as a share of the height.
type Limb<'a> = dyn FnMut(Part, Vec3, Vec3, f32, f32) + 'a;

impl Body<'_> {
    pub(crate) fn leg(&self, ankle: Vec3, toes: Vec3, low: f32, limb: &mut Limb<'_>) {
        let (tall, lie) = (self.tall, self.cue.posture.lie);
        let hip = self.torso.hips + self.frame.right * (self.sign * 0.052 * tall);
        let ahead = (toes - ankle).lerp(self.frame.ahead + Vec3::Z * lie, low);
        let knee = bend(hip, ankle, tall * 0.245, tall * 0.245, ahead);
        limb(Part::Thigh, hip, knee, 0.052, 0.034);
        limb(Part::Shin, knee, ankle, 0.034, 0.022);
        limb(Part::Foot, ankle - Vec3::Z * tall * 0.01, toes, 0.024, 0.017);
    }

    /// The joint of the arm. The shoulders turn against the hips in a walk.
    pub(crate) fn shoulder(&self, neck: Vec3, stride: f32) -> Vec3 {
        let twist = self.frame.ahead * (stride * self.sign * 0.05);
        neck + (self.frame.right * (self.sign * 0.106) - self.torso.up * 0.018 - twist) * self.tall
    }

    /// Where the hand is when it reaches for nothing, from the shoulder and as a share of the height.
    fn rest(&self, gait: &Gait, hang: Vec3) -> Vec3 {
        let posture = &self.cue.posture;
        let ahead = self.torso.ahead;
        let aside = self.frame.right * self.sign;
        // Somebody who stands close to another holds a thing nearer to their own body.
        let near = |share: f32| self.cue.room.map_or(share, |room| share.min((room / self.tall - PALM).max(0.05)));
        match self.cue.grips[self.side].filter(|_| posture.lie < 0.3) {
            Some(Grip::Hang) => ahead * near(0.21) + aside * 0.035 + hang * 0.17,
            Some(Grip::Point) => ahead * near(0.17) + aside * 0.05 + hang * 0.2,
            Some(Grip::Upright) => ahead * near(0.2) + aside * 0.07 + hang * (0.1 + 0.5 * (0.2 - near(0.2))),
            None => {
                let swing = (-self.sign * gait.stride * 0.62).clamp(-0.6, 0.6);
                let bent = if gait.runs { 0.10 } else { 0.012 + 0.03 * gait.moving };
                let down = hang * (0.322 - bent) * libm::cosf(swing);
                // The hands of somebody who sits lie on the thighs.
                let far = 0.322_f32.mul_add(libm::sinf(swing), 0.02 + bent * 0.6) + 0.17 * posture.sit;
                down * (1.0 - 0.12 * posture.sit) + ahead * far + aside * 0.03
            }
        }
    }

    /// The palm, and the way that something points which this hand holds by its base.
    pub(crate) fn arm(&self, neck: Vec3, gait: &Gait, limb: &mut Limb<'_>) -> (Vec3, Vec3) {
        let (tall, torso) = (self.tall, self.torso);
        let aside = self.frame.right * self.sign;
        let touch = self.cue.touches[self.side];
        let shoulder = self.shoulder(neck, gait.stride);
        let hang = (-Vec3::Z).lerp(-torso.up, torso.stiff);
        let mut grasp = wrist(torso, aside, shoulder, shoulder + self.rest(gait, hang) * tall, touch, tall);
        let out = -torso.ahead + hang * 0.2 + aside * 0.35;
        let mut elbow = bend(shoulder, grasp, tall * 0.168, tall * 0.158, out);
        // The palm follows the forearm, so the wrist moves until the palm is there.
        if let Some(touch) = touch.filter(|touch| touch.share > 0.0) {
            for _ in 0..6 {
                let palm = grasp + (grasp - elbow).normalize_or(Vec3::NEG_Z) * tall * PALM;
                let wish = grasp + (touch.place - palm) * touch.share.powi(4);
                grasp = shoulder + (wish - shoulder).clamp_length(0.07 * tall, ARM * tall);
                elbow = bend(shoulder, grasp, tall * 0.168, tall * 0.158, out);
            }
        }
        limb(Part::Shoulder, neck + torso.up * tall * 0.008, shoulder, 0.033, 0.035);
        limb(Part::UpperArm, shoulder, elbow, 0.034, 0.025);
        limb(Part::Forearm, elbow, grasp, 0.025, 0.018);
        let palm = (grasp - elbow).normalize_or(Vec3::NEG_Z);
        self.hand(grasp, palm, limb);
        // A blade is held up and ahead, goes back over the shoulder, and then follows the arm.
        let (back, share) = touch.map_or((0.0, 0.0), |touch| (touch.back, touch.share));
        let ready = (torso.ahead * 0.8 + torso.up * 0.55).lerp(torso.up - torso.ahead * 0.7, back);
        let there = touch.map_or(palm, |touch| (touch.place - shoulder).normalize_or(palm));
        (grasp + palm * tall * PALM, ready.lerp(there, share).normalize_or(Vec3::Z))
    }

    /// The hand from the wrist on: closed round something, flat against something, or loose.
    fn hand(&self, wrist: Vec3, palm: Vec3, limb: &mut Limb<'_>) {
        let (tall, side) = (self.tall, self.side);
        let touch = self.cue.touches[side];
        let closed = self.cue.grips[side].is_some() || touch.is_some_and(|touch| touch.fist);
        let flat = touch.map_or(0.0, |touch| touch.share);
        let inward = -self.frame.right * self.sign;
        let knuckles = wrist + palm * tall * 0.048;
        let curl = if closed {
            inward * 0.026 - palm * 0.012
        } else {
            (palm * 0.04 + inward * 0.016).lerp(self.torso.up * 0.045, flat)
        };
        limb(Part::Hand, wrist, knuckles, 0.0165, 0.0195);
        limb(Part::Hand, knuckles, knuckles + curl * tall, 0.0165, 0.011);
        let thumb = (palm.cross(inward) * self.sign).normalize_or(self.torso.ahead);
        let root = wrist + (palm * 0.014 + thumb * 0.012) * tall;
        limb(Part::Hand, root, root + (palm * 0.028 + thumb * 0.012 + inward * 0.012) * tall, 0.0095, 0.007);
    }
}

/// Where the wrist is, between its rest and what it reaches for.
fn wrist(torso: &Torso, out: Vec3, shoulder: Vec3, rest: Vec3, touch: Option<Touch>, tall: f32) -> Vec3 {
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
