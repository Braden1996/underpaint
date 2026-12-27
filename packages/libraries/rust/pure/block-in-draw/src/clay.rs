//! Clay frames: plain grey, with one plain colour for each person.
//!
//! This is what a video model gets. It has no material and no pattern, because a model copies a
//! painted surface instead of making a real one. A person has a colour, because "the red
//! figure is Mara" keeps people apart when they cross or stand far away.

use block_in_camera::View;
use block_in_motion::{Figure, Moment};
use glam::Vec3;

use crate::melt::{Dot, fade, groups, whole_reach};
use crate::mesh::{Mesh, Owner, Skin};
use crate::num::{byte, nearest, real};
use crate::picture::Picture;
use crate::shadow::{Shadow, focus};
use crate::soft::soften;
use crate::surface::{Cover, Hit, meet, surfaces};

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

const DARK: (&str, [f32; 3]) = ("dark", [0.12; 3]);

/// The direction of the sun, from the ground: high, behind the camera's left shoulder in a view to the north.
/// Its length is one.
const SUN: Vec3 = Vec3::new(-0.579_065, -0.419_323, 0.699_871);
const SKY: f32 = 0.83;
const GROUND: f32 = 0.7;
const PERSON: f32 = 0.86;
/// A head this tall, as a share of the picture, gets eyes and a mouth. Smaller, they are specks
/// that a model reads as dirt. More detail everywhere makes the finished film look like clay.
const FACE: f32 = 0.16;
/// Walls are darker than furniture, and small things are pale, so that a letter can be found in a hand.
const WALL: f32 = 0.42;
const FURNITURE: f32 = 0.62;
const SMALL: f32 = 1.05;

/// How much of the bodies a video model gets to see.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Guide {
    /// One simple solid for each person, without arms or legs. A model copies how a body moves, and
    /// acts better when there is nothing to copy.
    #[default]
    Plain,
    /// Bodies with joints, for the rare gesture that has to be exact.
    Jointed,
    /// The place and the camera, without people or what is in their hands.
    Empty,
}

/// Draws what this camera sees, one sample for each pixel.
pub fn clay(moment: &Moment, view: &View, width: usize, height: usize, guide: Guide) -> Picture {
    let mut all = dots(moment, view, width, height, guide, &[]);
    // Whoever wants joints wants every gesture sharp.
    if guide != Guide::Jointed {
        let (falling, others): (Vec<_>, Vec<_>) = groups(moment).into_iter().partition(|group| group.falls);
        // Dozens of things fall at once, so what is behind all of them is drawn once.
        if !falling.is_empty() {
            let of: Vec<Owner> = falling.iter().flat_map(|group| group.of.iter().copied()).collect();
            let behind = dots(moment, view, width, height, guide, &of);
            for group in &falling {
                fade(&mut all, &behind, group, view, width);
            }
        }
        for group in others {
            let behind = dots(moment, view, width, height, guide, &group.of);
            fade(&mut all, &behind, &group, view, width);
        }
    }
    let rgb = all.iter().flat_map(|dot| dot.rgb.to_array().map(|share| byte(share.clamp(0.0, 1.0))));
    Picture { width, height, rgb: rgb.collect() }.blurred(whole_reach(moment, width))
}

/// Geometry shared by the sharp picture and its measurements.
pub(crate) fn guide_mesh(moment: &Moment, view: &View, guide: Guide, skip: &[Owner]) -> Mesh {
    let near = |person: &Figure| {
        let far = (person.marks.eyes - view.eye).dot(view.ahead);
        let head = person.marks.crown.distance(person.marks.chin) * view.lens * view.aspect / 36.0;
        far > 0.0 && head / far > FACE
    };
    match guide {
        Guide::Jointed => Mesh::clay(moment, near),
        Guide::Plain => Mesh::shapes(moment, skip),
        Guide::Empty => Mesh::empty(moment, skip),
    }
}

/// One ray through each pixel centre, including the ground test.
pub(crate) fn rays(
    mesh: &Mesh,
    view: &View,
    width: usize,
    height: usize,
    covers: Vec<Cover>,
) -> impl Iterator<Item = (Vec3, Option<Hit>)> {
    covers.into_iter().enumerate().map(move |(index, cover)| {
        let across = (real(index % width) + 0.5) / real(width) * 2.0 - 1.0;
        let up = 1.0 - (real(index / width) + 0.5) / real(height) * 2.0;
        let ray = view.ray(across, up);
        (ray, meet(mesh, cover, ray, view.eye))
    })
}

/// The frame without its soft edges, and without whatever is in `skip`.
pub(crate) fn dots(
    moment: &Moment,
    view: &View,
    width: usize,
    height: usize,
    guide: Guide,
    skip: &[Owner],
) -> Vec<Dot> {
    let mesh = guide_mesh(moment, view, guide, skip);
    let shadow = Shadow::new(&mesh, focus(view), SUN);
    let tones: Vec<f32> = moment.props.iter().map(|prop| tone(prop.size)).collect();
    let covers = surfaces(&mesh, view, width, height);
    let mut light = Vec::with_capacity(width * height);
    let mut seen = Vec::with_capacity(width * height);
    for (ray, hit) in rays(&mesh, view, width, height, covers) {
        let owner = hit.and_then(|hit| hit.part).map(|part| mesh.parts[part].owner);
        let dark = hit.and_then(|hit| hit.part).is_some_and(|part| mesh.parts[part].skin == Skin::Eyes);
        let colour = match owner {
            Some(Owner::Person(_)) if dark => Some(&DARK),
            Some(Owner::Person(person)) => COLOURS.get(person),
            Some(Owner::Prop(_)) | None => None,
        };
        let own = hit.and_then(|hit| hit.part).and_then(|part| mesh.parts[part].tint);
        let own = own.map(|colour| Vec3::from(colour.0.map(|part| f32::from(part) / 255.0)));
        seen.push(Dot {
            rgb: colour.map(|(_, colour)| Vec3::from(*colour)).or(own).unwrap_or(Vec3::ONE),
            far: hit.map_or(f32::INFINITY, |hit| hit.far),
            owner,
        });
        let tone = match owner {
            Some(Owner::Person(_)) => PERSON,
            Some(Owner::Prop(index)) => tones.get(index).copied().unwrap_or(FURNITURE),
            None => GROUND,
        };
        light.push(shade(hit, owner.is_none(), tone, ray, view.eye, &shadow));
    }
    let light = soften(&light, width, height);
    light.iter().zip(seen).map(|(light, dot)| Dot { rgb: dot.rgb * *light, ..dot }).collect()
}

fn tone(size: Vec3) -> f32 {
    match size.max_element() {
        long if long < 0.6 => SMALL,
        long if long > 2.4 => WALL,
        _ => FURNITURE,
    }
}

fn shade(hit: Option<Hit>, ground: bool, tone: f32, ray: Vec3, eye: Vec3, shadow: &Shadow) -> f32 {
    let Some(hit) = hit else { return SKY + ray.normalize().z * 0.16 };
    let tone = if ground { tone * tiles(hit.place, hit.far) } else { tone };
    let normal = hit.normal.normalize_or(Vec3::Z);
    let sun = normal.dot(SUN).max(0.0);
    let sun = if sun > 0.0 { sun * shadow.lit(hit.place, normal) } else { 0.0 };
    // The sky lights what faces up, and the ground lights a little of what faces down.
    let open = normal.z * 0.5 + 0.5;
    // Two weak lamps from the side that nothing blocks, so that the corners of a closed room show.
    let sides = 0.13 * normal.x.max(0.0) + 0.05 * (-normal.x).max(0.0) + 0.09 * normal.y.max(0.0);
    let light = 0.5 * sun + 0.3 * open + 0.3 + sides;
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
