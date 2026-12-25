//! The solid of somebody who rolls, slides or dives, turned into a soft block of room and back.
//!
//! A video model copies the pose of a solid that lies down. A block has no pose, and an edge that fades says that the
//! body does not have to fill it.

use glam::Vec3;
use underpaint_camera::View;
use underpaint_motion::{Loose, Moment, forward, lerp, right_of};

use crate::mesh::Corner;
use crate::num::{real, whole};
use crate::soft::spread_mask;

/// How square the block is: 2 is an egg, and a high number a box with sharp edges.
const SQUARE: f32 = 6.0;
/// Metres that the edge fades on each side.
const EDGE: f32 = 0.09;
/// Pixels. More than this is a cloud, and slow to draw.
const MOST: f32 = 48.0;

/// Pushes the surface of a solid out to the block, each point along its own way from the middle of the body.
pub(crate) fn melt(corners: &mut [Corner], loose: &Loose) {
    let axes = [right_of(loose.facing), forward(loose.facing), Vec3::Z];
    let half = loose.size / 2.0;
    let middle = corners.iter().map(|corner| corner.place).sum::<Vec3>() / real(corners.len().max(1));
    for corner in corners {
        let way = (corner.place - middle).normalize_or(Vec3::Z);
        let local = Vec3::from(axes.map(|axis| way.dot(axis)));
        let power = |value: f32, to: f32| libm::powf(value.abs(), to);
        let sides = local / half;
        let sum = power(sides.x, SQUARE) + power(sides.y, SQUARE) + power(sides.z, SQUARE);
        let mut on = loose.centre + way / libm::powf(sum.max(1e-9), 1.0 / SQUARE);
        let ahead = ((on - loose.centre).dot(axes[1]) / loose.size.y + 0.5).clamp(0.0, 1.0);
        let floor = loose.centre.z - half.z;
        on.z = floor + (on.z - floor) * lerp(1.0, loose.front, ahead);
        let slope = |axis: usize| power(sides[axis], SQUARE - 1.0).copysign(sides[axis]) / half[axis];
        let normal = (axes[0] * slope(0) + axes[1] * slope(1) + axes[2] * slope(2)).normalize_or(way);
        corner.place = corner.place.lerp(on, loose.share);
        corner.normal = corner.normal.lerp(normal, loose.share).normalize_or(normal);
    }
}

/// One pixel of a clay frame.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Dot {
    pub rgb: Vec3,
    /// Metres from the camera. The sky is at infinity.
    pub far: f32,
    pub person: Option<usize>,
}

/// Fades the edge of every loose block into the picture without people behind it.
pub(crate) fn fade(dots: &mut [Dot], behind: &[Dot], moment: &Moment, view: &View, width: usize) {
    let height = dots.len() / width.max(1);
    for (index, person) in moment.people.iter().enumerate() {
        let Some(loose) = person.loose else { continue };
        let far = (loose.centre - view.eye).dot(view.ahead);
        if far <= 0.1 {
            continue;
        }
        let reach = whole((EDGE * loose.share * view.lens / 36.0 * real(width) / far).min(MOST));
        if reach == 0 {
            continue;
        }
        let near = far - loose.size.max_element() / 2.0;
        // The colour of the block goes on past its edge, and gets weaker there.
        let own = |dot: &Dot| if dot.person == Some(index) { dot.rgb.extend(1.0) } else { glam::Vec4::ZERO };
        let own: Vec<glam::Vec4> = dots.iter().map(own).collect();
        let soft = spread_mask(&own, width, height, reach);
        for ((dot, back), soft) in dots.iter_mut().zip(behind).zip(soft) {
            let inside = dot.person == Some(index);
            // What stands in front of the block keeps its own edge.
            if soft.w <= 0.0 || (!inside && dot.far < near) {
                continue;
            }
            let under = if inside { back.rgb } else { dot.rgb };
            dot.rgb = under.lerp(soft.truncate() / soft.w, soft.w.min(1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use underpaint_camera::view;
    use underpaint_motion::Stage;
    use underpaint_schema::from_json;

    use crate::{Guide, Picture, clay};

    fn slide(time: f32) -> Picture {
        let text = r#"{ "version": 1, "id": "run", "fps": 24, "cast": [ { "id": "red", "height": 1.7, "at": [0, 0], "facing": 0,
            "actions": [ { "kind": "walk", "to": [0, 10], "pace": "run", "start": 0, "end": 3 },
            { "kind": "stunt", "stunt": "slide", "to": [0, 14], "start": 3, "end": 4.2 } ] } ],
            "shots": [ { "id": "runs", "from": 0, "seconds": 8, "of": "red", "size": "full", "lens": 28, "move": ["lead"] } ] }"#;
        let scene = from_json(text.as_bytes()).unwrap();
        let stage = Stage::new(&scene);
        let camera = view(&stage, &scene.shots[0], time, 2.0).unwrap();
        clay(&stage.at(time), &camera, 320, 160, Guide::Plain)
    }

    /// How red each pixel is, from 0 to 255.
    fn red(picture: &Picture) -> Vec<u8> {
        picture.rgb.as_chunks::<3>().0.iter().map(|[red, green, _]| red.saturating_sub(*green)).collect()
    }

    #[test]
    fn a_slide_is_a_low_wide_block_with_soft_edges() {
        let (runs, slides) = (red(&slide(2.0)), red(&slide(3.6)));
        let rows = |red: &[u8]| red.chunks(320).filter(|row| row.iter().any(|value| *value > 90)).count();
        let columns = |red: &[u8]| (0..320).filter(|x| (0..160).any(|y| red[y * 320 + x] > 90)).count();
        assert!(rows(&slides) < columns(&slides) * 3 / 2, "{} {}", rows(&slides), columns(&slides));
        assert!(rows(&runs) > columns(&runs) * 3, "{} {}", rows(&runs), columns(&runs));
        // Between the block and the floor there are many steps, and beside a solid there are few.
        let between = |red: &[u8]| red.iter().filter(|value| (15..80).contains(*value)).count();
        assert!(between(&slides) > between(&runs) * 3, "{} {}", between(&slides), between(&runs));
    }
}
