//! One person or thing with nothing round it: for a small round picture beside a name, and for a sheet of all its sides.

use glam::Vec3;
use rayon::prelude::*;
use underpaint_camera::View;
use underpaint_motion::{Moment, bearing_of};
use underpaint_schema::{Light, Scene};

use crate::frame::{Set, curve, develop};
use crate::mesh::Mesh;
use crate::num::{byte, real, side, whole};
use crate::picture::DrawError;
use crate::surface::{surface, surfaces};

/// Far enough away that nothing looks bent.
const AWAY: f32 = 9.0;
/// The share of the picture that the thing fills.
const FILLS: f32 = 0.86;

/// How much of them the picture shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Crop {
    /// All of it.
    Whole,
    /// So much round a place, in metres.
    Round(Vec3, f32),
}

/// Red, green, blue and how much covers what is behind, row by row from the top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cutout {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

impl Cutout {
    /// The picture as a PNG file.
    pub fn png(&self) -> Result<Vec<u8>, DrawError> {
        let mut file = Vec::new();
        let mut encoder = png::Encoder::new(&mut file, side(self.width), side(self.height));
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let written = encoder.write_header().and_then(|mut writer| writer.write_image_data(&self.rgba));
        written.map_err(|error| DrawError(error.to_string()))?;
        Ok(file)
    }
}

/// Everything in `scene` from each of these sides, all as large as each other, in a row. A side is the way from the
/// thing to the camera, and the sun goes round with it. The ground and the sky are left out.
pub fn cutout(scene: &Scene, moment: &Moment, ways: &[Vec3], crop: Crop, width: usize, height: usize) -> Cutout {
    let shape = real(width) / real(height.max(1));
    let mesh = Mesh::dressed(moment, scene);
    let middle = match crop {
        Crop::Round(at, _) => at,
        Crop::Whole => {
            let least = mesh.corners.iter().fold(Vec3::MAX, |least, corner| least.min(corner.place));
            let most = mesh.corners.iter().fold(Vec3::MIN, |most, corner| most.max(corner.place));
            if mesh.corners.is_empty() { Vec3::ZERO } else { least.midpoint(most) }
        }
    };
    let far = match crop {
        Crop::Round(_, wide) => wide * AWAY,
        Crop::Whole => mesh.corners.iter().fold(0.1_f32, |far, corner| far.max(corner.place.distance(middle))) * AWAY,
    };
    let look = |way: Vec3, lens: f32| View::new(middle + way.normalize_or(Vec3::Y) * far, middle, lens, shape, 0.0);
    let lens = match crop {
        Crop::Round(_, wide) => 36.0 * far * shape / wide,
        Crop::Whole => {
            let reach = ways.iter().flat_map(|way| {
                let view = look(*way, 100.0);
                mesh.corners.iter().map(move |corner| view.project(corner.place))
            });
            FILLS * 100.0 / reach.fold(1e-4_f32, |most, at| most.max(at.x.abs()).max(at.y.abs()))
        }
    };
    let views: Vec<Vec<u8>> =
        ways.par_iter().map(|way| side_of(scene, moment, &look(*way, lens), [width, height])).collect();
    let rows =
        (0..height).flat_map(|row| views.iter().flat_map(move |view| &view[row * width * 4..(row + 1) * width * 4]));
    Cutout { width: width * ways.len(), height, rgba: rows.copied().collect() }
}

fn side_of(scene: &Scene, moment: &Moment, view: &View, [width, height]: [usize; 2]) -> Vec<u8> {
    const TIMES: usize = 3;
    let (w, h) = (width * TIMES, height * TIMES);
    let sun = [bearing_of(-view.ahead.truncate()) + 24.0, 42.0];
    let lit = Scene { light: Light { sun: Some(sun), ..scene.light }, ..scene.clone() };
    let set = Set::new(&lit, moment, view, real(w));
    let covers = surfaces(&set.mesh, view, w, h);
    let curve = curve();
    let mut rgba = Vec::with_capacity(width * height * 4);
    for at in 0..width * height {
        let (left, top) = (at % width * TIMES, at / width * TIMES);
        let (mut light, mut there) = (Vec3::ZERO, 0.0);
        for one in 0..TIMES * TIMES {
            let (column, row) = (left + one % TIMES, top + one / TIMES);
            let hit = surface(&set.mesh, covers[row * w + column]);
            if hit.is_some() {
                let across = (real(column) + 0.5) / real(w) * 2.0 - 1.0;
                let up = 1.0 - (real(row) + 0.5) / real(h) * 2.0;
                light += develop(set.see(hit, view.ray(across, up)));
                there += 1.0;
            }
        }
        let colour = light / f32::max(there, 1.0);
        rgba.extend(colour.to_array().map(|part| curve[whole(part * 4095.0 + 0.5).min(4095)]));
        rgba.push(byte(there / real(TIMES * TIMES)));
    }
    rgba
}
