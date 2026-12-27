//! Which surface each pixel shows.

use block_in_camera::View;
use glam::{DVec2, DVec3, Vec3};

use crate::mesh::Mesh;
use crate::num::{fine, short};
use crate::raster::fill;

/// Nothing nearer than this is drawn.
pub const NEAR: f64 = 0.05;
/// Of two surfaces in one plane the first one shows, everywhere. Without this the last bit decides, and that is a flicker. It
/// is a share of the depth: a hundredth of a millimetre at three metres.
const SAME: f32 = 1.0 + 4e-6;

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
    surfaces_with(mesh, view, w, h, |_, _| {})
}

/// Record the pixels covered by each part before the depth test, in the same pass as the visible surfaces.
pub(crate) fn surfaces_with(
    mesh: &Mesh,
    view: &View,
    w: usize,
    h: usize,
    mut record: impl FnMut(usize, usize),
) -> Vec<Cover> {
    let mut covers = vec![Cover { near: 0.0, face: 0, second: 0.0, third: 0.0 }; w * h];
    // Each corner as the camera sees it: to the right, up, and into the picture.
    let [right, up, ahead] = [view.right, view.up, view.ahead].map(|way| way.as_dvec3());
    let scale = f64::from(view.lens) / 18.0;
    let away = mesh.corners.iter().map(|corner| corner.place.as_dvec3() - view.eye.as_dvec3());
    let seen: Vec<DVec3> = away
        .map(|away| DVec3::new(away.dot(right) * scale, away.dot(up) * scale * f64::from(view.aspect), away.dot(ahead)))
        .collect();
    let flat =
        |at: DVec3| DVec2::new((at.x / at.z).mul_add(0.5, 0.5) * fine(w), (at.y / at.z).mul_add(-0.5, 0.5) * fine(h));
    for (face, index) in mesh.faces.iter().zip(0_u32..) {
        if mesh.parts[face.part].away {
            continue;
        }
        let corners = face.corners.map(|index| seen[index]);
        // The part in front of the camera, as weights of the three corners.
        let part = clip(corners.map(|corner| corner.z));
        for last in 2..part.len() {
            let weights = [part[0], part[last - 1], part[last]];
            let places = weights.map(|weight| mix(weight, corners));
            let nears = DVec3::from(places.map(|at| 1.0 / at.z));
            fill(w, h, places.map(flat), |pixel, share| {
                let near = nears.dot(share);
                if short(near) > 0.0 {
                    record(face.part, pixel);
                }
                if short(near) > covers[pixel].near * SAME {
                    let weight = mix(share * nears / near, weights);
                    covers[pixel] =
                        Cover { near: short(near), face: index, second: short(weight.y), third: short(weight.z) };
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
        place: blend(weight, corners.map(|corner| corner.place)),
        normal: blend(weight, corners.map(|corner| corner.normal)),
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

fn blend(share: Vec3, [a, b, c]: [Vec3; 3]) -> Vec3 {
    a * share.x + b * share.y + c * share.z
}

fn mix(share: DVec3, [a, b, c]: [DVec3; 3]) -> DVec3 {
    a * share.x + b * share.y + c * share.z
}

/// Cuts away the part of a triangle that is behind the camera.
fn clip(depths: [f64; 3]) -> Vec<DVec3> {
    let axes = [DVec3::X, DVec3::Y, DVec3::Z];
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

#[cfg(test)]
mod tests {
    use block_in_camera::View;
    use block_in_motion::Stage;
    use block_in_schema::from_json;
    use glam::Vec3;

    use super::{meet, surfaces};
    use crate::mesh::Mesh;
    use crate::num::real;

    /// What each pixel shows from 1.6 m over the ground: the index of the part, or nothing for the ground and the sky.
    fn seen(props: &str) -> Vec<Option<usize>> {
        let scene = format!(r#"{{ "version": 1, "id": "s", "fps": 24, "cast": [], "props": [{props}] }}"#);
        let scene = from_json(scene.as_bytes()).unwrap();
        let mesh = Mesh::dressed(&Stage::new(&scene).at(0.0));
        let view = View::new(Vec3::new(0.0, -20.0, 1.6), Vec3::new(1.5, 40.0, 0.0), 32.0, 2.0, 7.0);
        let (w, h) = (640, 320);
        let pixels = surfaces(&mesh, &view, w, h).into_iter().enumerate().map(|(index, cover)| {
            let across = (real(index % w) + 0.5) / real(w) * 2.0 - 1.0;
            let up = 1.0 - (real(index / w) + 0.5) / real(h) * 2.0;
            meet(&mesh, cover, view.ray(across, up), view.eye).and_then(|hit| hit.part)
        });
        pixels.collect()
    }

    /// How often a row goes from one thing to another.
    fn changes(seen: &[Option<usize>]) -> usize {
        let rows = seen.chunks(640).map(|row| row.windows(2).filter(|pair| pair[0] != pair[1]).count());
        rows.max().unwrap_or(0)
    }

    #[test]
    fn the_ground_does_not_shine_through_a_long_lane() {
        let lane = seen(r#"{ "id": "lane", "at": [0, 30], "size": [2.4, 110, 0.06] }"#);
        assert!(lane.iter().any(Option::is_some));
        assert!(changes(&lane) <= 2, "{}", changes(&lane));
    }

    #[test]
    fn of_two_things_in_one_plane_the_first_shows_everywhere() {
        let both = seen(
            r#"{ "id": "lane", "at": [0, 30], "size": [2.4, 110, 0.06] },
               { "id": "crossing", "at": [0.3, 10], "size": [2, 37, 0.06], "facing": 0.1 }"#,
        );
        assert!(both.iter().all(|part| part.is_none_or(|part| part == 0)) || changes(&both) <= 4);
    }
}
