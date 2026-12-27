//! Eyes, hair and clothes: what a person wears over a bare body.

use std::f32::consts::TAU;

use block_in_motion::{Figure, Part as Limb, forward, right_of};
use block_in_schema::{Cut, Head, Wears};
use glam::Vec3;

use crate::mesh::{Corner, Mesh, Owner, ROUND, Skin};
use crate::num::real;

/// A round piece that a person wears, or a part of the face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub skin: Skin,
    /// Half a ball that is open at the bottom, in place of a limb. It points from `from` to `to`.
    pub dome: bool,
    pub from: Vec3,
    pub to: Vec3,
    pub from_radius: f32,
    pub to_radius: f32,
}

/// One ring of a skirt: its middle, and half its width across and along.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hoop {
    pub middle: Vec3,
    pub wide: f32,
    pub deep: f32,
}

const fn limb(skin: Skin, from: Vec3, to: Vec3, from_radius: f32, to_radius: f32) -> Piece {
    Piece { skin, dome: false, from, to, from_radius, to_radius }
}

fn dome(middle: Vec3, axis: Vec3, radius: f32) -> Piece {
    let to = middle + axis.normalize_or(Vec3::Z) * radius;
    Piece { skin: Skin::Hair, dome: true, from: middle, to, from_radius: radius, to_radius: radius }
}

impl Mesh {
    pub(crate) fn eyes(&mut self, index: usize, figure: &Figure) {
        self.pieces(index, &eyes(figure));
    }

    pub(crate) fn dress(&mut self, index: usize, figure: &Figure) {
        self.pieces(index, &worn(figure, figure.wears));
        self.skirt(index, figure, &skirt(figure, figure.wears.cut));
    }

    fn pieces(&mut self, index: usize, pieces: &[Piece]) {
        for piece in pieces {
            self.part(Owner::Person(index), piece.skin);
            if piece.dome {
                self.dome(piece.from, piece.to - piece.from, piece.from_radius);
            } else {
                self.limb(piece.from, piece.to, piece.from_radius, piece.to_radius);
            }
        }
    }

    fn skirt(&mut self, index: usize, figure: &Figure, hoops: &[Hoop]) {
        if hoops.is_empty() {
            return;
        }
        let (right, ahead) = (right_of(figure.facing), forward(figure.facing));
        self.part(Owner::Person(index), Skin::Top);
        let base = self.corners.len();
        for Hoop { middle, wide, deep } in hoops {
            for step in 0..ROUND {
                let (sin, cos) = libm::sincosf(real(step) / real(ROUND) * TAU);
                let normal = (right * (cos / wide) + ahead * (sin / deep)).normalize_or(Vec3::X);
                self.corners.push(Corner { place: middle + right * (cos * wide) + ahead * (sin * deep), normal });
            }
        }
        self.tube(base, hoops.len());
    }
}

/// Left eye, right eye and mouth as the jointed guide draws them in close-up.
/// Each centre lies midway between the two ends of the piece.
pub fn eyes(figure: &Figure) -> [Piece; 3] {
    let tall = figure.skull;
    let (side, at) = on_face(figure);
    let eye = |sign: f32| {
        let eye = at(0.0012, sign * 0.0185, 0.0);
        let half = side * (0.0025 * tall);
        limb(Skin::Eyes, eye - half, eye + half, 0.0058 * tall, 0.0058 * tall)
    };
    let lip = 0.0026 + 0.0065 * figure.jaw;
    let down = -0.043 - 0.003 * figure.jaw;
    let mouth = limb(Skin::Eyes, at(0.0022, -0.011, down), at(0.0022, 0.011, down), lip * tall, lip * tall);
    [eye(-1.0), eye(1.0), mouth]
}

/// Everything over the bare body but the skirt. The same person always wears the same number of pieces.
pub fn worn(figure: &Figure, wears: Wears) -> Vec<Piece> {
    let mut pieces = face(figure, wears.head);
    let marks = &figure.marks;
    let tall = figure.trunk;
    let broad = tall * figure.wide;
    // Trousers go up to the belt. A coat covers them, also when its wearer bends.
    let (skin, low, high) = match wears.cut {
        Cut::Plain => (Skin::Legs, 0.0805, 0.0785),
        Cut::Coat | Cut::Robe => (Skin::Top, 0.101, 0.08),
    };
    if let Some(trunk) = figure.bones.first() {
        let up = (trunk.to - trunk.from).normalize_or(Vec3::Z) * tall;
        pieces.push(limb(skin, trunk.from, trunk.from + up * 0.022, low * broad, high * broad));
    }
    // A collar, so that no neck shows between the shoulders from behind.
    let nape = marks.shoulders - figure.chest * (0.012 * tall);
    let throat = marks.chest - figure.chest * (0.012 * tall);
    pieces.push(limb(Skin::Top, nape, throat, 0.036 * broad, 0.07 * broad));
    pieces
}

/// Eyes, mouth, ears, brows, and what is on the head.
fn face(figure: &Figure, wears: Head) -> Vec<Piece> {
    let Some(head) = figure.bones.iter().find(|bone| bone.part == Limb::Head) else { return Vec::new() };
    let tall = figure.skull;
    let marks = &figure.marks;
    let tilt = (marks.crown - marks.chin).normalize_or(Vec3::Z);
    let face = tilt.cross(right_of(figure.gaze));
    let (_, at) = on_face(figure);
    let mut pieces = eyes(figure).to_vec();
    for sign in [-1.0, 1.0] {
        let (low, high) = (at(-0.044, sign * 0.048, -0.014), at(-0.047, sign * 0.051, 0.004));
        pieces.push(limb(Skin::Bare, low, high, 0.0075 * tall, 0.009 * tall));
    }
    let hair = |from: Vec3, to: Vec3, low: f32, high: f32| limb(Skin::Hair, from, to, low, high);
    for sign in [-1.0, 1.0] {
        let (inner, outer) = (at(0.0015, sign * 0.01, 0.0165), at(-0.0045, sign * 0.026, 0.017));
        pieces.push(hair(inner, outer, 0.0034 * tall, 0.0026 * tall));
    }
    let big = head.to_radius;
    let top = |back: f32, up: f32| head.to + (tilt * up - face * back) * tall;
    let nape = marks.shoulders - face * (0.03 * figure.trunk);
    match wears {
        Head::Bald => {}
        Head::Short => pieces.push(dome(top(0.0, -0.002), tilt * 0.8 - face * 0.6, big * 1.09)),
        Head::Long => pieces.extend([
            dome(top(0.0, -0.002), tilt * 0.8 - face * 0.6, big * 1.11),
            hair(top(0.018, -0.02), nape - Vec3::Z * (0.07 * tall), big * 0.92, big * 0.55),
        ]),
        Head::Hood => pieces.extend([
            dome(top(-0.004, -0.004), tilt * 0.5 - face * 0.87, big * 1.26),
            hair(top(0.03, -0.02), nape, big * 1.02, big * 1.0),
        ]),
        Head::Helmet => pieces.extend([
            dome(top(0.0, 0.004), tilt * 0.96 - face * 0.28, big * 1.17),
            hair(top(0.006, 0.0) + tilt * big, top(0.006, 0.012) + tilt * big, 0.01 * tall, 0.004 * tall),
        ]),
    }
    pieces
}

/// The part of a coat or a robe below the belt, from the top down. It gives way to the legs inside it.
pub fn skirt(figure: &Figure, cut: Cut) -> Vec<Hoop> {
    let ends = |part: Limb| -> Vec<Vec3> {
        figure.bones.iter().filter(|bone| bone.part == part).map(|bone| bone.to).collect()
    };
    let (knees, ankles) = (ends(Limb::Thigh), ends(Limb::Shin));
    let ([a, b], [c, d]) = (knees.as_slice(), ankles.as_slice()) else { return Vec::new() };
    let tall = figure.trunk;
    let broad = tall * figure.wide;
    let ahead = forward(figure.facing);
    let round = |one: Vec3, two: Vec3, down: f32, room: f32| {
        let apart = (one - two).dot(ahead).abs() / 2.0;
        let middle = one.midpoint(two);
        let middle = middle.with_z(middle.z - down * tall);
        Hoop { middle, wide: room * broad, deep: (0.8 * room).mul_add(broad, apart) }
    };
    let waist = figure.marks.waist;
    let hips = figure.bones.first().map_or(waist, |bone| bone.from);
    let hoop = |middle: Vec3, wide: f32, deep: f32| Hoop { middle, wide: wide * broad, deep: deep * broad };
    // The thighs are widest just above the hip joints.
    let mut hoops = vec![hoop(waist, 0.074, 0.07), hoop(hips.lerp(waist, 0.75), 0.112, 0.094), hoop(hips, 0.119, 0.1)];
    match cut {
        Cut::Plain => return Vec::new(),
        Cut::Coat => hoops.push(round(*a, *b, 0.03, 0.118)),
        Cut::Robe => hoops.extend([round(*a, *b, 0.0, 0.112), round(*c, *d, -0.02, 0.135)]),
    }
    hoops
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
