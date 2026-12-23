//! Which surface each pixel shows.

use glam::{Vec2, Vec3};
use underpaint_camera::View;

use crate::mesh::Mesh;
use crate::num::real;
use crate::raster::fill;

/// Nothing nearer than this is drawn.
const NEAR: f32 = 0.05;

/// Which face is nearest at a pixel, and how much of its second and third corner is there. It is
/// kept small, because one frame has more than half a million of them.
#[derive(Clone, Copy)]
pub(crate) struct Cover {
    /// One over the depth. 0 is nothing.
    near: f32,
    face: u32,
    second: f32,
    third: f32,
}

/// The surface at a pixel.
#[derive(Clone, Copy)]
pub(crate) struct Hit {
    /// The depth, in metres along the view.
    pub far: f32,
    pub place: Vec3,
    pub normal: Vec3,
    /// The part of the mesh. Nothing is the ground.
    pub part: Option<usize>,
}

pub(crate) fn surfaces(mesh: &Mesh, view: &View, w: usize, h: usize) -> Vec<Cover> {
    let mut covers = vec![Cover { near: 0.0, face: 0, second: 0.0, third: 0.0 }; w * h];
    let depth: Vec<f32> = mesh.corners.iter().map(|corner| (corner.place - view.eye).dot(view.ahead)).collect();
    for (face, index) in mesh.faces.iter().zip(0_u32..) {
        if mesh.parts[face.part].away {
            continue;
        }
        let corners = face.corners.map(|index| mesh.corners[index]);
        let depths = face.corners.map(|index| depth[index]);
        // The part in front of the camera, as weights of the three corners.
        let part = clip(depths);
        for last in 2..part.len() {
            let weights = [part[0], part[last - 1], part[last]];
            let places = corners.map(|corner| corner.place);
            let seen = weights.map(|weight| view.project(mix(weight, places)));
            let flat = seen.map(|at| Vec2::new((at.x * 0.5 + 0.5) * real(w), (0.5 - at.y * 0.5) * real(h)));
            let nears = Vec3::from(seen.map(|at| 1.0 / at.z));
            fill(w, h, flat, |pixel, share| {
                let near = nears.dot(share);
                if near > covers[pixel].near {
                    let weight = mix(share * nears / near, weights);
                    covers[pixel] = Cover { near, face: index, second: weight.y, third: weight.z };
                }
            });
        }
    }
    covers
}

/// The surface behind a pixel, if any.
pub(crate) fn surface(mesh: &Mesh, cover: Cover) -> Option<Hit> {
    let face = usize::try_from(cover.face).ok().and_then(|index| mesh.faces.get(index));
    let face = face.filter(|_| cover.near > 0.0)?;
    let corners = face.corners.map(|index| mesh.corners[index]);
    let weight = Vec3::new(1.0 - cover.second - cover.third, cover.second, cover.third);
    Some(Hit {
        far: 1.0 / cover.near,
        place: mix(weight, corners.map(|corner| corner.place)),
        normal: mix(weight, corners.map(|corner| corner.normal)),
        part: Some(face.part),
    })
}

/// What a ray meets first: a surface, the ground, or the sky.
pub(crate) fn meet(mesh: &Mesh, cover: Cover, ray: Vec3, eye: Vec3) -> Option<Hit> {
    let hit = surface(mesh, cover);
    let far = -eye.z / ray.z;
    if ray.z < 0.0 && hit.is_none_or(|hit| far < hit.far) {
        return Some(Hit { far, place: eye + ray * far, normal: Vec3::Z, part: None });
    }
    hit
}

fn mix(share: Vec3, [a, b, c]: [Vec3; 3]) -> Vec3 {
    a * share.x + b * share.y + c * share.z
}

/// Cuts away the part of a triangle that is behind the camera.
fn clip(depths: [f32; 3]) -> Vec<Vec3> {
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    if depths.iter().all(|depth| *depth > NEAR) {
        return axes.to_vec();
    }
    let mut part = Vec::with_capacity(4);
    for index in 0..3 {
        let next = (index + 1) % 3;
        let (here, there) = (depths[index] - NEAR, depths[next] - NEAR);
        if here > 0.0 {
            part.push(axes[index]);
        }
        if (here > 0.0) != (there > 0.0) {
            part.push(axes[index].lerp(axes[next], here / (here - there)));
        }
    }
    part
}

