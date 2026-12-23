//! The overhead plan: walls, walks and cameras, with north at the top.

use glam::Vec2;
use underpaint_camera::view;
use underpaint_motion::{Stage, forward, right_of};
use underpaint_schema::Prop;

use crate::ink::{INK, MARK, Page, SOFT};
use crate::num::{real, whole};
use crate::picture::{DrawError, Picture};

const LONG: f32 = 1500.0;
const EDGE: f32 = 90.0;

/// Where a place on the ground falls on the page.
struct Map {
    low: Vec2,
    scale: f32,
    tall: f32,
}

impl Map {
    fn at(&self, place: Vec2) -> Vec2 {
        let from = (place - self.low) * self.scale;
        Vec2::new(EDGE + from.x, self.tall - EDGE - from.y)
    }
}

/// The four corners of a prop on the ground.
fn outline(prop: &Prop) -> [Vec2; 4] {
    let across = right_of(prop.facing).truncate() * (prop.size[0] / 2.0);
    let along = forward(prop.facing).truncate() * (prop.size[1] / 2.0);
    let middle = Vec2::from(prop.at);
    [middle - across - along, middle + across - along, middle + across + along, middle - across + along]
}

/// Draws the plan. `aspect` is that of the film, so that the cameras show what they really see.
pub fn plan(stage: &Stage<'_>, aspect: f32) -> Result<Picture, DrawError> {
    let scene = stage.scene();
    let cameras: Vec<_> = scene
        .shots
        .iter()
        .map(|shot| [0.0, 1.0].map(|share| view(stage, shot, shot.seconds.mul_add(share, shot.from), aspect)))
        .collect();
    let mut places: Vec<Vec2> = cameras.iter().flatten().flatten().map(|camera| camera.eye.truncate()).collect();
    for prop in &scene.props {
        places.extend(outline(prop));
    }
    let walks: Vec<(&str, Vec<Vec2>)> = scene
        .cast
        .iter()
        .map(|person| {
            let steps = whole(stage.end() * 5.0) + 1;
            let way = (0..=steps).filter_map(|step| stage.place(&person.id, real(step) / 5.0)).collect();
            (person.id.as_str(), way)
        })
        .collect();
    places.extend(walks.iter().flat_map(|(_, way)| way.iter().copied()));
    let low = places.iter().copied().reduce(Vec2::min).unwrap_or(Vec2::ZERO) - Vec2::ONE;
    let high = places.iter().copied().reduce(Vec2::max).unwrap_or(Vec2::ONE) + Vec2::ONE;
    let scale = (LONG - 2.0 * EDGE) / (high - low).max_element();
    let size = (high - low) * scale + Vec2::splat(2.0 * EDGE);
    let size = size.max(Vec2::new(760.0, 0.0));
    let map = Map { low, scale, tall: size.y };
    let mut page = Page::new(whole(size.x), whole(size.y))?;

    // A ceiling would hide everything.
    for prop in scene.props.iter().filter(|prop| prop.lift < 2.0) {
        let half = Vec2::new(prop.size[0], prop.size[1]) / 2.0;
        page.shape(&outline(prop).map(|place| map.at(place)), SOFT, 0.45);
        // A small thing is mostly in somebody's hand, and its name would hide theirs.
        if half.max_element() > 0.4 {
            let below = Vec2::new(0.0, half.y * scale + 16.0);
            page.label(&prop.id, map.at(prop.at.into()) - below, 17.0, SOFT);
        }
    }
    for (index, pair) in cameras.iter().enumerate() {
        let [Some(first), Some(last)] = pair else { continue };
        let eye = map.at(first.eye.truncate());
        let end = map.at(last.eye.truncate());
        let sides = [-1.0, 1.0].map(|across| {
            let ray = first.ray(across, 0.0).truncate().normalize_or(Vec2::Y);
            eye + Vec2::new(ray.x, -ray.y) * 120.0
        });
        page.shape(&[eye, sides[0], sides[1]], MARK, 0.13);
        if eye.distance(end) > 6.0 {
            page.line(&[eye, end], MARK, 2.5, None);
            page.dot(end, 5.0, MARK);
        }
        page.dot(eye, 15.0, MARK);
        page.label(&(index + 1).to_string(), eye, 19.0, crate::ink::PAPER);
    }
    for (index, (name, way)) in walks.iter().enumerate() {
        let line: Vec<Vec2> = way.iter().map(|place| map.at(*place)).collect();
        page.line(&line, INK, 2.5, Some(7.0));
        let Some((start, facing)) = line.first().zip(scene.cast.get(index).map(|person| person.facing)) else {
            continue;
        };
        for at in [line.first(), line.last()].into_iter().flatten() {
            page.dot(*at, 9.0, INK);
        }
        let ahead = forward(facing).truncate() * Vec2::new(1.0, -1.0);
        let right = right_of(facing).truncate() * Vec2::new(1.0, -1.0);
        page.shape(&[*start + ahead * 22.0, *start + right * 8.0, *start - right * 8.0], INK, 1.0);
        page.write(name, *start + Vec2::new(18.0, 6.0), 20.0, INK);
    }
    let foot = size.y - 34.0;
    page.line(&[Vec2::new(EDGE, foot), Vec2::new(EDGE + scale, foot)], INK, 3.0, None);
    page.write("1 metre, north is up", Vec2::new(EDGE + scale + 14.0, foot + 6.0), 18.0, INK);
    Ok(page.finish())
}
