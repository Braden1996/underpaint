//! Triangles for people and props.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::Vec3;
use underpaint_motion::{Figure, Moment, Part as Limb, Solid, forward, right_of};
use underpaint_schema::{Cut, Head, Performer, Scene, Shape};

use crate::num::real;

/// Corners round a limb, and rings on each of its round ends.
const ROUND: usize = 24;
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
pub(crate) enum Skin {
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
}

#[derive(Debug, Default)]
pub(crate) struct Mesh {
    pub corners: Vec<Corner>,
    pub faces: Vec<Face>,
    pub parts: Vec<Part>,
}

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
    pub(crate) fn shapes(moment: &Moment) -> Self {
        let mut mesh = Self::default();
        for (index, person) in moment.people.iter().enumerate() {
            mesh.shape(index, person);
        }
        mesh.unheld(moment);
        mesh
    }

    fn shape(&mut self, index: usize, person: &Figure) {
        let tall = person.height;
        let feet: Vec<Vec3> =
            person.bones.iter().filter(|bone| bone.part == Limb::Foot).map(|bone| bone.from).collect();
        let hips = person.bones.first().map_or(person.marks.waist, |bone| bone.from);
        let ground = feet.iter().sum::<Vec3>() / real(feet.len().max(1));
        let ground = ground + (hips - ground).normalize_or(Vec3::Z) * (0.07 * tall);
        let neck = person.marks.chest.lerp(person.marks.shoulders, 0.4);
        self.part(Owner::Person(index), Skin::Top);
        self.limb(ground, hips, 0.085 * tall, 0.095 * tall);
        self.limb(hips, neck, 0.095 * tall, 0.105 * tall);
        // The head shows which way they look.
        for bone in person.bones.iter().filter(|bone| matches!(bone.part, Limb::Head | Limb::Nose | Limb::Neck)) {
            self.limb(bone.from, bone.to, bone.from_radius, bone.to_radius);
        }
    }

    /// The place, without people or what is in their hands.
    pub(crate) fn empty(moment: &Moment) -> Self {
        let mut mesh = Self::default();
        mesh.unheld(moment);
        mesh
    }

    /// Everything but the small things in a hand. Without the hand they would float, and a model films them so.
    fn unheld(&mut self, moment: &Moment) {
        let hands = moment.people.iter().flat_map(|person| &person.bones).filter(|bone| bone.part == Limb::Hand);
        let hands: Vec<Vec3> = hands.map(|bone| bone.to).collect();
        self.these(moment, |prop| {
            prop.size.max_element() > 0.6 || hands.iter().all(|hand| hand.distance(prop.centre) > 0.3)
        });
    }

    fn things(&mut self, moment: &Moment) {
        self.these(moment, |_| true);
    }

    fn these(&mut self, moment: &Moment, keep: impl Fn(&Solid) -> bool) {
        for (index, prop) in moment.props.iter().enumerate().filter(|(_, prop)| keep(prop)) {
            self.part(Owner::Prop(index), Skin::Thing);
            self.solid(prop);
            if let Some(part) = self.parts.last_mut() {
                part.away = prop.away;
            }
        }
    }

    /// Everybody in their clothes.
    pub(crate) fn dressed(moment: &Moment, scene: &Scene) -> Self {
        let mut mesh = Self::bare(moment);
        for (index, (figure, person)) in moment.people.iter().zip(&scene.cast).enumerate() {
            mesh.dress(index, figure, person);
        }
        mesh
    }

    /// Everything from here to the next call belongs to this.
    fn part(&mut self, owner: Owner, skin: Skin) {
        self.parts.push(Part { owner, skin, away: false });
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

    fn eyes(&mut self, index: usize, figure: &Figure) {
        let tall = figure.height;
        let (side, at) = on_face(figure);
        self.part(Owner::Person(index), Skin::Eyes);
        for sign in [-1.0, 1.0] {
            let eye = at(0.0012, sign * 0.0185, 0.0);
            self.limb(eye - side * (0.0025 * tall), eye + side * (0.0025 * tall), 0.0058 * tall, 0.0058 * tall);
        }
        let lip = 0.0026 + 0.0065 * figure.jaw;
        let down = -0.043 - 0.003 * figure.jaw;
        self.limb(at(0.0022, -0.011, down), at(0.0022, 0.011, down), lip * tall, lip * tall);
    }

    fn dress(&mut self, index: usize, figure: &Figure, person: &Performer) {
        let tall = figure.height;
        let marks = &figure.marks;
        if let Some(head) = figure.bones.iter().find(|bone| bone.part == Limb::Head) {
            let tilt = (marks.crown - marks.chin).normalize_or(Vec3::Z);
            let face = tilt.cross(right_of(figure.gaze));
            let (_, at) = on_face(figure);
            self.eyes(index, figure);
            self.part(Owner::Person(index), Skin::Bare);
            for sign in [-1.0, 1.0] {
                self.limb(
                    at(-0.044, sign * 0.048, -0.014),
                    at(-0.047, sign * 0.051, 0.004),
                    0.0075 * tall,
                    0.009 * tall,
                );
            }
            self.part(Owner::Person(index), Skin::Hair);
            for sign in [-1.0, 1.0] {
                let (inner, outer) = (at(0.0015, sign * 0.01, 0.0165), at(-0.0045, sign * 0.026, 0.017));
                self.limb(inner, outer, 0.0034 * tall, 0.0026 * tall);
            }
            let big = head.to_radius;
            let top = |back: f32, up: f32| head.to + (tilt * up - face * back) * tall;
            let nape = marks.shoulders - face * (0.03 * tall);
            match person.wears.head {
                Head::Bald => {}
                Head::Short => self.dome(top(0.0, -0.002), tilt * 0.8 - face * 0.6, big * 1.09),
                Head::Long => {
                    self.dome(top(0.0, -0.002), tilt * 0.8 - face * 0.6, big * 1.11);
                    self.limb(top(0.018, -0.02), nape - Vec3::Z * (0.07 * tall), big * 0.92, big * 0.55);
                }
                Head::Hood => {
                    self.dome(top(-0.004, -0.004), tilt * 0.5 - face * 0.87, big * 1.26);
                    self.limb(top(0.03, -0.02), nape, big * 1.02, big * 1.0);
                }
                Head::Helmet => {
                    self.dome(top(0.0, 0.004), tilt * 0.96 - face * 0.28, big * 1.17);
                    self.limb(top(0.006, 0.0) + tilt * big, top(0.006, 0.012) + tilt * big, 0.01 * tall, 0.004 * tall);
                }
            }
        }
        // Trousers go up to the belt. A coat covers them, also when its wearer bends.
        let (skin, low, high) = match person.wears.cut {
            Cut::Plain => (Skin::Legs, 0.0805, 0.0785),
            Cut::Coat | Cut::Robe => (Skin::Top, 0.101, 0.08),
        };
        self.part(Owner::Person(index), skin);
        if let Some(trunk) = figure.bones.first() {
            let up = (trunk.to - trunk.from).normalize_or(Vec3::Z) * tall;
            self.limb(trunk.from, trunk.from + up * 0.022, low * tall, high * tall);
        }
        // A collar, so that no neck shows between the shoulders from behind.
        self.part(Owner::Person(index), Skin::Top);
        let nape = marks.shoulders - figure.chest * (0.012 * tall);
        self.limb(nape, marks.chest - figure.chest * (0.012 * tall), 0.036 * tall, 0.07 * tall);
        self.skirt(index, figure, person.wears.cut);
    }

    /// The part of a coat or a robe below the belt. It gives way to the legs inside it.
    fn skirt(&mut self, index: usize, figure: &Figure, cut: Cut) {
        let ends = |part: Limb| -> Vec<Vec3> {
            figure.bones.iter().filter(|bone| bone.part == part).map(|bone| bone.to).collect()
        };
        let (knees, ankles) = (ends(Limb::Thigh), ends(Limb::Shin));
        let ([a, b], [c, d]) = (knees.as_slice(), ankles.as_slice()) else { return };
        let tall = figure.height;
        let (right, ahead) = (right_of(figure.facing), forward(figure.facing));
        // Each ring: its middle, and half its width across and along.
        let round = |one: Vec3, two: Vec3, down: f32, room: f32| {
            let apart = (one - two).dot(ahead).abs() / 2.0;
            let middle = one.midpoint(two);
            (middle.with_z(middle.z - down * tall), room * tall, (0.8 * room).mul_add(tall, apart))
        };
        let waist = figure.marks.waist;
        let hips = figure.bones.first().map_or(waist, |bone| bone.from);
        // The thighs are widest just above the hip joints.
        let belt = hips.lerp(waist, 0.75);
        let mut rings = vec![
            (waist, 0.074 * tall, 0.07 * tall),
            (belt, 0.112 * tall, 0.094 * tall),
            (hips, 0.119 * tall, 0.1 * tall),
        ];
        match cut {
            Cut::Plain => return,
            Cut::Coat => rings.push(round(*a, *b, 0.03, 0.118)),
            Cut::Robe => rings.extend([round(*a, *b, 0.0, 0.112), round(*c, *d, -0.02, 0.135)]),
        }
        self.part(Owner::Person(index), Skin::Top);
        let base = self.corners.len();
        for (middle, wide, deep) in &rings {
            for step in 0..ROUND {
                let (sin, cos) = libm::sincosf(real(step) / real(ROUND) * TAU);
                let normal = (right * (cos / wide) + ahead * (sin / deep)).normalize_or(Vec3::X);
                self.corners.push(Corner { place: middle + right * (cos * wide) + ahead * (sin * deep), normal });
            }
        }
        self.tube(base, rings.len());
    }

    fn limb(&mut self, from: Vec3, to: Vec3, from_radius: f32, to_radius: f32) {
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
    fn dome(&mut self, middle: Vec3, axis: Vec3, radius: f32) {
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
    fn tube(&mut self, base: usize, rings: usize) {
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
            Shape::Roof => self.roof(prop),
        }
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

/// The way to the right of a face, and the places on it: ahead, aside and up from between the eyes.
fn on_face(figure: &Figure) -> (Vec3, impl Fn(f32, f32, f32) -> Vec3 + use<>) {
    let marks = figure.marks;
    let tall = figure.height;
    let side = right_of(figure.gaze);
    let tilt = (marks.crown - marks.chin).normalize_or(Vec3::Z);
    let face = tilt.cross(side);
    (side, move |ahead: f32, aside: f32, up: f32| marks.eyes + (face * ahead + side * aside + tilt * up) * tall)
}
