//! Where everybody, everything and the camera are during one shot, as numbers.

use glam::Vec3;
use serde::Serialize;
use underpaint_facts::camera;
use underpaint_motion::{Figure, Part, Solid, Stage};
use underpaint_schema::Shot;

/// Moments in each second. A viewer goes evenly from one to the next.
pub const RATE: f32 = 12.0;

/// One shot. The time between two frames is the same everywhere, and the last frame is the end of the shot.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Track {
    /// Which part of the body each bone is, for each person.
    pub parts: Vec<Vec<&'static str>>,
    pub frames: Vec<Frame>,
}

/// One moment. All places are metres: east, north, up.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Frame {
    /// Where the camera is, the way it looks, its up, and its lens in millimetres: ten numbers.
    pub camera: Vec<f32>,
    /// For each person, eight numbers for each bone: from, its radius there, to, and its radius there.
    pub people: Vec<Vec<f32>>,
    /// For each prop its middle, and the ways that its width, its depth and its height point: twelve numbers.
    pub props: Vec<Vec<f32>>,
}

/// Every moment of one shot.
pub fn track(stage: &Stage<'_>, shot: &Shot) -> Track {
    let count = (shot.seconds * RATE).ceil().max(1.0);
    let steps = (0_u16..).map(f32::from).take_while(|step| *step <= count);
    let mut parts = Vec::new();
    let mut frames = Vec::new();
    for step in steps {
        let time = shot.seconds.mul_add(step / count, shot.from);
        let moment = stage.filmed(shot, time);
        let Some(view) = camera(stage, shot, time) else { break };
        parts = moment.people.iter().map(|person| person.bones.iter().map(|bone| name(bone.part)).collect()).collect();
        frames.push(Frame {
            camera: flat(&[view.eye, view.ahead, view.up]).chain([view.lens]).collect(),
            people: moment.people.iter().map(body).collect(),
            props: moment.props.iter().map(thing).collect(),
        });
    }
    Track { parts, frames }
}

fn body(person: &Figure) -> Vec<f32> {
    let bone = person.bones.iter();
    bone.flat_map(|bone| {
        flat(&[bone.from]).chain([bone.from_radius]).chain(flat(&[bone.to])).chain([bone.to_radius]).collect::<Vec<_>>()
    })
    .map(short)
    .collect()
}

fn thing(prop: &Solid) -> Vec<f32> {
    flat(&[prop.centre, prop.axes[0], prop.axes[1], prop.axes[2]]).collect()
}

fn flat(places: &[Vec3]) -> impl Iterator<Item = f32> + use<> {
    places.iter().flat_map(Vec3::to_array).map(short).collect::<Vec<_>>().into_iter()
}

/// To the millimetre. More digits make the file larger and nothing better.
fn short(number: f32) -> f32 {
    (number * 1000.0).round() / 1000.0
}

const fn name(part: Part) -> &'static str {
    match part {
        Part::Trunk => "trunk",
        Part::Neck => "neck",
        Part::Head => "head",
        Part::Nose => "nose",
        Part::Thigh => "thigh",
        Part::Shin => "shin",
        Part::Foot => "foot",
        Part::Shoulder => "shoulder",
        Part::UpperArm => "upperArm",
        Part::Forearm => "forearm",
        Part::Hand => "hand",
    }
}

#[cfg(test)]
mod tests {
    use underpaint_motion::Stage;
    use underpaint_schema::from_json;

    use super::track;

    #[test]
    fn a_track_holds_everybody_from_the_first_to_the_last_second() {
        let scene = from_json(&std::fs::read("../../examples/letter.scene.json").unwrap()).unwrap();
        let stage = Stage::new(&scene);
        let shot = &scene.shots[0];
        let track = track(&stage, shot);
        let last = track.frames.last().unwrap();
        assert_eq!((last.camera.len(), last.people.len(), last.props.len()), (10, scene.cast.len(), scene.props.len()));
        assert!(last.people.iter().zip(&track.parts).all(|(bones, parts)| bones.len() == parts.len() * 8));
        let ends = stage.at(shot.from + shot.seconds);
        assert!((ends.people[0].bones[0].from.x - last.people[0][0]).abs() < 0.01);
    }
}
