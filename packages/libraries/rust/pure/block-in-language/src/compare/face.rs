//! Compare the same person's face even when a group gives way to a single.
use block_in_facts::{Occurrence, project};
use block_in_motion::Stage;
use serde::Serialize;

use crate::observations::round;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Reading {
    shot: String,
    subject: String,
    scene_seconds: [f32; 2],
    pub samples: usize,
    pub clear_samples: usize,
    pub head_height_share: f32,
}

impl Reading {
    pub(super) const fn clear(&self) -> bool {
        self.samples > 0 && self.clear_samples == self.samples
    }
}

pub(super) fn measure(stage: &Stage<'_>, visit: Occurrence, range: [f32; 2], who: &str) -> Option<Reading> {
    let shot = &stage.scene().shots[visit.index];
    let samples = project(stage, visit, range, |_| false)?;
    let mut clear_samples = 0;
    let mut height = 0.0;
    for point in &samples {
        if point.seen.iter().any(|s| s.name == who && s.shows_face(1.0)) {
            clear_samples += 1;
        }
        // Apparent scale, independent of occlusion. A prone body's height is a poor proxy.
        let moment = stage.filmed(shot, point.scene_time);
        let body = moment.people.iter().find(|person| person.id == who)?;
        let depth = point.camera.project(body.marks.eyes).z;
        if depth > 0.1 {
            let metres = body.marks.crown.distance(body.marks.chin);
            height += metres * point.camera.lens * point.camera.aspect * point.weight / (36.0 * depth);
        }
    }
    Some(Reading {
        shot: shot.id.clone(),
        subject: who.to_owned(),
        scene_seconds: range.map(round),
        samples: samples.len(),
        clear_samples,
        head_height_share: round(height / (range[1] - range[0])),
    })
}
