//! The poses of a body, and its arms and legs.

use block_in_schema::Grip;
use glam::{Quat, Vec3};

use crate::act::Touch;
use crate::body::{Cue, Frame, Part};
use crate::hold::hold;
pub(crate) use crate::joint::LEG;
use crate::joint::{ARM_FOLD, ARMS, Chain};
use crate::time::{lerp, smooth};

/// The upper body: where the hips are, and how it leans.
pub(crate) struct Torso {
    pub hips: Vec3,
    /// From the left hip to the right hip.
    pub axis: Vec3,
    pub up: Vec3,
    pub ahead: Vec3,
    /// How far the head goes with a lean, from 0 to 1.
    pub stiff: f32,
    pub turn: Quat,
    /// The turn of what is above the waist.
    pub chest: Quat,
    /// How far the body leans, how far the back bends on from the waist, and how far one shoulder is up, in radians.
    pub pitch: f32,
    pub curl: f32,
    pub roll: f32,
}

/// From the wrist to the middle of the palm, as a share of the height.
const PALM: f32 = 0.045;
/// How far below level the ball of a flat foot is from the ankle, in radians.
pub(crate) const SLOPE: f32 = 0.48;
/// From the ball target to the sole's centre, and the radius at that centre.
pub(crate) const BALL_RISE: f32 = 0.006;
pub(crate) const BALL_RADIUS: f32 = 0.02;
/// The longest that an arm gets, from the shoulder to the wrist.
const ARM: f32 = 0.322;

/// Bends the body into its pose, and moves the feet of somebody who kneels or lies.
pub(crate) fn settle(
    cue: &Cue,
    frame: &Frame,
    axis: Vec3,
    hips: Vec3,
    tall: f32,
    feet: (&mut [Vec3; 2], &mut [Vec3; 2]),
    stride: f32,
) -> Torso {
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
        let stirrup =
            seat.with_z(seat.z - 0.36 * tall) + frame.right * (sign * 0.17 * tall) + frame.ahead * 0.03 * tall;
        ankles[side] = ankles[side].lerp(stirrup, posture.ride);
        let toe = stirrup + frame.ahead * 0.07 * tall - Vec3::Z * 0.02 * tall;
        toes[side] = toes[side].lerp(toe, posture.ride);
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
    // Nobody gets off a seat without bringing the head over the feet first.
    let rises = 2.2 * posture.sit * (1.0 - posture.sit);
    let lean = 0.72 * posture.bow
        + 0.42 * posture.crouch
        + 0.05 * posture.sit
        + 0.3 * posture.ride
        + rises
        + reach
        + 0.3 * hit;
    let lean = lerp(lean, -1.53, posture.lie);
    // A blow comes from the trunk: it winds up away from the hand, and then turns with it.
    let wound = cue.touches.iter().zip([-1.0, 1.0]).filter_map(|(touch, sign)| {
        let touch = touch.filter(|touch| touch.fist)?;
        Some(sign * (0.4 * touch.back - 0.35 * touch.share))
    });
    let twist = Quat::from_rotation_z(-wound.sum::<f32>());
    let stiff = smooth((lean.abs() - 0.6) / 0.6).max(posture.bow * 0.6).max(hit.abs() * 0.7);
    let (up, ahead, turn) = (Vec3::Z, frame.ahead, Quat::IDENTITY);
    let mut torso = Torso { hips: at, axis, up, ahead, stiff, turn, chest: turn, pitch: lean, curl: 0.0, roll: 0.0 };
    hold(cue, frame, floor, tall, &mut torso, (ankles, toes));
    crate::active::drive(&mut torso, frame, cue, tall);
    // On the front, the neck holds the head up.
    torso.stiff = lerp(torso.stiff, 0.35, posture.prone).min(1.0 - posture.hang);
    let torso = torso.turned(frame, twist);
    // Keep a recovering heel below the hips through a crouch. Otherwise the knee
    // pole can flip as the ankle crosses the hip. Never push the sole into the floor.
    if stride > 0.0 {
        for (ankle, toe) in ankles.iter_mut().zip(toes) {
            let excess = ankle.z - torso.hips.z + 0.205 * tall;
            let clear = (toe.z - 0.025 * tall).max(0.0);
            let lower = excess.clamp(0.0, clear) * stride;
            ankle.z -= lower;
            toe.z -= lower;
        }
    }
    torso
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

/// One arm as it was recorded, on the stage and with the lean of the body.
pub(crate) struct Arm {
    pub shoulder: Vec3,
    pub elbow: Vec3,
    pub wrist: Vec3,
    /// The way that the fingers point.
    pub fingers: Vec3,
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
    /// `bent` is the way that the recorded knee points, and how far the body is from standing.
    pub(crate) fn leg(&self, hip: Vec3, ankle: Vec3, toes: Vec3, bent: (Vec3, f32), limb: &mut Limb<'_>) -> Vec3 {
        let (tall, lie) = (self.tall, self.cue.posture.lie);
        let (recorded, low) = bent;
        // A straight leg says little about where its knee points. The foot says more.
        let astride = self.frame.right * (self.sign * 0.7 * self.cue.posture.ride);
        let forward = self.frame.ahead + Vec3::Z * lie + astride;
        let ahead = ((toes - ankle).normalize_or(self.frame.ahead) * 0.05 + recorded).lerp(forward, low);
        // On a floor the knees go out to the sides. Against a wall they go to the wall.
        let posture = &self.cue.posture;
        let hang = posture.hang;
        let flat = posture.prone.max(hang);
        let aside = self.frame.right * self.sign;
        let out = posture.legs_back().max(hang);
        let guide = |way: Vec3| {
            way.lerp(self.frame.ahead + aside * 0.3, posture.brace)
                .lerp(aside.lerp(self.frame.ahead * 0.5 + aside, hang), out)
        };
        let leg = Chain::leg(tall, self.torso.turn * self.frame.ahead, self.torso.turn * aside, guide(forward));
        let (knee, end) = leg.solve(hip, ankle, guide(ahead));
        let toes = toes + (end - ankle);
        let ankle = end;
        limb(Part::Thigh, hip, knee, 0.052, 0.034);
        limb(Part::Shin, knee, ankle, 0.034, 0.022);
        // `toes` is the ball of the foot. It bends there, so the toes stay down when the heel rises.
        let sole = (toes - ankle).normalize_or(self.frame.ahead);
        let across = sole.cross(Vec3::Z).normalize_or(self.frame.right);
        let along = Quat::from_axis_angle(across, SLOPE) * sole;
        let up = across.cross(along);
        let heel = ankle - (up * 0.04 + along * 0.022) * tall;
        let ball = toes + up * BALL_RISE * tall;
        // Close to the ground the toes are level. In the air they go on with the foot.
        let level = (along.with_z(0.0) + self.frame.ahead * 0.3).normalize_or(along);
        let near = (1.0 - smooth((toes.z / tall - 0.012) / 0.03)) * (1.0 - flat);
        let end = if along.z < 0.0 { along.lerp(level, near).normalize_or(level) } else { along };
        limb(Part::Foot, heel, ball, 0.025, BALL_RADIUS);
        limb(Part::Foot, ball, ball + end.lerp(along, lie) * 0.045 * tall, BALL_RADIUS, 0.014);
        ankle
    }

    /// Where the hand is when it reaches for nothing, from the shoulder and as a share of the height.
    fn rest(&self, arm: &Arm, hang: Vec3) -> Vec3 {
        let posture = &self.cue.posture;
        let ahead = self.torso.ahead;
        let aside = self.frame.right * self.sign;
        // Somebody who stands close to another holds a thing nearer to their own body.
        let near = |share: f32| self.cue.room.map_or(share, |room| share.min((room / self.tall - PALM).max(0.05)));
        // The angles are those of the recording, and the lengths are ours.
        let recorded = (arm.elbow - arm.shoulder).normalize_or(hang) * ARMS[0]
            + (arm.wrist - arm.elbow).normalize_or(hang) * ARMS[1];
        // An arm that holds something still goes a little with each step.
        let beat = (ahead * 0.02 - hang * 0.025) * posture.stress;
        let moves = (recorded - hang * 0.31 - aside * 0.02).clamp_length_max(0.2) * 0.25 + beat * 0.5;
        match self.cue.grips[self.side].filter(|_| posture.lie < 0.3) {
            Some(Grip::Hang) => ahead * near(0.21) + aside * 0.035 + hang * 0.17 + moves,
            Some(Grip::Point) => ahead * near(0.17) + aside * 0.05 + hang * 0.2 + moves,
            Some(Grip::Middle) => ahead * near(0.24) + aside * 0.02 + hang * 0.09 + moves,
            Some(Grip::Tuck) => ahead * near(0.22) + aside * 0.15 + hang * 0.17 + moves,
            Some(Grip::Upright) => ahead * near(0.2) + aside * 0.07 + hang * (0.1 + 0.5 * (0.2 - near(0.2))) + moves,
            None => {
                // The hands of somebody who sits lie on the thighs.
                let sits = hang * 0.273 + ahead * 0.195 + aside * 0.03;
                let lies = hang * 0.31 + aside * 0.03 + ahead * 0.02;
                // Most people speak with one hand, and the other one goes along a little.
                let part = if self.side == self.cue.index % 2 { 0.3 } else { 0.75 };
                let speaks = ahead * 0.19 + aside * 0.045 + hang * 0.16 + beat;
                let rest = recorded.lerp(speaks, posture.gesture * part);
                let rest = rest.lerp(sits, posture.sit).lerp(lies, posture.lie.max(posture.kneel));
                // On the front, the hands are on the floor beside the shoulders.
                let palm = self.frame.ahead * 0.13 + aside * 0.09 - Vec3::Z * 0.13;
                let raised = self.frame.ahead * 0.19 + aside * 0.06 + Vec3::Z * 0.235;
                rest.lerp(palm, posture.prone).lerp(raised, self.cue.lifted[self.side])
            }
        }
    }

    /// The palm, and the way that something points which this hand holds by its base.
    pub(crate) fn arm(&self, neck: Vec3, arm: &Arm, limb: &mut Limb<'_>) -> (Vec3, Vec3) {
        let (tall, torso) = (self.tall, self.torso);
        let aside = self.frame.right * self.sign;
        let touch = self.cue.touches[self.side];
        let shoulder = arm.shoulder;
        let hang = (-Vec3::Z).lerp(-torso.up, torso.stiff);
        let target = wrist(torso, aside, shoulder, shoulder + self.rest(arm, hang) * tall, touch, tall);
        // A free arm bends as it was recorded. One that does something bends back and out.
        let free = (1.0 - touch.map_or(0.0, |touch| touch.share.max(touch.back)))
            * if self.cue.grips[self.side].is_some() { 0.0 } else { 1.0 - self.cue.posture.sit };
        let recorded = (arm.elbow - arm.shoulder.midpoint(arm.wrist)) / tall;
        // As the shoulder passes a planted palm, flare the elbow outward. A backward
        // pole alone passes through the arm axis and flips from above to below the hand.
        let flare = touch
            .map_or(0.0, |t| t.holds * smooth((ARMS[0] - target.distance(shoulder) / tall) / (ARMS[0] - ARM_FOLD)));
        let usual = -torso.ahead + hang * 0.2 + aside * (0.35 + flare);
        let out = (usual * 0.02).lerp(usual * 0.004 + recorded, free);
        let chain = Chain::arm(tall, torso.ahead, torso.chest * aside);
        let (mut elbow, mut grasp) = chain.solve(shoulder, target, out);
        // The palm follows the forearm, so the wrist moves until the palm is there.
        if let Some(touch) = touch.filter(|touch| touch.share > 0.0) {
            for _ in 0..6 {
                let palm = grasp + (grasp - elbow).normalize_or(Vec3::NEG_Z) * tall * PALM;
                let wish = grasp + (touch.place - palm) * touch.share.powi(4);
                let goal = shoulder + (wish - shoulder).clamp_length_max(ARM * tall);
                (elbow, grasp) = chain.solve(shoulder, goal, out);
            }
        }
        limb(Part::Shoulder, neck + torso.up * tall * 0.008, shoulder, 0.033, 0.035);
        limb(Part::UpperArm, shoulder, elbow, 0.034, 0.025);
        limb(Part::Forearm, elbow, grasp, 0.025, 0.018);
        let palm = (grasp - elbow).normalize_or(Vec3::NEG_Z);
        let loose = palm.lerp(arm.fingers, 0.7 * free).normalize_or(palm);
        self.hand(grasp, loose, limb);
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
        let closed = self.cue.grips[side].is_some() || touch.is_some_and(|touch| touch.fist || touch.shut);
        let flat = touch.map_or(0.0, |touch| touch.share);
        let inward = -self.frame.right * self.sign;
        let knuckles = wrist + palm * tall * 0.048;
        // Over an edge the fingers bend away from the arm, on to the top.
        let holds = touch.map_or(0.0, |touch| touch.holds);
        let curl = if holds > 0.5 {
            self.frame.ahead * 0.045
        } else if closed {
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
    let wrist = shoulder + away / far * (far - PALM * tall).clamp(ARM_FOLD * tall, ARM * tall);
    // On an arc and not on a line, so that a hand goes round the body and not through it.
    let arc = (torso.ahead * 0.5 + out * 0.5) * (0.07 * tall * 4.0 * touch.share * (1.0 - touch.share));
    ready.lerp(wrist, touch.share) + arc
}
