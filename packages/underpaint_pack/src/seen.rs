//! Who is in the picture, from left to right. A model that is not told adds people.

use underpaint_camera::{View, view};
use underpaint_lint::hides;
use underpaint_motion::{Figure, Moment, Stage, turn_between};
use underpaint_schema::Shot;

/// One person in the picture.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Seen {
    pub name: String,
    /// From -1 at the left edge to 1 at the right.
    across: f32,
    /// Metres from the camera.
    far: f32,
    /// How the camera sees the face: 0 from the front, 180 from behind. Above 0 it sees their left.
    turned: f32,
}

/// The people in one shot, as a share of its length from 0 to 1.
pub(crate) fn seen(stage: &Stage<'_>, shot: &Shot, share: f32) -> Vec<Seen> {
    let [width, height] = stage.scene().picture;
    let time = shot.seconds.mul_add(share, shot.from);
    let moment = stage.at(time);
    let Some(camera) = view(stage, shot, time, f32::from(width) / f32::from(height.max(1))) else {
        return Vec::new();
    };
    let mut found: Vec<Seen> = moment.people.iter().filter_map(|person| one(&moment, &camera, person)).collect();
    found.sort_by(|a, b| a.across.total_cmp(&b.across));
    found
}

fn one(moment: &Moment, camera: &View, person: &Figure) -> Option<Seen> {
    let marks = &person.marks;
    let places = [marks.eyes, marks.shoulders, marks.chest, marks.waist, person.hands[0], person.hands[1]];
    let inside = places.iter().find(|place| {
        let at = camera.project(**place);
        at.z > 0.1 && at.x.abs() < 1.0 && at.y.abs() < 1.0 && hides(moment, &person.id, camera.eye, **place).is_none()
    })?;
    let at = camera.project(*inside);
    let to_camera = underpaint_motion::bearing_of((camera.eye - person.place).truncate());
    Some(Seen { name: person.id.clone(), across: at.x, far: at.z, turned: turn_between(person.gaze, to_camera) })
}

impl Seen {
    pub(crate) fn words(&self) -> String {
        let place = match self.across {
            across if across < -0.55 => "at the left edge",
            across if across < -0.2 => "left of the middle",
            across if across <= 0.2 => "in the middle",
            across if across <= 0.55 => "right of the middle",
            _ => "at the right edge",
        };
        let way = match self.turned.abs() {
            turned if turned < 25.0 => "facing the camera",
            turned if turned < 70.0 => "seen half from the front",
            turned if turned < 110.0 => "seen from the side",
            turned if turned < 155.0 => "seen half from behind",
            _ => "seen from behind",
        };
        format!("{place}, about {} from the camera, {way}", metres(self.far))
    }

    /// Whether a viewer would describe both in the same words.
    pub(crate) fn like(&self, other: &Self) -> bool {
        self.name == other.name && self.words() == other.words()
    }
}

/// A distance as a person would say it.
pub(crate) fn metres(far: f32) -> String {
    if far < 0.95 {
        "less than a metre".to_owned()
    } else if far < 1.5 {
        "1 metre".to_owned()
    } else {
        format!("{far:.0} metres")
    }
}
