//! Lights that stand on the stage or go with a hand. Each one casts shadows.

use std::sync::OnceLock;

use glam::{Vec2, Vec3};

use crate::mesh::{Mesh, Owner};
use crate::num::{real, short, whole};
use crate::raster::fill;

/// Pixels along the side of each of the six pictures round a lamp, and round one that lights only what is near.
const SIDE: usize = 512;
const SMALL: usize = 128;
/// Light that would not be seen is not worked out.
const UNSEEN: f32 = 0.002;
const NEAR: f32 = 0.02;

pub(crate) struct Lamp {
    pub place: Vec3,
    /// Its light one metre away.
    pub light: Vec3,
    /// The number of the prop that shines. It does not stand in its own light.
    prop: usize,
    side: usize,
    /// How near the first surface is in each direction, as one over the distance. A picture is drawn when somebody first asks for
    /// it: most lamps of a long corridor light nothing that the camera sees.
    near: [OnceLock<Vec<f32>>; 6],
    /// The faces that the light reaches.
    faces: OnceLock<Vec<[usize; 3]>>,
}

/// The direction of each picture, its right and its up.
const SIDES: [[Vec3; 3]; 6] = [
    [Vec3::X, Vec3::Y, Vec3::Z],
    [Vec3::NEG_X, Vec3::NEG_Y, Vec3::Z],
    [Vec3::Y, Vec3::NEG_X, Vec3::Z],
    [Vec3::NEG_Y, Vec3::X, Vec3::Z],
    [Vec3::Z, Vec3::X, Vec3::Y],
    [Vec3::NEG_Z, Vec3::X, Vec3::NEG_Y],
];

impl Lamp {
    /// The lamp that prop number `prop` is.
    pub(crate) fn new(prop: usize, place: Vec3, light: Vec3) -> Self {
        let side = if light.max_element() < 0.03 { SMALL } else { SIDE };
        Self { place, light, prop, side, near: [const { OnceLock::new() }; 6], faces: OnceLock::new() }
    }

    fn faces(&self, mesh: &Mesh) -> &[[usize; 3]] {
        self.faces.get_or_init(|| {
            // What stands where the light has faded casts no shadow that is seen.
            let reach = (self.light.max_element() / UNSEEN).sqrt();
            let touched = |corners: [usize; 3]| {
                let places = corners.map(|corner| mesh.corners[corner].place - self.place);
                let low = places[0].min(places[1]).min(places[2]);
                let high = places[0].max(places[1]).max(places[2]);
                low.max(-high).max(Vec3::ZERO).length_squared() < reach * reach
            };
            let faces = mesh.faces.iter().filter(|face| mesh.parts[face.part].owner != Owner::Prop(self.prop));
            faces.map(|face| face.corners).filter(|corners| touched(*corners)).collect()
        })
    }

    fn near(&self, mesh: &Mesh, index: usize) -> &[f32] {
        self.near[index].get_or_init(|| {
            let [ahead, right, up] = SIDES[index];
            let mut near = vec![0.0_f32; self.side * self.side];
            for corners in self.faces(mesh) {
                let seen = corners.map(|corner| {
                    let away = mesh.corners[corner].place - self.place;
                    Vec3::new(away.dot(right), away.dot(up), away.dot(ahead))
                });
                cast(&mut near, self.side, seen);
            }
            near
        })
    }

    /// The light that arrives at a surface.
    pub(crate) fn on(&self, mesh: &Mesh, place: Vec3, normal: Vec3) -> Vec3 {
        let away = place + normal * 0.02 - self.place;
        let far = away.length_squared();
        let strong = 1.0 / (far + 0.02);
        if self.light.max_element() * strong < UNSEEN {
            return Vec3::ZERO;
        }
        let facing = -normal.dot(away) / far.sqrt().max(1e-3);
        if facing <= 0.0 { Vec3::ZERO } else { self.light * (strong * facing * self.open(mesh, away)) }
    }

    /// The share of the lamp that is seen from there, from 0 to 1.
    fn open(&self, mesh: &Mesh, away: Vec3) -> f32 {
        let long = away.abs();
        let side = if long.x >= long.y && long.x >= long.z {
            usize::from(away.x < 0.0)
        } else if long.y >= long.z {
            2 + usize::from(away.y < 0.0)
        } else {
            4 + usize::from(away.z < 0.0)
        };
        let [ahead, right, up] = SIDES[side];
        let depth = away.dot(ahead).max(1e-4);
        let flat = Vec2::new(away.dot(right), away.dot(up)) / depth;
        let at = (flat * 0.5 + Vec2::splat(0.5)) * real(self.side) - Vec2::splat(0.5);
        let limit = 1.0 / (depth * 0.985 - 0.015).max(1e-4);
        let drawn = self.near(mesh, side);
        let near = |x: f32, y: f32| {
            let [x, y] = [x, y].map(|place| whole(place).min(self.side - 1));
            drawn[y * self.side + x] < limit
        };
        // Away from an edge the corners and the middle agree, and nothing has to be blended.
        let first = near(at.x, at.y);
        let corners = [(-1.5, -1.5), (2.5, -1.5), (-1.5, 2.5), (2.5, 2.5)];
        if corners.into_iter().all(|(x, y)| near(at.x + x, at.y + y) == first) {
            return if first { 1.0 } else { 0.0 };
        }
        let base = (at - Vec2::splat(1.5)).max(Vec2::ZERO);
        let part = base - base.floor();
        let mut open = 0.0;
        for (row, tall) in [1.0 - part.y, 1.0, 1.0, part.y].into_iter().enumerate() {
            for (column, wide) in [1.0 - part.x, 1.0, 1.0, part.x].into_iter().enumerate() {
                if near(base.x + real(column), base.y + real(row)) {
                    open += tall * wide / 9.0;
                }
            }
        }
        open
    }

    /// The light that the air between the eye and `far` metres scatters from this lamp. The length
    /// of `way` is one.
    pub(crate) fn glow(&self, eye: Vec3, way: Vec3, far: f32) -> Vec3 {
        let to = self.place - eye;
        let along = to.dot(way);
        let aside = (to.length_squared() - along * along).max(0.0004).sqrt();
        if self.light.max_element() / aside < UNSEEN {
            return Vec3::ZERO;
        }
        let angle = libm::atanf((far - along) / aside) + libm::atanf(along / aside);
        self.light * (angle / aside)
    }
}

/// Puts one triangle into one of the six pictures.
fn cast(near: &mut [f32], side: usize, seen: [Vec3; 3]) {
    // Most triangles are not in this picture at all.
    let outside = |past: fn(Vec3) -> bool| seen.iter().all(|at| past(*at));
    if outside(|at| at.z <= NEAR)
        || outside(|at| at.x > at.z)
        || outside(|at| -at.x > at.z)
        || outside(|at| at.y > at.z)
        || outside(|at| -at.y > at.z)
    {
        return;
    }
    if seen.iter().all(|at| at.z > NEAR) {
        put(near, side, seen);
        return;
    }
    let mut part = Vec::with_capacity(4);
    for index in 0..3 {
        let (here, there) = (seen[index], seen[(index + 1) % 3]);
        if here.z > NEAR {
            part.push(here);
        }
        if (here.z > NEAR) != (there.z > NEAR) {
            part.push(here.lerp(there, (NEAR - here.z) / (there.z - here.z)));
        }
    }
    for last in 2..part.len() {
        put(near, side, [part[0], part[last - 1], part[last]]);
    }
}

fn put(near: &mut [f32], side: usize, corners: [Vec3; 3]) {
    let flat = corners.map(|at| ((at.truncate() / at.z * 0.5 + Vec2::splat(0.5)) * real(side)).as_dvec2());
    let nears = Vec3::from(corners.map(|at| 1.0 / at.z)).as_dvec3();
    fill(side, side, flat, |pixel, share| near[pixel] = near[pixel].max(short(nears.dot(share))));
}
