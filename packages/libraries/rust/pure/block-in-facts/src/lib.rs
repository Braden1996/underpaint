//! What every shot really shows, measured from the scene.
//!
//! An agent that only looks at its own pictures misses that a camera stands at the wrong height or
//! that a face is turned away. Here the same things are numbers and plain words.

mod action;
mod behind;
mod body;
mod edit;
mod line;
mod seen;

pub use action::{ActionMark, ActionTrack};
pub use behind::{Behind, Lit, behind};
pub use body::{Body, Frame, bodies, things};
pub use edit::{Occurrence, Projection, frame_times, occurrences, project, project_at};
pub use line::{apart, hides};
pub use seen::{ArmOver, Seen, metres, seen, seen_of, whole};

use block_in_camera::{View, view};
use block_in_motion::Stage;
use block_in_schema::{Scene, Shot};
use serde::Serialize;

/// One shot in numbers.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ShotFacts {
    pub id: String,
    /// The clock of the finished film at the first and the last frame.
    pub film: [f32; 2],
    /// Metres above the ground, at the first and the last frame.
    pub camera_height: [f32; 2],
    /// Degrees that the camera looks up. Below 0 it looks down.
    pub camera_tilt: f32,
    /// Metres between the camera at the first and at the last frame.
    pub camera_travels: f32,
    /// Everybody and everything in the picture, from left to right.
    pub first: Vec<Seen>,
    pub last: Vec<Seen>,
}

/// The camera of a shot, in the shape of the scene's picture.
pub fn camera(stage: &Stage<'_>, shot: &Shot, time: f32) -> Option<View> {
    let [width, height] = stage.scene().picture;
    view(stage, shot, time, f32::from(width) / f32::from(height.max(1)))
}

/// Every shot that has a subject.
pub fn facts(scene: &Scene) -> Vec<ShotFacts> {
    let stage = Stage::new(scene);
    let mut film = 0.0;
    let mut found = Vec::new();
    for shot in &scene.shots {
        let start = film;
        film += shot.seconds;
        let end = shot.seconds.mul_add(0.98, shot.from);
        let (Some(a), Some(b)) = (camera(&stage, shot, shot.from), camera(&stage, shot, end)) else { continue };
        found.push(ShotFacts {
            id: shot.id.clone(),
            film: [start, film],
            camera_height: [a.eye.z, b.eye.z],
            camera_tilt: libm::asinf(a.ahead.z).to_degrees(),
            camera_travels: a.eye.distance(b.eye),
            first: seen(&stage, shot, shot.from),
            last: seen(&stage, shot, end),
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Side, Size, from_json};

    use super::facts;

    #[test]
    fn a_shot_over_a_shoulder_shows_both() {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let facts = facts(&scene);
        let denies = facts.iter().find(|shot| shot.id == "denies").unwrap();
        let names: Vec<&str> = denies.first.iter().filter(|one| one.person).map(|one| one.name.as_str()).collect();
        assert_eq!(names, ["osric", "wren"]);
    }

    #[test]
    fn a_sleeve_at_the_edge_is_somebody() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let shot = scene.shots.iter_mut().find(|shot| shot.id == "hand-over").unwrap();
        (shot.from, shot.seconds) = (6.8, 4.0);
        (shot.of, shot.over, shot.size) = ("letter".to_owned(), None, Size::MediumClose);
        (shot.side, shot.lens) = (Side::Right, 65.0);
        let facts = facts(&scene);
        let close = facts.iter().find(|shot| shot.id == "hand-over").unwrap();
        for frame in [&close.first, &close.last] {
            let names: Vec<&str> = frame.iter().filter(|one| one.person).map(|one| one.name.as_str()).collect();
            assert_eq!(names, ["osric", "wren"]);
        }
    }
}
