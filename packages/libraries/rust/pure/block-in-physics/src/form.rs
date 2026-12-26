//! What shape the solver takes for each plain form.

use std::f32::consts::PI;

use glam::{Quat, Vec3};
use rapier3d::prelude::ColliderBuilder;

use crate::convert::{into, turned};

/// The plain forms of a stage. All stand on their base, with their height along z.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Block,
    Cylinder,
    Ball,
    Cone,
    /// Two slopes that meet in a ridge along its width.
    Roof,
    /// A body: round, with round ends.
    Capsule,
}

/// Corners of a circle. A drum with this many rolls well enough.
const CORNERS: u8 = 20;
/// The solver keeps this much air between two shapes, so a flat thing needs at least this.
const THIN: f32 = 0.004;

/// The solver's own shape, with its middle in the middle of the form.
pub(crate) fn shape(form: Form, size: Vec3) -> ColliderBuilder {
    let half = (size / 2.0).max(Vec3::splat(THIN / 2.0));
    let even = (half.x - half.y).abs() < 0.02 * half.x;
    // The solver's own cylinder stands along y.
    let upright = turned(Quat::from_xyzw(libm::sinf(PI / 4.0), 0.0, 0.0, libm::cosf(PI / 4.0)));
    match form {
        Form::Block => ColliderBuilder::cuboid(half.x, half.y, half.z),
        Form::Cylinder if even => ColliderBuilder::cylinder(half.z, half.x).rotation(upright.to_scaled_axis()),
        Form::Ball if even && (half.x - half.z).abs() < 0.02 * half.x => ColliderBuilder::ball(half.x),
        Form::Capsule => {
            let round = half.x.min(half.z - 0.01).max(0.01);
            ColliderBuilder::capsule_z((half.z - round).max(0.005), round)
        }
        Form::Cylinder => hull(half, &[(-1.0, 1.0), (1.0, 1.0)]),
        Form::Cone => hull(half, &[(-1.0, 1.0), (1.0, 0.0)]),
        Form::Ball => {
            let rings: Vec<(f32, f32)> = (0..=8_u8)
                .map(|ring| {
                    let (up, wide) = libm::sincosf((f32::from(ring) / 8.0 - 0.5) * PI);
                    (up, wide)
                })
                .collect();
            hull(half, &rings)
        }
        Form::Roof => {
            let corners = [-1.0, 1.0].into_iter().flat_map(|x| [(x, -1.0, -1.0), (x, 1.0, -1.0), (x, 0.0, 1.0)]);
            around(half, corners.map(Vec3::from).collect())
        }
    }
}

/// Rings of corners, each at a height and with a width, as shares of the half size.
fn hull(half: Vec3, rings: &[(f32, f32)]) -> ColliderBuilder {
    let ring = |&(up, wide): &(f32, f32)| {
        (0..CORNERS).map(move |corner| {
            let (sin, cos) = libm::sincosf(f32::from(corner) / f32::from(CORNERS) * 2.0 * PI);
            Vec3::new(cos * wide, sin * wide, up)
        })
    };
    around(half, rings.iter().flat_map(ring).collect())
}

fn around(half: Vec3, corners: Vec<Vec3>) -> ColliderBuilder {
    let corners: Vec<_> = corners.into_iter().map(|corner| into(corner * half)).collect();
    ColliderBuilder::convex_hull(&corners).unwrap_or_else(|| ColliderBuilder::cuboid(half.x, half.y, half.z))
}
