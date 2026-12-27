//! Triangles for people and props.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use block_in_motion::{Figure, Guise, Moment, Part as Limb, Solid};
use block_in_schema::{Colour, Shape};
use glam::Vec3;

use crate::melt::melt;
use crate::num::real;

/// Corners round a limb, and rings on each of its round ends.
pub(crate) const ROUND: usize = 24;
const END: usize = 7;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Corner {
    pub place: Vec3,
    pub normal: Vec3,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Face {
    pub corners: [usize; 3],
    pub part: usize,
}

/// Whose surface it is, by its place in the scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Owner {
    Person(usize),
    Prop(usize),
}

/// What a surface is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skin {
    /// Face, neck and hands.
    Bare,
    Top,
    Legs,
    Shoes,
    Hair,
    Eyes,
    Thing,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Part {
    pub owner: Owner,
    pub skin: Skin,
    /// Not seen by this camera. It throws its shadow all the same.
    pub away: bool,
    /// Its own colour in the plain guide.
    pub tint: Option<Colour>,
}

#[derive(Debug, Default)]
pub(crate) struct Mesh {
    pub corners: Vec<Corner>,
    pub faces: Vec<Face>,
    pub parts: Vec<Part>,
}

/// How far the waist is from the line between the hips and the neck before the solid of somebody bends there, as a share of
/// their height.
const BENT: f32 = 0.012;

impl Mesh {
    /// Bodies without clothes or faces.
    pub(crate) fn bare(moment: &Moment) -> Self {
        let mut mesh = Self::default();
        for (index, person) in moment.people.iter().enumerate() {
            mesh.body(index, person);
        }
        mesh.things(moment);
        mesh
    }

    /// A tall solid with a ball on it for each person.
    pub(crate) fn shapes(moment: &Moment, skip: &[Owner]) -> Self {
        let mut mesh = Self::default();
        for (index, person) in moment.people.iter().enumerate() {
            if skip.contains(&Owner::Person(index)) {
                continue;
            }
            if person.bare {
                mesh.body(index, person);
            } else {
                mesh.shape(index, person);
            }
        }
        mesh.unheld(moment, skip);
        mesh
    }

    fn shape(&mut self, index: usize, person: &Figure) {
        let tall = person.trunk;
        let feet: Vec<Vec3> =
            person.bones.iter().filter(|bone| bone.part == Limb::Foot).map(|bone| bone.from).collect();
        let hips = person.bones.first().map_or(person.marks.waist, |bone| bone.from);
        let ground = feet.iter().sum::<Vec3>() / real(feet.len().max(1));
        let ground = ground + (hips - ground).normalize_or(Vec3::Z) * (0.07 * tall);
        let neck = person.marks.chest.lerp(person.marks.shoulders, 0.4);
        self.part(Owner::Person(index), Skin::Top);
        let broad = tall * person.wide;
        let (base, first) = (self.corners.len(), self.faces.len());
        self.limb(ground, hips, 0.085 * broad, 0.095 * broad);
        // The back of somebody who lies on the front bends at the waist.
        let waist = person.bones.first().map_or(hips, |bone| bone.to);
        let off = (waist - hips).reject_from(neck - hips).length();
        let bent = off > BENT * tall && (waist - hips).normalize_or(Vec3::Z).z.abs() < 0.5;
        let low = if bent { waist } else { hips };
        if bent {
            self.limb(hips, waist, 0.095 * broad, 0.097 * broad);
        }
        self.limb(low, neck, 0.095 * broad, 0.105 * broad);
        // The long sides of a limb are flat, and a block needs corners there.
        if person.loose.is_some() {
            self.finer(first);
            self.finer(first);
        }
        // The head shows which way they look.
        for bone in person.bones.iter().filter(|bone| matches!(bone.part, Limb::Head | Limb::Nose | Limb::Neck)) {
            self.limb(bone.from, bone.to, bone.from_radius, bone.to_radius);
        }
        if let Some(loose) = &person.loose {
            melt(&mut self.corners[base..], loose);
        }
    }

    /// Cuts every face from here on into four, without a change of its form.
    fn finer(&mut self, first: usize) {
        for face in self.faces.split_off(first) {
            let [a, b, c] = face.corners;
            let base = self.corners.len();
            for (one, other) in [(a, b), (b, c), (c, a)] {
                let (one, other) = (self.corners[one], self.corners[other]);
                let normal = (one.normal + other.normal).normalize_or(one.normal);
                self.corners.push(Corner { place: one.place.midpoint(other.place), normal });
            }
            let [ab, bc, ca] = [base, base + 1, base + 2];
            for corners in [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]] {
                self.faces.push(Face { corners, part: face.part });
            }
        }
    }

    /// The place, without people or what is in their hands.
    pub(crate) fn empty(moment: &Moment, skip: &[Owner]) -> Self {
        let mut mesh = Self::default();
        mesh.unheld(moment, skip);
        mesh
    }

    /// Everything but the small things in a hand. Without the hand they would float, and a model films them so.
    fn unheld(&mut self, moment: &Moment, skip: &[Owner]) {
        let hands = moment.people.iter().flat_map(|person| &person.bones).filter(|bone| bone.part == Limb::Hand);
        let hands: Vec<Vec3> = hands.map(|bone| bone.to).collect();
        let shown =
            |prop: &Solid| prop.size.max_element() > 0.6 || hands.iter().all(|hand| hand.distance(prop.centre) > 0.3);
        for (index, prop) in moment.props.iter().enumerate() {
            if skip.contains(&Owner::Prop(index)) {
                continue;
            }
            match &prop.guise {
                Guise::Covered => {}
                Guise::Itself if !shown(prop) => {}
                Guise::Itself => self.thing(index, prop, prop.away),
                // A shot removes the owner after its forms have been made. They still cast their shadows.
                Guise::Forms(forms) => forms.iter().for_each(|form| self.thing(index, form, prop.away)),
            }
        }
    }

    fn things(&mut self, moment: &Moment) {
        for (index, prop) in moment.props.iter().enumerate() {
            self.thing(index, prop, prop.away);
        }
    }

    fn thing(&mut self, index: usize, prop: &Solid, away: bool) {
        self.part(Owner::Prop(index), Skin::Thing);
        self.solid(prop);
        if let Some(part) = self.parts.last_mut() {
            part.away = away;
            part.tint = prop.tint;
        }
    }

    /// Everybody in their clothes.
    pub(crate) fn dressed(moment: &Moment) -> Self {
        let mut mesh = Self::bare(moment);
        for (index, figure) in moment.people.iter().enumerate() {
            mesh.dress(index, figure);
        }
        mesh
    }

    /// Everything from here to the next call belongs to this.
    pub(crate) fn part(&mut self, owner: Owner, skin: Skin) {
        self.parts.push(Part { owner, skin, away: false, tint: None });
    }

    fn face(&mut self, corners: [usize; 3]) {
        self.faces.push(Face { corners, part: self.parts.len() - 1 });
    }

    fn body(&mut self, index: usize, person: &Figure) {
        for bone in &person.bones {
            let skin = match bone.part {
                Limb::Trunk | Limb::Shoulder | Limb::UpperArm | Limb::Forearm => Skin::Top,
                Limb::Neck | Limb::Head | Limb::Nose | Limb::Hand => Skin::Bare,
                Limb::Thigh | Limb::Shin => Skin::Legs,
                Limb::Foot => Skin::Shoes,
            };
            self.part(Owner::Person(index), skin);
            self.limb(bone.from, bone.to, bone.from_radius, bone.to_radius);
        }
    }

    /// Bodies without clothes. Whoever is near enough gets eyes and a mouth.
    pub(crate) fn clay(moment: &Moment, near: impl Fn(&Figure) -> bool) -> Self {
        let mut mesh = Self::bare(moment);
        for (index, figure) in moment.people.iter().enumerate().filter(|(_, figure)| near(figure)) {
            mesh.eyes(index, figure);
        }
        mesh
    }

    pub(crate) fn limb(&mut self, from: Vec3, to: Vec3, from_radius: f32, to_radius: f32) {
        let axis = (to - from).normalize_or(Vec3::Z);
        let (x, y) = axis.any_orthonormal_pair();
        let base = self.corners.len();
        let rings = 2 * END + 2;
        for ring in 0..rings {
            let (middle, radius, tilt) = if ring <= END {
                (from, from_radius, (real(ring) / real(END) - 1.0) * FRAC_PI_2)
            } else {
                (to, to_radius, real(ring - END - 1) / real(END) * FRAC_PI_2)
            };
            let (high, wide) = libm::sincosf(tilt);
            for step in 0..ROUND {
                let (sin, cos) = libm::sincosf(real(step) / real(ROUND) * TAU);
                let normal = (x * cos + y * sin) * wide + axis * high;
                self.corners.push(Corner { place: middle + normal * radius, normal });
            }
        }
        self.tube(base, rings);
    }

    /// Half a ball that is open at the bottom.
    pub(crate) fn dome(&mut self, middle: Vec3, axis: Vec3, radius: f32) {
        let axis = axis.normalize_or(Vec3::Z);
        let (x, y) = axis.any_orthonormal_pair();
        let base = self.corners.len();
        for ring in 0..=END {
            let (high, wide) = libm::sincosf(real(ring) / real(END) * (FRAC_PI_2 + 0.15) - 0.15);
            for step in 0..ROUND {
                let (sin, cos) = libm::sincosf(real(step) / real(ROUND) * TAU);
                let normal = (x * cos + y * sin) * wide + axis * high;
                self.corners.push(Corner { place: middle + normal * radius, normal });
            }
        }
        self.tube(base, END + 1);
    }

    /// Joins rings of corners that follow each other.
    pub(crate) fn tube(&mut self, base: usize, rings: usize) {
        for ring in 0..rings - 1 {
            for step in 0..ROUND {
                let next = (step + 1) % ROUND;
                let [a, b] = [step, next].map(|at| base + ring * ROUND + at);
                self.face([a, b, a + ROUND]);
                self.face([b, b + ROUND, a + ROUND]);
            }
        }
    }

    fn solid(&mut self, prop: &Solid) {
        match prop.shape {
            Shape::Block => self.block(prop),
            // Rings from the bottom to the top: height and radius from 0 to 1, and how far the normal points up.
            Shape::Cylinder => {
                self.turned(prop, &[(0.0, 0.0, -1.0), (0.0, 1.0, -1.0)]);
                self.turned(prop, &[(0.0, 1.0, 0.0), (1.0, 1.0, 0.0)]);
                self.turned(prop, &[(1.0, 1.0, 1.0), (1.0, 0.0, 1.0)]);
            }
            Shape::Cone => {
                let slope = prop.size.x / 2.0 / prop.size.z.max(1e-3);
                let up = slope / slope.hypot(1.0);
                self.turned(prop, &[(0.0, 1.0, up), (1.0, 0.0, up)]);
                self.turned(prop, &[(0.0, 0.0, -1.0), (0.0, 1.0, -1.0)]);
            }
            Shape::Ball => {
                let rings: Vec<(f32, f32, f32)> = (0..=12_u8)
                    .map(|ring| {
                        let (up, wide) = libm::sincosf((f32::from(ring) / 12.0 - 0.5) * PI);
                        (up.mul_add(0.5, 0.5), wide, up)
                    })
                    .collect();
                self.turned(prop, &rings);
            }
            Shape::Ring => self.ring(prop),
            Shape::Roof => self.roof(prop),
        }
    }

    /// A tube that goes round in a circle and lies flat.
    fn ring(&mut self, prop: &Solid) {
        const STEPS: usize = 48;
        let [right, ahead, above] = prop.axes;
        let thick = prop.size.z / 2.0;
        let half = (prop.size / 2.0 - Vec3::splat(thick)).max(Vec3::ZERO);
        let base = self.corners.len();
        for along in 0..=STEPS {
            let (sin, cos) = libm::sincosf(real(along) / real(STEPS) * TAU);
            let out = right * cos + ahead * sin;
            let middle = prop.centre + right * (cos * half.x) + ahead * (sin * half.y);
            for step in 0..ROUND {
                let (up, wide) = libm::sincosf(real(step) / real(ROUND) * TAU);
                let normal = out * wide + above * up;
                self.corners.push(Corner { place: middle + normal * thick, normal });
            }
        }
        self.tube(base, STEPS + 1);
    }

    /// A form with a round cross-section.
    fn turned(&mut self, prop: &Solid, rings: &[(f32, f32, f32)]) {
        let [right, ahead, above] = prop.axes;
        let half = prop.size / 2.0;
        let base = self.corners.len();
        for (height, radius, up) in rings {
            let flat = (1.0 - up * up).max(0.0).sqrt();
            for step in 0..ROUND {
                let (sin, cos) = libm::sincosf(real(step) / real(ROUND) * TAU);
                let place = right * (cos * half.x * radius)
                    + ahead * (sin * half.y * radius)
                    + above * ((height - 0.5) * prop.size.z);
                let normal = (right * cos + ahead * sin) * flat + above * *up;
                self.corners.push(Corner { place: prop.centre + place, normal });
            }
        }
        self.tube(base, rings.len());
    }

    fn roof(&mut self, prop: &Solid) {
        let [right, ahead, above] = prop.axes;
        let half = prop.size / 2.0;
        let at = |x: f32, y: f32, z: f32| prop.centre + right * (x * half.x) + ahead * (y * half.y) + above * z;
        let ridge = [at(-1.0, 0.0, half.z), at(1.0, 0.0, half.z)];
        for sign in [-1.0, 1.0] {
            let slope = (ahead * (sign * prop.size.z) + above * half.y).normalize_or(Vec3::Z);
            self.sheet(&[at(-1.0, sign, -half.z), at(1.0, sign, -half.z), ridge[1], ridge[0]], slope);
            let end = [at(sign, -1.0, -half.z), at(sign, 1.0, -half.z), at(sign, 0.0, half.z)];
            self.sheet(&end, right * sign);
        }
    }

    fn block(&mut self, prop: &Solid) {
        let axes = prop.axes;
        for axis in 0..3 {
            for sign in [-1.0_f32, 1.0] {
                let normal = axes[axis] * sign;
                let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                let corners = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(a, b)| {
                    prop.centre
                        + normal * (prop.size[axis] / 2.0)
                        + axes[u] * (a * prop.size[u])
                        + axes[v] * (b * prop.size[v])
                });
                self.sheet(&corners, normal);
            }
        }
    }

    /// One flat face with three corners or more.
    fn sheet(&mut self, places: &[Vec3], normal: Vec3) {
        let base = self.corners.len();
        self.corners.extend(places.iter().map(|place| Corner { place: *place, normal }));
        for last in 2..places.len() {
            self.face([base, base + last - 1, base + last]);
        }
    }
}
