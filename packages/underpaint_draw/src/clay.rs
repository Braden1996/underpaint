//! Clay frames: plain grey, with one plain colour for each person.
//!
//! This is what a video model gets. It has no material and no pattern, because a model copies a
//! painted surface instead of making a real one. A person has a colour, because "the red
//! figure is Mara" keeps people apart when they cross or stand far away.

use glam::Vec3;
use underpaint_camera::View;
use underpaint_motion::Moment;

use crate::mesh::{Mesh, Owner};
use crate::num::{byte, nearest, real};
use crate::picture::Picture;
use crate::shadow::{Shadow, focus};
use crate::soft::soften;
use crate::surface::{Hit, meet, surfaces};

/// The colours in the order of the cast, by a name that everybody knows. Anybody after the last
/// one stays grey.
pub const COLOURS: [(&str, [f32; 3]); 6] = [
    ("red", [1.0, 0.24, 0.2]),
    ("blue", [0.2, 0.44, 1.0]),
    ("yellow", [1.0, 0.86, 0.12]),
    ("green", [0.16, 0.78, 0.34]),
    ("purple", [0.66, 0.3, 0.95]),
    ("orange", [1.0, 0.54, 0.1]),
];

/// The direction of the sun, from the ground: high, behind the camera's left shoulder in a view to the north.
/// Its length is one.
const SUN: Vec3 = Vec3::new(-0.579_065, -0.419_323, 0.699_871);
const SKY: f32 = 0.83;
const GROUND: f32 = 0.7;
const PERSON: f32 = 0.86;
const PROP: f32 = 0.6;

/// Draws what this camera sees, one sample for each pixel.
pub fn clay(moment: &Moment, view: &View, width: usize, height: usize) -> Picture {
    let mesh = Mesh::bare(moment);
    let shadow = Shadow::new(&mesh, focus(view), SUN);
    let covers = surfaces(&mesh, view, width, height);
    let mut light = Vec::with_capacity(width * height);
    let mut people = Vec::with_capacity(width * height);
    for (index, cover) in covers.into_iter().enumerate() {
        let across = (real(index % width) + 0.5) / real(width) * 2.0 - 1.0;
        let up = 1.0 - (real(index / width) + 0.5) / real(height) * 2.0;
        let ray = view.ray(across, up);
        let hit = meet(&mesh, cover, ray, view.eye);
        let owner = hit.and_then(|hit| hit.part).map(|part| mesh.parts[part].owner);
        people.push(match owner {
            Some(Owner::Person(person)) => COLOURS.get(person),
            Some(Owner::Prop(_)) | None => None,
        });
        light.push(shade(hit, owner, ray, view.eye, &shadow));
    }
    let light = soften(&light, width, height);
    let pixels = light.iter().zip(people);
    let rgb = pixels.flat_map(|(light, person)| {
        person.map_or([1.0; 3], |(_, colour)| *colour).map(|share| byte((light * share).clamp(0.0, 1.0)))
    });
    Picture { width, height, rgb: rgb.collect() }
}

fn shade(hit: Option<Hit>, owner: Option<Owner>, ray: Vec3, eye: Vec3, shadow: &Shadow) -> f32 {
    let Some(hit) = hit else { return SKY + ray.normalize().z * 0.16 };
    let tone = match owner {
        Some(Owner::Person(_)) => PERSON,
        Some(Owner::Prop(_)) => PROP,
        None => GROUND * tiles(hit.place, hit.far),
    };
    let normal = hit.normal.normalize_or(Vec3::Z);
    let sun = normal.dot(SUN).max(0.0);
    let sun = if sun > 0.0 { sun * shadow.lit(hit.place, normal) } else { 0.0 };
    // The sky lights what faces up, and the ground lights a little of what faces down.
    let open = normal.z * 0.5 + 0.5;
    let light = 0.62 * sun + 0.26 * open + 0.26;
    let far = (hit.place - eye).length() - 8.0;
    let haze = if far > 0.0 { 1.0 - 1.0 / (1.0 + far * 0.014 + far * far * 0.0001) } else { 0.0 };
    let surface = (tone * light).sqrt() * 0.98;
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
