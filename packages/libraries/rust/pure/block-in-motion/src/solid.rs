//! Props, and the places on props and people that a hand goes to.

use block_in_schema::{Colour, Grip, Hand, Prop, Shape, Spot};
use glam::{Vec2, Vec3};

use crate::act::Keep;
use crate::body::{Figure, Part};
use crate::joint::{forward, right_of};

/// A prop at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Solid {
    pub id: String,
    pub centre: Vec3,
    pub size: Vec3,
    pub shape: Shape,
    /// The bearing its depth points along.
    pub facing: f32,
    /// The ways that its width, its depth and its height point. Each has a length of one.
    pub axes: [Vec3; 3],
    /// Whether it is taken away for the shot. It is not seen, but it throws its shadow.
    pub away: bool,
    /// The share of its glow that it gives, from 0 to 1.
    pub shine: f32,
    /// What carries it in the end, over everything between them: the prop or the person.
    pub root: Option<String>,
    /// The colour of a form of the plain guide, where it has one of its own.
    pub tint: Option<Colour>,
    /// What the plain guide shows of it.
    pub guise: Guise,
}

/// What stands for a prop in the plain guide.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Guise {
    #[default]
    Itself,
    /// It is on something that has forms of its own, and they stand for both.
    Covered,
    Forms(Vec<Solid>),
}

impl Solid {
    /// Whether it is one thing with this name, or a part of the same thing.
    pub fn belongs(&self, name: &str) -> bool {
        self.id == name || self.root.as_deref() == Some(name)
    }

    /// Whether a line goes through the middle of it: a ring is mostly a hole.
    pub fn open(&self) -> bool {
        self.shape == Shape::Ring
    }

    /// A place as seen from its middle: across, along and up.
    pub fn local(&self, place: Vec3) -> Vec3 {
        let away = place - self.centre;
        Vec3::from(self.axes.map(|axis| away.dot(axis)))
    }

    /// The place on its surface that is nearest to another place.
    pub(crate) fn nearest(&self, place: Vec3) -> Vec3 {
        let half = self.size / 2.0;
        let local = self.local(place).clamp(-half, half);
        self.centre + self.axes[0] * local.x + self.axes[1] * local.y + self.axes[2] * local.z
    }

    pub(crate) fn turned(mut self, facing: f32) -> Self {
        self.facing = facing;
        self.axes = [right_of(facing), forward(facing), Vec3::Z];
        self
    }
}

/// A prop where the scene puts it.
pub(crate) fn resting(prop: &Prop) -> Solid {
    let size = Vec3::from(prop.size);
    let centre = Vec2::from(prop.at).extend(size.z.mul_add(0.5, prop.lift));
    Solid {
        id: prop.id.clone(),
        centre,
        size,
        shape: prop.shape,
        facing: 0.0,
        axes: Vec3::AXES,
        away: false,
        shine: 1.0,
        root: None,
        tint: None,
        guise: Guise::Itself,
    }
    .turned(prop.facing)
}

/// A prop in the hand of somebody. `turn` is how far its front is from pointing away from them.
pub(crate) fn in_hand(prop: &Prop, keep: &Keep<'_>, person: &Figure, turn: f32) -> Solid {
    let side = usize::from(keep.hand == Hand::Right);
    let palm = person.hands[side];
    let mut solid = resting(prop).turned(person.facing + prop.facing + turn);
    // Which way it is held does not move a camera that is set for whoever holds it.
    solid.facing = person.facing + prop.facing;
    let long = solid.size.z;
    match keep.grip {
        Grip::Hang => solid.centre = palm - Vec3::Z * long.mul_add(0.5, 0.03),
        Grip::Middle => solid.centre = palm + forward(person.facing) * solid.size.y.mul_add(0.5, 0.02),
        Grip::Tuck => solid.centre = palm - forward(person.facing) * (solid.size.y * 0.5),
        Grip::Upright => {
            // A staff stands on the ground. Anything shorter is held near its foot.
            let high = if long > (palm.z - person.place.z) * 1.15 {
                person.place.z + long / 2.0
            } else {
                long.mul_add(0.5, palm.z - 0.07_f32.min(long / 4.0))
            };
            solid.centre = palm.with_z(high);
        }
        Grip::Point => {
            let up = person.points[side];
            let across = right_of(person.facing + turn).reject_from_normalized(up).normalize_or(Vec3::X);
            solid.axes = [across, up.cross(across), up];
            solid.centre = palm + up * (long / 2.0 - 0.09_f32.min(long / 4.0));
        }
    }
    solid
}

impl Figure {
    /// A grasp closes just above the wrist joint on the posed forearm.
    pub(crate) fn wrist(&self, hand: Hand) -> Option<Vec3> {
        let arm = self.bones.iter().filter(|bone| bone.part == Part::Forearm).nth(usize::from(hand == Hand::Right))?;
        Some(arm.to.lerp(arm.from, 0.12))
    }

    pub(crate) fn nearer_wrist(&self, from: Vec3) -> Option<Hand> {
        let distance = |hand| self.wrist(hand).map(|at| at.distance_squared(from));
        Some(if distance(Hand::Right)? < distance(Hand::Left)? { Hand::Right } else { Hand::Left })
    }
}

/// The place on somebody that a hand coming from `from` gets to.
pub(crate) fn on_body(other: &Figure, spot: Spot, from: Vec3) -> Vec3 {
    let tall = other.trunk;
    let marks = &other.marks;
    let toward = |middle: Vec3, thick: f32| middle + (from - middle).with_z(0.0).normalize_or(Vec3::Y) * (thick * tall);
    match spot {
        Spot::Head => toward(marks.eyes - other.face * (0.05 * other.skull), 0.055 * other.skull / tall),
        Spot::Chest => toward(marks.chest, 0.085),
        Spot::Waist => toward(marks.waist, 0.07),
        Spot::Shoulder => {
            let across = right_of(other.facing) * (0.1 * tall);
            let [left, right] = [marks.shoulders - across, marks.shoulders + across];
            let near = if left.distance_squared(from) < right.distance_squared(from) { left } else { right };
            near + Vec3::Z * (0.01 * tall)
        }
        Spot::Hand => {
            let [left, right] = other.hands;
            if left.distance_squared(from) < right.distance_squared(from) { left } else { right }
        }
        Spot::Wrist => other.nearer_wrist(from).and_then(|hand| other.wrist(hand)).unwrap_or(other.hands[1]),
    }
}
