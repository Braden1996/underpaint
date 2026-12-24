//! What the sun sees, and so what it lights.

use glam::{Vec2, Vec3};
use underpaint_camera::View;

use crate::mesh::Mesh;
use crate::num::{real, short, whole};
use crate::raster::fill;

const SHADOW: usize = 1536;
/// Half the width of the ground that has sharp shadows, in metres.
const REACH: f32 = 11.0;

/// Shadows are sharpest where the camera looks, not where it stands.
pub(crate) fn focus(view: &View) -> Vec2 {
    let flat = view.ahead.truncate().normalize_or(Vec2::Y);
    let far = if view.ahead.z < -0.05 { (view.eye.z / -view.ahead.z).min(9.0) } else { 9.0 };
    view.eye.truncate() + flat * far
}

/// The sun's own picture of the stage: how near to it each place is.
pub(crate) struct Shadow {
    sun: Vec3,
    right: Vec3,
    up: Vec3,
    middle: Vec3,
    near: Vec<f32>,
}

impl Shadow {
    pub(crate) fn new(mesh: &Mesh, focus: Vec2, sun: Vec3) -> Self {
        let (right, up) = sun.any_orthonormal_pair();
        let mut shadow = Self { sun, right, up, middle: focus.extend(0.5), near: vec![f32::MIN; SHADOW * SHADOW] };
        let seen: Vec<Vec3> = mesh.corners.iter().map(|corner| shadow.sees(corner.place)).collect();
        for face in &mesh.faces {
            let [a, b, c] = face.corners.map(|index| seen[index]);
            let depths = Vec3::new(a.z, b.z, c.z).as_dvec3();
            fill(SHADOW, SHADOW, [a, b, c].map(|at| at.truncate().as_dvec2()), |pixel, share| {
                let depth = short(depths.dot(share));
                shadow.near[pixel] = shadow.near[pixel].max(depth);
            });
        }
        shadow
    }

    fn sees(&self, place: Vec3) -> Vec3 {
        let away = place - self.middle;
        let across = |axis: Vec3| (away.dot(axis) / REACH * 0.5 + 0.5) * real(SHADOW);
        Vec3::new(across(self.right), across(self.up), away.dot(self.sun))
    }

    /// The share of the sun that reaches a place, from 0 to 1.
    pub(crate) fn lit(&self, place: Vec3, normal: Vec3) -> f32 {
        let at = self.sees(place + normal * 0.03);
        let edge = real(SHADOW) - 3.0;
        if at.x < 2.0 || at.y < 2.0 || at.x > edge || at.y > edge {
            return 1.0;
        }
        // Away from an edge the corners and the middle agree, and nothing has to be blended.
        let near = |column: usize, row: usize| self.near[row * SHADOW + column] < at.z + 0.02;
        let (low, high) = ((whole(at.x - 1.5), whole(at.y - 1.5)), (whole(at.x + 1.5), whole(at.y + 1.5)));
        let first = near(low.0, low.1);
        let same = [(high.0, low.1), (low.0, high.1), high, (whole(at.x), whole(at.y))];
        if same.into_iter().all(|(column, row)| near(column, row) == first) {
            return if first { 1.0 } else { 0.0 };
        }
        // Each of nine soft samples is itself a blend of four, so that a slanted edge has no teeth.
        let (x, y) = (at.x - 1.5, at.y - 1.5);
        let (left, top) = (whole(x), whole(y));
        let (across, down) = (x - real(left), y - real(top));
        let mut open = 0.0;
        for (row, tall) in [1.0 - down, 1.0, 1.0, down].into_iter().enumerate() {
            for (column, wide) in [1.0 - across, 1.0, 1.0, across].into_iter().enumerate() {
                if near(left + column, top + row) {
                    open += tall * wide / 9.0;
                }
            }
        }
        open
    }
}
