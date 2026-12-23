//! Eyes, hair and clothes: what a person wears over a bare body.

use std::f32::consts::TAU;

use glam::Vec3;
use underpaint_motion::{Figure, Part as Limb, forward, right_of};
use underpaint_schema::{Cut, Head, Performer};

use crate::mesh::{Corner, Mesh, Owner, ROUND, Skin};
use crate::num::real;

impl Mesh {
    pub(crate) fn eyes(&mut self, index: usize, figure: &Figure) {
        let tall = figure.skull;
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

    pub(crate) fn dress(&mut self, index: usize, figure: &Figure, person: &Performer) {
        let tall = figure.skull;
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
            let nape = marks.shoulders - face * (0.03 * figure.trunk);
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
        let tall = figure.trunk;
        let broad = tall * figure.wide;
        // Trousers go up to the belt. A coat covers them, also when its wearer bends.
        let (skin, low, high) = match person.wears.cut {
            Cut::Plain => (Skin::Legs, 0.0805, 0.0785),
            Cut::Coat | Cut::Robe => (Skin::Top, 0.101, 0.08),
        };
        self.part(Owner::Person(index), skin);
        if let Some(trunk) = figure.bones.first() {
            let up = (trunk.to - trunk.from).normalize_or(Vec3::Z) * tall;
            self.limb(trunk.from, trunk.from + up * 0.022, low * broad, high * broad);
        }
        // A collar, so that no neck shows between the shoulders from behind.
        self.part(Owner::Person(index), Skin::Top);
        let nape = marks.shoulders - figure.chest * (0.012 * tall);
        self.limb(nape, marks.chest - figure.chest * (0.012 * tall), 0.036 * broad, 0.07 * broad);
        self.skirt(index, figure, person.wears.cut);
    }

    /// The part of a coat or a robe below the belt. It gives way to the legs inside it.
    fn skirt(&mut self, index: usize, figure: &Figure, cut: Cut) {
        let ends = |part: Limb| -> Vec<Vec3> {
            figure.bones.iter().filter(|bone| bone.part == part).map(|bone| bone.to).collect()
        };
        let (knees, ankles) = (ends(Limb::Thigh), ends(Limb::Shin));
        let ([a, b], [c, d]) = (knees.as_slice(), ankles.as_slice()) else { return };
        let tall = figure.trunk;
        let broad = tall * figure.wide;
        let (right, ahead) = (right_of(figure.facing), forward(figure.facing));
        // Each ring: its middle, and half its width across and along.
        let round = |one: Vec3, two: Vec3, down: f32, room: f32| {
            let apart = (one - two).dot(ahead).abs() / 2.0;
            let middle = one.midpoint(two);
            (middle.with_z(middle.z - down * tall), room * broad, (0.8 * room).mul_add(broad, apart))
        };
        let waist = figure.marks.waist;
        let hips = figure.bones.first().map_or(waist, |bone| bone.from);
        // The thighs are widest just above the hip joints.
        let belt = hips.lerp(waist, 0.75);
        let mut rings = vec![
            (waist, 0.074 * broad, 0.07 * broad),
            (belt, 0.112 * broad, 0.094 * broad),
            (hips, 0.119 * broad, 0.1 * broad),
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
}

/// The way to the right of a face, and the places on it: ahead, aside and up from between the eyes.
fn on_face(figure: &Figure) -> (Vec3, impl Fn(f32, f32, f32) -> Vec3 + use<>) {
    let marks = figure.marks;
    let tall = figure.skull;
    let side = right_of(figure.gaze);
    let tilt = (marks.crown - marks.chin).normalize_or(Vec3::Z);
    let face = tilt.cross(side);
    (side, move |ahead: f32, aside: f32, up: f32| marks.eyes + (face * ahead + side * aside + tilt * up) * tall)
}
