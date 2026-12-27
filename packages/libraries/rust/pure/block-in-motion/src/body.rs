//! One person as a jointed stand-in.

use block_in_bank::Joint;
use block_in_schema::{Grip, Performer, Wears};
use glam::{Quat, Vec2, Vec3};

use crate::act::{Posture, Touch};
use crate::attend::Attention;
use crate::choose::whole;
use crate::hold::Edge;
use crate::joint::{forward, right_of, turn_between};
use crate::limbs::{Arm, Body, LEG, settle};
use crate::plant::Feet;
use crate::take::Recorded;
use crate::time::{lerp, smooth};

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
    /// The height of somebody of usual build with a body of this size, and with a head of this size.
    pub trunk: f32,
    pub skull: f32,
    /// How broad they are: 1 is usual.
    pub wide: f32,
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
    /// The clothes at this moment.
    pub wears: Wears,
    /// The room that a stunt takes up, while the body is somewhere in it.
    pub loose: Option<Loose>,
    /// Whether the plain guide shows this body, and no solid in its place.
    pub bare: bool,
}

impl Figure {
    /// Right across the face, then positions ahead, aside and up from between the eyes.
    pub fn on_face(&self) -> (Vec3, impl Fn(f32, f32, f32) -> Vec3 + use<>) {
        let marks = self.marks;
        let tall = self.skull;
        let side = right_of(self.gaze);
        let tilt = (marks.crown - marks.chin).normalize_or(Vec3::Z);
        let face = tilt.cross(side);
        (side, move |ahead: f32, aside: f32, up: f32| marks.eyes + (face * ahead + side * aside + tilt * up) * tall)
    }

    /// The ends of each eye and of the lips, shared by sight lines and the jointed guide.
    pub fn features(&self) -> [[Vec3; 2]; 3] {
        let (side, at) = self.on_face();
        let eye = |sign: f32| {
            let eye = at(0.0012, sign * 0.0185, 0.0);
            let half = side * (0.0025 * self.skull);
            [eye - half, eye + half]
        };
        let down = -0.043 - 0.003 * self.jaw;
        [eye(-1.0), eye(1.0), [at(0.0022, -0.011, down), at(0.0022, 0.011, down)]]
    }
}

/// A block of room round a body that rolls, slides or dives. The plain guide shows it in place of the solid, because a
/// model copies the pose of a solid that lies down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loose {
    /// From 0, where only the solid is seen, to 1, where only the room is.
    pub share: f32,
    /// How soft its edges are, from 0 to 1.
    pub soft: f32,
    pub centre: Vec3,
    /// Metres to the right, ahead and up.
    pub size: Vec3,
    /// How high the front end is, as a share of the back. Feet that go first are low.
    pub front: f32,
    /// From right, ahead and up to the ways on the stage.
    pub turn: Quat,
    /// The neck and the way up from it, where the head stays sharp above a soft body.
    pub head: Option<(Vec3, Vec3)>,
}

/// The ways ahead and to the right on the ground.
pub(crate) struct Frame {
    pub ahead: Vec3,
    pub right: Vec3,
}

/// Everything about one moment that does not follow from the walk.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Cue {
    pub attention: Attention,
    /// Metres of active response in the frame of whatever carries the person.
    pub response: Vec3,
    pub lifted: [f32; 2],
    /// How each hand holds something.
    pub grips: [Option<Grip>; 2],
    pub touches: [Option<Touch>; 2],
    pub posture: Posture,
    /// The place under the hips of somebody who sits or lies.
    pub seat: Option<Vec3>,
    /// What they hang from, and the edge that they lie at on the front.
    pub edge: Option<Edge>,
    pub brink: Option<Edge>,
    /// How hard they were just hit, and from which way.
    pub jolt: Vec3,
    /// Metres to the body of somebody who stands in front. A held thing stays on this side of them.
    pub room: Option<f32>,
    /// Their place in the cast.
    pub index: usize,
}

/// The height of somebody of usual build who has a body of this size. A big head takes from the body.
pub(crate) fn trunk(person: &Performer) -> f32 {
    let head = person.build.map_or(1.0, |build| build.head);
    person.height / 0.13_f32.mul_add(head - 1.0, 1.0)
}

pub(crate) fn pose(person: &Performer, ground: Vec2, recorded: &Recorded, time: f32, cue: &Cue) -> Figure {
    let build = person.build.unwrap_or_default();
    let (tall, posture) = (trunk(person), &cue.posture);
    let skull = tall * build.head;
    let Attention { facing, gaze, nod, share: looks } = cue.attention;
    // Somebody who speaks nods a little with each word that matters.
    let nod = nod - 0.05 * posture.stress;
    let lying = posture.prone.max(posture.hang);
    let low = posture.sit.max(posture.kneel).max(posture.lie).max(lying);
    let frame = Frame { ahead: forward(facing), right: right_of(facing) };
    let pose = &recorded.pose;
    let way = |point: Vec3| frame.right * point.x + frame.ahead * point.y + Vec3::Z * point.z;

    let rests = weight(time, cue.index) * stillness(&recorded.feet) * (1.0 - low);
    let shift = frame.right * (rests * 0.02 * tall);
    let centre = ground.extend(0.0) + way(pose.at(Joint::Hips)) * tall + shift;
    // The hip over the leg that carries is the higher one.
    let axis = way(pose.at(Joint::Pelvis)) + Vec3::Z * (rests * 0.07);
    let axis = axis.lerp(frame.right, low).normalize_or(frame.right);
    let Feet { mut ankles, balls: mut toes } = recorded.feet.braced(&frame, centre, tall, posture);
    let hips_at = hips(centre, axis, &ankles, tall);
    let torso = settle(cue, &frame, axis, hips_at, tall, (&mut ankles, &mut toes), recorded.stride);
    // The upper body leans over less than the hips go aside, as it does in life.
    let spine = way(pose.at(Joint::Waist) - pose.at(Joint::Hips)) * tall;
    let upper = |joint: Joint| {
        let point = way(pose.at(joint) - pose.at(Joint::Hips)) * tall - shift * (1.6 * (pose.at(joint).z - 0.55));
        torso.out(point, spine)
    };
    let (waist, chest, neck) = (upper(Joint::Waist), upper(Joint::Chest), upper(Joint::Neck));
    // The shoulders fall away from the neck.
    let neck = neck + torso.up * 0.012 * tall;

    // The skull is stiff: when the face goes up, the crown goes back.
    let level_face = forward(gaze);
    let head = Quat::IDENTITY.lerp(torso.chest, torso.stiff);
    let looking = looks * 0.85;
    let own = Quat::from_axis_angle(Vec3::Z, turn_between(gaze, facing).to_radians());
    let aim = |recorded: Vec3, wanted: Vec3| (own * way(recorded)).lerp(wanted, looking).normalize_or(wanted);
    let face = head * aim(pose.at(Joint::Face), level_face * libm::cosf(nod) + Vec3::Z * libm::sinf(nod));
    let tilt = aim(pose.at(Joint::Crown), Vec3::Z * libm::cosf(nod) - level_face * libm::sinf(nod));
    let tilt = (head * tilt).reject_from_normalized(face).normalize_or(Vec3::Z);
    let nape = (upper(Joint::Skull) - neck).normalize_or(torso.up);
    let chin = neck + nape * tall * 0.045 + face * tall * 0.012;
    let base = neck + nape * tall * 0.06 - tilt * tall * 0.06;
    // A big head grows up and ahead from the same neck.
    let base = base + tilt * ((skull - tall) * -0.045);
    let chin = chin + face * ((skull - tall) * 0.012);
    let crown = base + tilt * skull * 0.175 + face * skull * 0.008;
    let eyes = base + tilt * skull * 0.108 + face * skull * 0.05;

    let mut bones = Vec::with_capacity(25);
    let mut limb = |part: Part, from: Vec3, to: Vec3, a: f32, b: f32| {
        bones.push(Bone { part, from, to, from_radius: a * tall * build.wide, to_radius: b * tall * build.wide });
    };
    limb(Part::Trunk, torso.hips, waist, 0.078, 0.066);
    limb(Part::Trunk, waist, chest, 0.066, 0.084);
    limb(Part::Neck, neck + torso.up * tall * 0.004, chin, 0.034, 0.034);
    let big = build.head / build.wide;
    let jaw = chin + tilt * skull * 0.032 + face * skull * 0.008;
    limb(Part::Head, jaw, crown - tilt * skull * 0.057, 0.041 * big, 0.052 * big);
    // A small nose, so that a still shows which way the head is turned.
    let bridge = eyes + face * skull * 0.006 + tilt * skull * 0.004;
    limb(Part::Nose, bridge, eyes - tilt * skull * 0.024 + face * skull * 0.02, 0.006 * big, 0.0095 * big);

    let mut hands = [Vec3::ZERO; 2];
    let mut points = [Vec3::Z; 2];
    let arms = [Joint::Shoulder, Joint::Elbow, Joint::Wrist]
        .map(|joint| [0, 1].map(|side| torso.out(way(pose.pair(joint, side) - pose.at(Joint::Hips)) * tall, spine)));
    for (side, sign) in [(0_usize, -1.0_f32), (1, 1.0)] {
        let body = Body { cue, frame: &frame, torso: &torso, tall, side, sign };
        let hip = torso.hips + torso.axis * (sign * 0.052 * tall);
        let knee = way(pose.pair(Joint::Knee, side) - pose.pair(Joint::Ankle, side).midpoint(pose.at(Joint::Hips)));
        ankles[side] = body.leg(hip, ankles[side], toes[side], (knee, low), &mut limb);
        let [shoulder, elbow, end] = arms.map(|pair| pair[side]);
        let arm = Arm { shoulder, elbow, wrist: end, fingers: torso.chest * way(pose.pair(Joint::Fingers, side)) };
        limb(Part::Trunk, chest + torso.up * tall * 0.01, shoulder, 0.076, 0.036);
        (hands[side], points[side]) = body.arm(neck, &arm, &mut limb);
    }

    let ground = ground.extend(0.0);
    let ground = ground.lerp(ankles[0].midpoint(ankles[1]) - Vec3::Z * (0.04 * tall), lying);
    let thighs = torso.hips - Vec3::Z * tall * 0.16;
    let marks = Marks {
        crown,
        brow: eyes + tilt * skull * 0.03,
        eyes,
        chin,
        shoulders: neck,
        chest,
        // The waist of the clothes is a little below the joint.
        waist: torso.hips.lerp(waist, 0.6),
        thighs: thighs.lerp(torso.hips.lerp(ground, 0.35), lying),
        feet: ground,
    };
    Figure {
        id: person.id.clone(),
        height: person.height,
        trunk: tall,
        skull,
        wide: build.wide,
        place: ground,
        facing,
        gaze,
        marks,
        hands,
        points,
        chest: torso.ahead,
        face,
        jaw: posture.jaw,
        bones,
        wears: person.worn_at(time).wears,
        loose: None,
        bare: false,
    }
}

/// Which leg carries the weight of somebody who stands, from -1 to 1. People rest on one leg for
/// some seconds and then on the other, and are never quite still.
fn weight(time: f32, index: usize) -> f32 {
    let own = whole(index) * 2.1 + 0.6;
    let slow = libm::sinf(time * 0.62 + own) + libm::sinf(time * 0.37 + own * 1.7) * 0.5;
    let small = libm::sinf(time * 1.9 + own * 0.8) * 0.12;
    (smooth(slow * 0.9 + 0.5) - 0.5) * 1.8 + small
}

/// 1 when both feet are flat on the ground, and 0 when one is in the air.
fn stillness(feet: &Feet) -> f32 {
    let high = (feet.balls[0].z.max(feet.balls[1].z) + (feet.ankles[0].z - feet.ankles[1].z).abs()).max(0.0);
    1.0 - smooth((high - 0.03) / 0.05)
}

/// The middle of the hips, no higher than both legs can reach.
fn hips(at: Vec3, axis: Vec3, ankles: &[Vec3; 2], tall: f32) -> Vec3 {
    let leg = tall * (LEG[0] + LEG[1]) * 0.999;
    let mut high = at.z;
    for (ankle, sign) in ankles.iter().zip([-1.0_f32, 1.0]) {
        let hip = at + axis * (sign * 0.052 * tall);
        let apart = (*ankle - hip).truncate().length_squared();
        let reach = ankle.z + (leg * leg - apart).max(0.01).sqrt() - axis.z * sign * 0.052 * tall;
        // A soft minimum, so that the hips do not jerk when the weight changes legs.
        let blend = smooth((high - reach) / (0.006 * tall) + 0.5);
        high = lerp(high, high.min(reach), blend);
    }
    at.with_z(high)
}
