//! Triangles for the stand-ins and the props.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::Vec3;
use underpaint_motion::{Bone, Moment, Solid, forward, right_of};

use crate::num::real;

/// Corners round a limb, and rings on each of its round ends.
const ROUND: usize = 24;
const END: usize = 7;

/// How light each person is, so that two of them can be told apart. The first is the lightest.
const PEOPLE: [f32; 5] = [0.86, 0.62, 0.74, 0.52, 0.8];
const PROP: f32 = 0.6;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Corner {
    pub place: Vec3,
    pub normal: Vec3,
    /// How light the surface is, from 0 to 1.
    pub tone: f32,
}

#[derive(Debug, Default)]
pub(crate) struct Mesh {
    pub corners: Vec<Corner>,
    pub faces: Vec<[usize; 3]>,
    /// For each person, the number of faces up to and including theirs.
    pub people: Vec<usize>,
}

impl Mesh {
    pub(crate) fn of(moment: &Moment) -> Self {
        let mut mesh = Self::default();
        for (index, person) in moment.people.iter().enumerate() {
            for bone in &person.bones {
                mesh.limb(bone, PEOPLE[index % PEOPLE.len()]);
            }
            mesh.people.push(mesh.faces.len());
        }
        for prop in &moment.props {
            mesh.block(prop);
        }
        mesh
    }

    fn limb(&mut self, bone: &Bone, tone: f32) {
        let axis = (bone.to - bone.from).normalize_or(Vec3::Z);
        let (x, y) = axis.any_orthonormal_pair();
        let base = self.corners.len();
        let rings = 2 * END + 2;
        for ring in 0..rings {
            let (middle, radius, tilt) = if ring <= END {
                (bone.from, bone.from_radius, (real(ring) / real(END) - 1.0) * FRAC_PI_2)
            } else {
                (bone.to, bone.to_radius, real(ring - END - 1) / real(END) * FRAC_PI_2)
            };
            let (high, wide) = libm::sincosf(tilt);
            for step in 0..ROUND {
                let (sin, cos) = libm::sincosf(real(step) / real(ROUND) * TAU);
                let normal = (x * cos + y * sin) * wide + axis * high;
                self.corners.push(Corner { place: middle + normal * radius, normal, tone });
            }
        }
        for ring in 0..rings - 1 {
            for step in 0..ROUND {
                let next = (step + 1) % ROUND;
                let [a, b] = [step, next].map(|at| base + ring * ROUND + at);
                self.faces.push([a, b, a + ROUND]);
                self.faces.push([b, b + ROUND, a + ROUND]);
            }
        }
    }

    fn block(&mut self, prop: &Solid) {
        let axes = [right_of(prop.facing), forward(prop.facing), Vec3::Z];
        for axis in 0..3 {
            for sign in [-1.0_f32, 1.0] {
                let normal = axes[axis] * sign;
                let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                let base = self.corners.len();
                for (a, b) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
                    let place = prop.centre
                        + normal * (prop.size[axis] / 2.0)
                        + axes[u] * (a * prop.size[u])
                        + axes[v] * (b * prop.size[v]);
                    self.corners.push(Corner { place, normal, tone: PROP });
                }
                self.faces.push([base, base + 1, base + 2]);
                self.faces.push([base, base + 2, base + 3]);
            }
        }
    }
}
