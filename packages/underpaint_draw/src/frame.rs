//! One grey frame: surfaces, sun, sky, shadow and haze.

use glam::{Vec2, Vec3};
use underpaint_camera::View;
use underpaint_motion::Moment;

use crate::mesh::Mesh;
use crate::num::{byte, nearest, real, whole};
use crate::picture::Picture;
use crate::raster::fill;

/// How much work goes into the edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    /// One sample for each pixel, and softened edges. For film.
    Quick,
    /// Four samples for each pixel. For stills.
    Fine,
}

/// The direction of the sun, from the ground: high, behind the camera's left shoulder in a view to the north.
/// Its length is one.
const SUN: Vec3 = Vec3::new(-0.579_065, -0.419_323, 0.699_871);
/// Nothing nearer than this is drawn.
const NEAR: f32 = 0.05;
const SHADOW: usize = 1536;
/// Half the width of the ground that has sharp shadows, in metres.
const REACH: f32 = 11.0;
const SKY: f32 = 0.83;
const GROUND: f32 = 0.7;

/// Which face is nearest at a pixel, and how much of its second and third corner is there. It is
/// kept small, because one frame has more than half a million of them.
#[derive(Clone, Copy)]
struct Cover {
    /// One over the depth. 0 is nothing.
    near: f32,
    face: u32,
    second: f32,
    third: f32,
}

/// How light each pixel is, and which person is there.
pub(crate) struct Drawn {
    pub light: Vec<f32>,
    pub people: Vec<Option<usize>>,
}

/// The surface at a pixel.
#[derive(Clone, Copy)]
struct Hit {
    /// One over the depth. 0 is nothing.
    near: f32,
    place: Vec3,
    normal: Vec3,
    tone: f32,
    person: Option<usize>,
}

/// Draws what this camera sees.
pub fn frame(moment: &Moment, view: &View, width: usize, height: usize, detail: Detail) -> Picture {
    let light = draw(moment, view, width, height, detail).light;
    Picture { width, height, rgb: light.iter().flat_map(|value| [byte(value.clamp(0.0, 1.0)); 3]).collect() }
}

pub(crate) fn draw(moment: &Moment, view: &View, width: usize, height: usize, detail: Detail) -> Drawn {
    let mesh = Mesh::of(moment);
    let times = if detail == Detail::Fine { 2 } else { 1 };
    let (w, h) = (width * times, height * times);
    // Shadows are sharpest where the camera looks, not where it stands.
    let shadow = Shadow::new(&mesh, focus(view));
    let covers = surfaces(&mesh, view, w, h);
    let mut light = vec![0.0_f32; w * h];
    let mut people = Vec::with_capacity(w * h);
    for (row, line) in light.chunks_exact_mut(w).enumerate() {
        for (column, value) in line.iter_mut().enumerate() {
            let across = (real(column) + 0.5) / real(w) * 2.0 - 1.0;
            let up = 1.0 - (real(row) + 0.5) / real(h) * 2.0;
            let ray = view.ray(across, up);
            let hit = grounded(surface(&mesh, covers[row * w + column]), ray, view.eye);
            people.push(hit.person);
            *value = shade(&hit, ray, view.eye, &shadow);
        }
    }
    let light = if detail == Detail::Fine { halve(&light, width, height) } else { soften(&light, width, height) };
    Drawn { light, people }
}

fn focus(view: &View) -> Vec2 {
    let flat = view.ahead.truncate().normalize_or(Vec2::Y);
    let far = if view.ahead.z < -0.05 { (view.eye.z / -view.ahead.z).min(9.0) } else { 9.0 };
    view.eye.truncate() + flat * far
}

/// The sun's own picture of the stage: how near to it each place is.
struct Shadow {
    right: Vec3,
    up: Vec3,
    middle: Vec3,
    near: Vec<f32>,
}

impl Shadow {
    fn new(mesh: &Mesh, focus: Vec2) -> Self {
        let (right, up) = SUN.any_orthonormal_pair();
        let mut shadow = Self { right, up, middle: focus.extend(0.5), near: vec![f32::MIN; SHADOW * SHADOW] };
        let seen: Vec<Vec3> = mesh.corners.iter().map(|corner| shadow.sees(corner.place)).collect();
        for face in &mesh.faces {
            let [a, b, c] = face.map(|index| seen[index]);
            fill(SHADOW, SHADOW, [a, b, c].map(Vec3::truncate), |pixel, share| {
                let depth = Vec3::new(a.z, b.z, c.z).dot(share);
                shadow.near[pixel] = shadow.near[pixel].max(depth);
            });
        }
        shadow
    }

    fn sees(&self, place: Vec3) -> Vec3 {
        let away = place - self.middle;
        let across = |axis: Vec3| (away.dot(axis) / REACH * 0.5 + 0.5) * real(SHADOW);
        Vec3::new(across(self.right), across(self.up), away.dot(SUN))
    }

    /// The share of the sun that reaches a place, from 0 to 1.
    fn lit(&self, place: Vec3, normal: Vec3) -> f32 {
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

fn surfaces(mesh: &Mesh, view: &View, w: usize, h: usize) -> Vec<Cover> {
    let mut covers = vec![Cover { near: 0.0, face: 0, second: 0.0, third: 0.0 }; w * h];
    let depth: Vec<f32> = mesh.corners.iter().map(|corner| (corner.place - view.eye).dot(view.ahead)).collect();
    for (face, index) in mesh.faces.iter().zip(0_u32..) {
        let corners = face.map(|index| mesh.corners[index]);
        let depths = face.map(|index| depth[index]);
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

fn surface(mesh: &Mesh, cover: Cover) -> Hit {
    let face = usize::try_from(cover.face).ok().and_then(|index| mesh.faces.get(index));
    let Some(face) = face.filter(|_| cover.near > 0.0) else {
        return Hit { near: 0.0, place: Vec3::ZERO, normal: Vec3::Z, tone: 0.0, person: None };
    };
    let corners = face.map(|index| mesh.corners[index]);
    let weight = Vec3::new(1.0 - cover.second - cover.third, cover.second, cover.third);
    Hit {
        near: cover.near,
        place: mix(weight, corners.map(|corner| corner.place)),
        normal: mix(weight, corners.map(|corner| corner.normal)),
        tone: corners[0].tone,
        person: usize::try_from(cover.face)
            .map(|face| mesh.people.partition_point(|end| *end <= face))
            .ok()
            .filter(|person| *person < mesh.people.len()),
    }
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

/// The surface, or the ground where that is nearer.
fn grounded(hit: Hit, ray: Vec3, eye: Vec3) -> Hit {
    if ray.z < 0.0 {
        let far = -eye.z / ray.z;
        if 1.0 / far > hit.near {
            let place = eye + ray * far;
            return Hit { near: 1.0 / far, place, normal: Vec3::Z, tone: GROUND * tiles(place, far), person: None };
        }
    }
    hit
}

fn shade(hit: &Hit, ray: Vec3, eye: Vec3, shadow: &Shadow) -> f32 {
    let sky = SKY + ray.normalize().z * 0.16;
    if hit.near <= 0.0 {
        return sky;
    }
    let normal = hit.normal.normalize_or(Vec3::Z);
    let sun = normal.dot(SUN).max(0.0);
    let sun = if sun > 0.0 { sun * shadow.lit(hit.place, normal) } else { 0.0 };
    // The sky lights what faces up, and the ground lights a little of what faces down.
    let open = normal.z * 0.5 + 0.5;
    let light = 0.62 * sun + 0.26 * open + 0.26;
    let far = (hit.place - eye).length() - 8.0;
    let haze = if far > 0.0 { 1.0 - 1.0 / (1.0 + far * 0.014 + far * far * 0.0001) } else { 0.0 };
    let surface = (hit.tone * light).sqrt() * 0.98;
    surface + (SKY - surface) * haze.min(0.92)
}

/// Faint lines, one metre apart, so that a move of the camera can be seen on an empty ground.
fn tiles(place: Vec3, far: f32) -> f32 {
    let faint = (1.0 - far / 26.0) * 0.16;
    if faint <= 0.0 {
        return 1.0;
    }
    let wide = 0.006 + 0.0012 * far;
    let line = |at: f32| (1.0 - (at - nearest(at)).abs() / wide).max(0.0);
    1.0 - faint * line(place.x).max(line(place.y))
}

fn halve(light: &[f32], width: usize, height: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(width * height);
    for row in 0..height {
        for column in 0..width {
            let at = 2 * (row * 2 * width + column);
            out.push((light[at] + light[at + 1] + light[at + 2 * width] + light[at + 2 * width + 1]) / 4.0);
        }
    }
    out
}

/// Blends each hard edge with its neighbours along the edge.
fn soften(light: &[f32], width: usize, height: usize) -> Vec<f32> {
    let mut out = light.to_vec();
    for row in 1..height.saturating_sub(1) {
        for column in 1..width.saturating_sub(1) {
            let at = row * width + column;
            let (here, north, south) = (light[at], light[at - width], light[at + width]);
            let (west, east) = (light[at - 1], light[at + 1]);
            let across = (north - here).abs().max((south - here).abs());
            let along = (west - here).abs().max((east - here).abs());
            if across.max(along) > 0.035 {
                let near = if across > along { f32::midpoint(north, south) } else { f32::midpoint(west, east) };
                out[at] = here + (near - here) * 0.42;
            }
        }
    }
    out
}
