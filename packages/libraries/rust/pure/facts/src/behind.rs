//! What stands behind the people of a shot, and from where the light comes.
//!
//! A video model films every shot anew. Without this it gives the second one a different wall.

use glam::Vec3;
use underpaint_camera::View;
use underpaint_motion::{Moment, Solid, Stage};
use underpaint_schema::Shot;

use crate::seen::part;
use crate::{camera, hides};

/// Lines of sight across and up the picture.
const ACROSS: u8 = 15;
const UP: u8 = 5;
/// Metres that a line of sight goes.
const FAR: f32 = 80.0;
/// Something behind the people is named when it takes this share of the picture's height.
const TINY: f32 = 0.03;

/// The setting of one moment of a shot, with the people taken out of it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Behind {
    /// What fills the left, the middle and the right of the background. Nothing is the open sky or the ground.
    pub thirds: [Option<String>; 3],
    /// Everything that fills it, with its share of the picture, the largest first.
    pub surfaces: Vec<(String, f32)>,
    /// Smaller things in the picture, with their place across it, from -1 to 1, from left to right. A person may
    /// stand in front of one.
    pub things: Vec<(String, f32)>,
    /// The lamps and fires, the strongest at the subject first.
    pub lights: Vec<Lit>,
}

/// One light, as the camera sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct Lit {
    pub name: String,
    /// Metres to the right of the subject and away from the camera.
    pub right: f32,
    pub ahead: f32,
    pub shown: bool,
}

/// What is behind the people at one second of the scene.
pub fn behind(stage: &Stage<'_>, shot: &Shot, time: f32) -> Behind {
    let Some(camera) = camera(stage, shot, time) else { return Behind::default() };
    let mut moment = stage.filmed(shot, time);
    let subject = moment.people.iter().find(|person| person.id == shot.of).map(|person| person.marks.chest);
    let subject = subject.or_else(|| moment.props.iter().find(|prop| prop.id == shot.of).map(|prop| prop.centre));
    moment.people.clear();
    moment.props.retain(|prop| !prop.away && stage.state(&prop.id, time).held.is_none());

    let mut hits: Vec<(u8, &str)> = Vec::new();
    for column in 0..ACROSS {
        for row in 0..UP {
            let across = (f32::from(column) + 0.5) / f32::from(ACROSS) * 2.0 - 1.0;
            let up = (f32::from(row) + 0.5) / f32::from(UP) * 2.0 - 1.0;
            if let Some(prop) = hit(&moment, &camera, across, up) {
                // A part of something stands for the whole of it.
                let whole = prop.root.as_deref().filter(|_| part(stage, prop));
                hits.push((column * 3 / ACROSS, whole.unwrap_or(&prop.id)));
            }
        }
    }
    let count = |third: Option<u8>| {
        let mut all: Vec<(&str, u16)> = Vec::new();
        for (_, name) in hits.iter().filter(|(place, _)| third.is_none_or(|third| third == *place)) {
            match all.iter_mut().find(|(one, _)| one == name) {
                Some((_, count)) => *count += 1,
                None => all.push((name, 1)),
            }
        }
        all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        all
    };
    let whole = u16::from(ACROSS) * u16::from(UP);
    let most = |third: u8| {
        let (name, lines) = count(Some(third)).into_iter().next()?;
        (lines * 9 > whole).then(|| name.to_owned())
    };
    let surfaces = count(None).into_iter().map(|(name, lines)| (name.to_owned(), f32::from(lines) / f32::from(whole)));
    let mut things: Vec<(String, f32)> = moment
        .props
        .iter()
        .filter(|prop| !part(stage, prop))
        .filter_map(|prop| Some((prop.id.clone(), place(&moment, &camera, prop)?)))
        .collect();
    things.sort_by(|a, b| a.1.total_cmp(&b.1));
    let lights = subject.map_or_else(Vec::new, |subject| lights(stage, &moment, &camera, subject));
    Behind { thirds: [most(0), most(1), most(2)], surfaces: surfaces.collect(), things, lights }
}

/// The first prop on a line of sight.
fn hit<'a>(moment: &'a Moment, camera: &View, across: f32, up: f32) -> Option<&'a Solid> {
    let way = camera.ray(across, up) * FAR;
    let far = |prop: &&Solid| meets(prop, camera.eye, way);
    moment
        .props
        .iter()
        .filter(|prop| !prop.open())
        .filter_map(|prop| Some((prop, far(&prop)?)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|one| one.0)
}

/// The share of the way at which a line goes into a prop.
fn meets(prop: &Solid, from: Vec3, way: Vec3) -> Option<f32> {
    let (start, step) = (prop.local(from), Vec3::from(prop.axes.map(|axis| way.dot(axis))));
    let half = prop.size / 2.0;
    let (mut first, mut last) = (0.0_f32, 1.0_f32);
    for axis in 0..3 {
        if step[axis].abs() < 1e-6 {
            if start[axis].abs() > half[axis] {
                return None;
            }
            continue;
        }
        let (a, b) = ((-half[axis] - start[axis]) / step[axis], (half[axis] - start[axis]) / step[axis]);
        first = first.max(a.min(b));
        last = last.min(a.max(b));
    }
    (first < last).then_some(first)
}

/// Where a thing stands across the picture, if enough of it is in there and no other prop hides it.
fn place(moment: &Moment, camera: &View, prop: &Solid) -> Option<f32> {
    let half = prop.size / 2.0;
    let ends = [-0.8_f32, 0.8];
    let corners = ends.iter().flat_map(|x| ends.iter().map(move |z| (*x, *z)));
    let corners = corners.map(|(x, z)| prop.centre + prop.axes[0] * (x * half.x) + prop.axes[2] * (z * half.z));
    let shown: Vec<Vec3> = corners
        .chain([prop.centre + prop.axes[2] * half.z])
        .filter(|at| hides(moment, &prop.id, camera.eye, *at).is_none())
        .map(|at| camera.project(at))
        .filter(|at| at.z > 0.1 && at.x.abs() < 0.97 && at.y.abs() < 0.97)
        .collect();
    let tall = prop.size.z.max(prop.size.x) / shown.first()?.z;
    let count = f32::from(u8::try_from(shown.len()).unwrap_or(u8::MAX));
    (tall > TINY && shown.len() > 1).then(|| shown.iter().map(|at| at.x).sum::<f32>() / count)
}

fn lights(stage: &Stage<'_>, moment: &Moment, camera: &View, subject: Vec3) -> Vec<Lit> {
    let mut found: Vec<(f32, Lit)> = Vec::new();
    for prop in &stage.scene().props {
        let Some(glow) = &prop.glow else { continue };
        let Some(solid) = moment.props.iter().find(|solid| solid.id == prop.id) else { continue };
        let away = solid.centre - subject;
        if glow.reach * solid.shine <= 0.0 {
            continue;
        }
        let shown = place(moment, camera, solid).is_some();
        let flat = camera.ahead.with_z(0.0).normalize_or(camera.ahead);
        let lit = Lit { name: prop.id.clone(), right: away.dot(camera.right), ahead: away.dot(flat), shown };
        found.push((glow.reach * solid.shine / away.length().max(0.3), lit));
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    // A lamp that gives the subject almost nothing is not where the light comes from.
    let strong = found.first().map_or(0.0, |one| one.0);
    found.into_iter().filter(|(power, _)| *power > 0.15 && *power > strong * 0.4).map(|(_, lit)| lit).collect()
}

#[cfg(test)]
mod tests {
    use underpaint_motion::Stage;
    use underpaint_schema::from_json;

    use super::behind;

    #[test]
    fn a_wall_is_behind_and_the_fire_gives_the_light() {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let stage = Stage::new(&scene);
        let shot = scene.shots.iter().find(|shot| shot.id == "denies").unwrap();
        let behind = behind(&stage, shot, shot.from + 0.5);
        let walls = behind.thirds.iter().flatten().all(|name| scene.props.iter().any(|prop| prop.id == *name));
        assert!(walls && behind.thirds.iter().any(Option::is_some), "{behind:?}");
        assert!(!behind.lights.is_empty(), "{behind:?}");
        let share: f32 = behind.surfaces.iter().map(|one| one.1).sum();
        assert!(share > 0.5 && share <= 1.001, "{behind:?}");
    }
}
