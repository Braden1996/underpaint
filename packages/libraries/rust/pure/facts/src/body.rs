//! Where each person is in the picture, as a rectangle: what a program that finds people in a photo would draw round them.

use glam::{Vec2, Vec3};
use serde::Serialize;
use underpaint_camera::View;
use underpaint_motion::{Moment, Stage, lerp};
use underpaint_schema::Shot;

use crate::{camera, hides};

/// A rectangle in the picture. Every side is a share of its width or height, from the left and from the top.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Frame {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

/// Somebody, or a thing that moves by itself, in the picture.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Body {
    pub name: String,
    pub person: bool,
    /// Round what can be seen, and never larger than the picture.
    pub frame: Frame,
    /// How much of the body can be seen, from 0 to 1.
    pub shown: f32,
    /// Whether somebody stands, walks or runs. A program that finds a body cannot tell a deep crouch from a shorter person.
    pub upright: bool,
}

/// The least share of their own height at which somebody counts as upright.
const UPRIGHT: f32 = 0.8;

impl Frame {
    pub fn tall(&self) -> f32 {
        self.bottom - self.top
    }

    pub fn wide(&self) -> f32 {
        self.right - self.left
    }

    /// The middle, from the left and from the top.
    pub const fn middle(&self) -> [f32; 2] {
        [self.left.midpoint(self.right), self.top.midpoint(self.bottom)]
    }

    pub fn area(&self) -> f32 {
        self.wide().max(0.0) * self.tall().max(0.0)
    }

    /// The part that lies in both.
    #[must_use]
    pub const fn shared(&self, other: &Self) -> Self {
        Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        }
    }

    /// How much of this one lies in the other, from 0 to 1.
    pub fn within(&self, other: &Self) -> f32 {
        self.shared(other).area() / self.area().max(1e-6)
    }
}

/// Everybody in the picture at one second of the scene, and every animal or machine that the scene lets move by itself.
pub fn bodies(stage: &Stage<'_>, shot: &Shot, time: f32) -> Vec<Body> {
    let Some(camera) = camera(stage, shot, time) else { return Vec::new() };
    let moment = stage.filmed(shot, time);
    let people = moment.people.iter().map(|person| {
        let places = person.bones.iter().flat_map(|bone| {
            [0.0, 0.5, 1.0].into_iter().flat_map(move |share| {
                let (at, thick) = (bone.from.lerp(bone.to, share), lerp(bone.from_radius, bone.to_radius, share));
                let (right, up) = (camera.right * thick, camera.up * thick);
                [at, at + right, at - right, at + up, at - up]
            })
        });
        let upright = person.marks.crown.z - person.marks.feet.z > UPRIGHT * person.height;
        (person.id.as_str(), true, upright, places.collect::<Vec<_>>())
    });
    let scene = stage.scene();
    let alive = |id: &str| scene.props.iter().any(|one| one.id == id && (one.does.is_some() || one.guide.is_some()));
    let things = moment.props.iter().filter(|prop| !prop.away && alive(&prop.id)).map(|prop| {
        let sides = [-0.5_f32, 0.0, 0.5];
        let places = sides.into_iter().flat_map(|x| sides.map(|y| [x, y])).flat_map(|[x, y]| {
            sides.map(|z| {
                let away = Vec3::new(x, y, z) * prop.size;
                prop.centre + prop.axes[0] * away.x + prop.axes[1] * away.y + prop.axes[2] * away.z
            })
        });
        (prop.id.as_str(), false, false, places.collect::<Vec<_>>())
    });
    people
        .chain(things)
        .filter_map(|(name, person, upright, places)| {
            let (frame, shown) = round(&moment, &camera, name, &places)?;
            Some(Body { name: name.to_owned(), person, frame, shown, upright })
        })
        .collect()
}

/// The rectangle round the places that nothing hides, and their share of all.
fn round(moment: &Moment, camera: &View, name: &str, places: &[Vec3]) -> Option<(Frame, f32)> {
    let (mut low, mut high, mut inside) = (Vec2::MAX, Vec2::MIN, 0_u16);
    for place in places {
        let at = camera.project(*place);
        if at.z <= 0.1 || hides(moment, name, camera.eye, *place).is_some() {
            continue;
        }
        // What lies outside still says that the body goes on to the edge.
        (low, high) = (low.min(at.truncate()), high.max(at.truncate()));
        inside += u16::from(at.x.abs() < 1.0 && at.y.abs() < 1.0);
    }
    if inside == 0 {
        return None;
    }
    let share = |value: f32| value.clamp(-1.0, 1.0).midpoint(1.0);
    let frame = Frame { left: share(low.x), top: share(-high.y), right: share(high.x), bottom: share(-low.y) };
    Some((frame, f32::from(inside) / f32::from(u16::try_from(places.len()).unwrap_or(u16::MAX))))
}

#[cfg(test)]
mod tests {
    use underpaint_motion::Stage;
    use underpaint_schema::from_json;

    use super::bodies;

    #[test]
    fn a_body_is_where_the_facts_say_and_keeps_to_the_picture() {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let stage = Stage::new(&scene);
        let shot = scene.shots.iter().find(|shot| shot.id == "denies").unwrap();
        let found = bodies(&stage, shot, shot.from);
        let middle = |name: &str| found.iter().find(|one| one.name == name).unwrap().frame.middle()[0];
        assert!(middle("osric") < middle("wren"), "{found:?}");
        for one in &found {
            let frame = one.frame;
            assert!(frame.left >= 0.0 && frame.top >= 0.0 && frame.right <= 1.0 && frame.bottom <= 1.0, "{one:?}");
            assert!(frame.area() > 0.0 && one.shown <= 1.0, "{one:?}");
        }
    }
}
