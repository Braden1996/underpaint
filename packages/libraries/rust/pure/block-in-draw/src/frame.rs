//! One frame for people: colour, material, sun, sky, lamps and haze.

use block_in_camera::View;
use block_in_motion::Moment;
use block_in_schema::{Colour, Head, Material, Scene, Shape};
use glam::{Vec2, Vec3};
use rayon::prelude::*;

use crate::lamp::Lamp;
use crate::material::{Paint, linear, paint, usual};
use crate::mesh::{Mesh, Owner, Skin};
use crate::num::{byte, real, whole};
use crate::picture::Picture;
use crate::shadow::{Shadow, focus};
use crate::sky::{Air, power};
use crate::soft::{bloom, halve, soften};
use crate::surface::{Hit, meet, surfaces};

/// How much work goes into the edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    /// One sample for each pixel, and softened edges. For film.
    Quick,
    /// Four samples where two things meet or a surface bends, and one everywhere else. For plans, of which there are many.
    Edges,
    /// Four samples for each pixel. For stills.
    Fine,
}

/// The tops that people wear when the scene names none, so that they can be told apart.
const TOPS: [[u8; 3]; 6] = [
    [0x8c, 0x3b, 0x33],
    [0x35, 0x55, 0x86],
    [0xb0, 0x8a, 0x3a],
    [0x4d, 0x74, 0x4b],
    [0x6d, 0x4b, 0x80],
    [0x9d, 0x62, 0x3a],
];

/// The top of the person at this place in the cast, when the scene names none.
pub const fn usual_top(index: usize) -> Colour {
    Colour(TOPS[index % TOPS.len()])
}

/// Everything that is the same for each pixel of a frame.
pub(crate) struct Set<'a> {
    scene: &'a Scene,
    moment: &'a Moment,
    pub mesh: Mesh,
    /// The colour and the material of each part of the mesh, and the light that it gives off.
    paints: Vec<(Material, Vec3, Vec3)>,
    ground: Vec3,
    air: Air,
    shadow: Shadow,
    lamps: Vec<Lamp>,
    eye: Vec3,
    /// The width of a pixel one metre away.
    grain: f32,
}

/// Draws what this camera sees.
pub fn frame(scene: &Scene, moment: &Moment, view: &View, width: usize, height: usize, detail: Detail) -> Picture {
    let times = if detail == Detail::Quick { 1 } else { 2 };
    let (w, h) = (width * times, height * times);
    let set = Set::new(scene, moment, view, real(w));
    let covers = surfaces(&set.mesh, view, w, h);
    let mut light = vec![Vec3::ZERO; w * h];
    let look = |row: usize, column: usize| {
        let up = 1.0 - (real(row) + 0.5) / real(h) * 2.0;
        let across = (real(column) + 0.5) / real(w) * 2.0 - 1.0;
        let ray = view.ray(across, up);
        // Corners get a little less light, as behind a real lens.
        let edge = 1.0 - 0.13 * (across * across + up * up);
        (meet(&set.mesh, covers[row * w + column], ray, set.eye), ray, edge)
    };
    let fill = |row: usize, column: usize, value: &mut Vec3| {
        let (hit, ray, edge) = look(row, column);
        *value = set.see(hit, ray, 1.0) * edge;
    };
    if detail == Detail::Edges {
        light.par_chunks_exact_mut(w * 2).enumerate().for_each(|(row, lines)| {
            let (upper, lower) = lines.split_at_mut(w);
            let pairs = upper.as_chunks_mut::<2>().0.iter_mut().zip(lower.as_chunks_mut::<2>().0);
            for (column, (upper, lower)) in pairs.enumerate() {
                let places = [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(down, right)| (row * 2 + down, column * 2 + right));
                let four = places.map(|(row, column)| look(row, column));
                let ([one, two], [three, last]) = (upper, lower);
                let values = [one, two, three, last];
                if let Four::Same(hit) = same(four.map(|(hit, ..)| hit)) {
                    let ray = four.iter().map(|(_, ray, _)| *ray).sum::<Vec3>() / 4.0;
                    let one = set.see(hit, ray, 2.0) * four[0].2;
                    for value in values {
                        *value = one;
                    }
                } else {
                    for (value, (row, column)) in values.into_iter().zip(places) {
                        fill(row, column, value);
                    }
                }
            }
        });
    } else {
        light.par_chunks_exact_mut(w).enumerate().for_each(|(row, line)| {
            line.iter_mut().enumerate().for_each(|(column, value)| fill(row, column, value));
        });
    }
    let light = if detail == Detail::Quick { light } else { halve(&light, width, height) };
    let mut light = bloom(light, width, height);
    for value in &mut light {
        *value = develop(*value);
    }
    let light = if detail == Detail::Quick { soften(&light, width, height) } else { light };
    let curve = curve();
    let rgb = light.iter().flat_map(|value| value.to_array().map(|part| curve[whole(part * 4095.0 + 0.5).min(4095)]));
    Picture { width, height, rgb: rgb.collect() }
}

/// What the four samples of one pixel show.
enum Four {
    /// One flat piece of one thing, with its middle, or nothing but air.
    Same(Option<Hit>),
    Different,
}

fn same(hits: [Option<Hit>; 4]) -> Four {
    if hits.iter().all(Option::is_none) {
        return Four::Same(None);
    }
    let [Some(first), Some(second), Some(third), Some(fourth)] = hits else { return Four::Different };
    let all = [first, second, third, fourth];
    let near = all.iter().map(|hit| hit.far).fold(f32::MAX, f32::min);
    let flat = |hit: &Hit| hit.part == first.part && hit.normal.dot(first.normal) > 0.99 && hit.far < near * 1.03;
    let middle = |of: fn(&Hit) -> Vec3| all.iter().map(of).sum::<Vec3>() / 4.0;
    if !all.iter().all(flat) {
        return Four::Different;
    }
    let far = all.iter().map(|hit| hit.far).sum::<f32>() / 4.0;
    Four::Same(Some(Hit { far, place: middle(|hit| hit.place), normal: middle(|hit| hit.normal), part: first.part }))
}

/// Bright light rolls off to white, as on film.
pub(crate) fn develop(light: Vec3) -> Vec3 {
    let above = light * (light * 2.51 + Vec3::splat(0.03));
    let under = light * (light * 2.43 + Vec3::splat(0.59)) + Vec3::splat(0.14);
    (above / under).clamp(Vec3::ZERO, Vec3::ONE)
}

/// From light to the byte that a file stores for it.
pub(crate) fn curve() -> Vec<u8> {
    let store =
        |share: f32| if share <= 0.003_130_8 { share * 12.92 } else { 1.055 * libm::powf(share, 1.0 / 2.4) - 0.055 };
    (0..4096).map(|step| byte(store(real(step) / 4095.0))).collect()
}

impl<'a> Set<'a> {
    pub(crate) fn new(scene: &'a Scene, moment: &'a Moment, view: &View, width: f32) -> Self {
        let mesh = Mesh::dressed(moment);
        let air = Air::new(&scene.light);
        let paints = mesh.parts.iter().map(|part| look(scene, moment, part.owner, part.skin)).collect();
        let glowing = scene.props.iter().zip(&moment.props).enumerate();
        let lamps = glowing.filter_map(|(index, (prop, solid))| {
            let glow = prop.glow.filter(|glow| glow.reach * solid.shine > 0.0)?;
            Some(Lamp::new(index, solid.centre, linear(glow.colour) * (glow.reach * glow.reach * solid.shine)))
        });
        Self {
            scene,
            moment,
            lamps: lamps.collect(),
            paints,
            ground: linear(scene.ground.colour.unwrap_or_else(|| usual(scene.ground.material))),
            shadow: Shadow::new(&mesh, focus(view), air.sun),
            air,
            mesh,
            eye: view.eye,
            grain: 36.0 / view.lens / width,
        }
    }

    /// The light that comes to the eye along a ray that stands for so many samples in a row.
    pub(crate) fn see(&self, hit: Option<Hit>, ray: Vec3, samples: f32) -> Vec3 {
        let long = ray.length();
        let way = ray / long;
        let far = hit.map_or(60.0, |hit| hit.far * long);
        let mut light = hit.map_or_else(
            || self.air.sky(way),
            |hit| {
                let clear = libm::expf(-far * self.air.haze);
                let air = self.air.sky(way.with_z(way.z.max(0.02)));
                self.shade(&hit, way, far, samples) * clear + air * (1.0 - clear)
            },
        );
        for lamp in &self.lamps {
            light += lamp.glow(self.eye, way, far) * (self.air.haze * 0.16);
        }
        light * self.air.exposure
    }

    fn shade(&self, hit: &Hit, way: Vec3, far: f32, samples: f32) -> Vec3 {
        let mut normal = hit.normal.normalize_or(Vec3::Z);
        // The inside of a coat is seen from behind.
        if hit.part.is_some() && normal.dot(way) > 0.25 {
            normal = -normal;
        }
        let (paint, own) = self.surface(hit, normal, far, self.grain * samples);
        let sun = normal.dot(self.air.sun).max(0.0);
        let sun =
            if sun > 0.0 && self.air.sun_light != Vec3::ZERO { sun * self.shadow.lit(hit.place, normal) } else { 0.0 };
        let open = normal.z * 0.5 + 0.5;
        let mut light = (self.air.below.lerp(self.air.above, open)) * self.room(hit) + self.air.sun_light * sun;
        let mirror = way - normal * (2.0 * way.dot(normal));
        let mut spots = Vec3::ZERO;
        for lamp in &self.lamps {
            let lit = lamp.on(&self.mesh, hit.place, normal);
            light += lit;
            if paint.shine > 0.0 && lit != Vec3::ZERO {
                let to = (lamp.place - hit.place).normalize_or(Vec3::Z);
                spots += lit * (paint.shine * power(mirror.dot(to).max(0.0), 4) * 2.0);
            }
        }
        // A lit glass is brightest where it is looked straight into.
        let straight = -normal.dot(way);
        let mut seen = paint.colour * light + own * (0.35 + 0.65 * straight.max(0.0));
        if paint.shine > 0.0 {
            let grazing = power(1.0 - (-way.dot(normal)).clamp(0.0, 1.0), 2);
            seen += self.air.sky(mirror.with_z(mirror.z.abs())) * (paint.shine * (0.12 + 0.7 * grazing));
            seen += self.air.sun_light * (sun * paint.shine * power(mirror.dot(self.air.sun).max(0.0), 5));
        }
        seen + spots
    }

    /// The paint at a place, and the light that it gives off itself.
    fn surface(&self, hit: &Hit, normal: Vec3, far: f32, dot: f32) -> (Paint, Vec3) {
        let grain = dot * far / hit.normal.dot(Vec3::Z).abs().clamp(0.2, 1.0);
        let Some(part) = hit.part else {
            let ground = paint(self.scene.ground.material, self.ground, hit.place.truncate(), grain);
            return (ground, Vec3::ZERO);
        };
        let (material, colour, own) = self.paints[part];
        let Owner::Prop(index) = self.mesh.parts[part].owner else {
            return (Paint { colour, shine: if material == Material::Metal { 0.5 } else { 0.0 } }, own);
        };
        let solid = &self.moment.props[index];
        let place = solid.local(hit.place) + Vec3::Z * (solid.size.z / 2.0);
        let side = Vec3::from(solid.axes.map(|axis| normal.dot(axis))).abs();
        let at = if side.z > 0.75 {
            place.truncate()
        } else if matches!(solid.shape, Shape::Cylinder | Shape::Cone | Shape::Ball | Shape::Ring) {
            // Round things are unrolled.
            Vec2::new(libm::atan2f(place.y, place.x) * solid.size.x / 2.0, place.z)
        } else if side.x > side.y {
            Vec2::new(place.y, place.z)
        } else {
            Vec2::new(place.x, place.z)
        };
        (paint(material, colour, at, dot * far), own)
    }

    /// The share of the sky that a place on the ground sees: less beside a wall or under a person.
    fn room(&self, hit: &Hit) -> f32 {
        if hit.part.is_some() {
            return 1.0;
        }
        let at = hit.place.truncate();
        let mut open = 1.0_f32;
        for person in &self.moment.people {
            let far = person.place.truncate().distance_squared(at) / 0.16;
            open *= 1.0 - 0.45 / (1.0 + far * far);
        }
        for prop in &self.moment.props {
            let low = prop.centre.z - prop.size.z / 2.0;
            if low < 0.3 {
                let local = prop.local(hit.place).truncate().abs();
                let gap = (local - prop.size.truncate() / 2.0).max(Vec2::ZERO).length() / prop.size.z.clamp(0.1, 0.9);
                open *= 1.0 - 0.5 * (1.0 - gap).max(0.0) * (1.0 - gap).max(0.0);
            }
        }
        open
    }
}

/// The material, the colour and the own light of one part.
fn look(scene: &Scene, moment: &Moment, owner: Owner, skin: Skin) -> (Material, Vec3, Vec3) {
    let index = match owner {
        Owner::Prop(index) => {
            let prop = &scene.props[index];
            let shine = moment.props[index].shine;
            let own = prop.glow.map_or(Vec3::ZERO, |glow| linear(glow.colour) * (2.6 * shine));
            return (prop.material, linear(prop.colour.unwrap_or_else(|| usual(prop.material))), own);
        }
        Owner::Person(index) => index,
    };
    let wears = moment.people[index].wears;
    let top = wears.top.unwrap_or_else(|| usual_top(index));
    let usual_hair = match wears.head {
        Head::Helmet => usual(Material::Metal),
        Head::Hood => top,
        Head::Short | Head::Long | Head::Bald => Colour([0x3a, 0x2a, 0x20]),
    };
    let colour = match skin {
        Skin::Top => top,
        Skin::Legs => wears.legs.unwrap_or(Colour([0x3d, 0x38, 0x35])),
        Skin::Shoes => Colour([0x2a, 0x22, 0x1c]),
        Skin::Hair => wears.hair.unwrap_or(usual_hair),
        Skin::Eyes => Colour([0x14, 0x10, 0x0e]),
        Skin::Bare | Skin::Thing => wears.skin.unwrap_or(Colour([0xc2, 0x92, 0x74])),
    };
    let metal = skin == Skin::Hair && wears.head == Head::Helmet;
    (if metal { Material::Metal } else { Material::Cloth }, linear(colour), Vec3::ZERO)
}
