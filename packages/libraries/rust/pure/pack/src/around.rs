//! What a finished picture has to show besides people: the things of the plan in their places, and the room from its camera.

use serde::Serialize;
use underpaint_draw::Picture;
use underpaint_facts::{Frame, things};
use underpaint_motion::Stage;
use underpaint_schema::Shot;

use crate::Judged;
use crate::stand::steady;

/// A thing of the plan, which the finished picture has to show in this place.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Thing {
    /// The number of its box.
    pub number: usize,
    pub name: String,
    pub look: String,
    pub planned: Frame,
}

impl Judged {
    /// Adds what has to stand in the room at this second.
    #[must_use]
    pub fn with_things(mut self, stage: &Stage<'_>, shot: &Shot, time: f32) -> Self {
        let look = |id: &str| stage.scene().props.iter().find(|prop| prop.id == id)?.look.clone();
        let all = things(stage, shot, time).into_iter().enumerate();
        self.things = all
            .filter_map(|(at, body)| {
                Some(Thing { number: at + 1, look: look(&body.name)?, name: body.name, planned: body.frame })
            })
            .collect();
        self
    }

    /// Adds the room: whether the camera stands where the plan has it.
    #[must_use]
    pub fn with_room(mut self, stage: &Stage<'_>, shot: &Shot, times: &[f32], made: &Picture) -> Self {
        let people: Vec<Frame> = self.people.iter().filter_map(|pair| pair.found).chain(self.extra.clone()).collect();
        self.room = steady(stage, shot, times, made, &people);
        self.wrong.extend(self.room.and_then(|room| room.wrong()));
        self
    }
}
