//! What hands do to a prop, so that it is different from then on.

use underpaint_schema::{Action, Front, Performer};

use crate::Stage;
use crate::act::Keep;
use crate::time::smooth;

/// How a prop is at one second.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State<'a> {
    /// Who holds it, and where its front points.
    pub held: Option<(&'a str, Front)>,
    /// How it looks since somebody changed it. Nothing stands here before that.
    pub look: Option<&'a str>,
}

impl<'a> Stage<'a> {
    /// What the hands have made of a prop until this second.
    pub fn state(&self, prop: &str, time: f32) -> State<'a> {
        let cast = &self.scene().cast;
        let keep = self.keeps.iter().find(|keep| keep.prop == prop && (keep.start..keep.end).contains(&time));
        let held = keep.map(|keep| (cast[keep.person].id.as_str(), keep.front_at(cast, time)));
        State { held, look: look(cast, prop, time) }
    }
}

/// One change of a prop.
struct Change<'a> {
    front: Option<Front>,
    look: Option<&'a str>,
    start: f32,
    end: f32,
}

/// The changes of one prop that have started, in order.
fn changes<'a>(person: &'a Performer, prop: &str, time: f32) -> Vec<Change<'a>> {
    let all = person.actions.iter().filter_map(|action| {
        let Action::Change { prop: name, front, look, start, end, .. } = action else { return None };
        let change = Change { front: *front, look: look.as_deref(), start: *start, end: *end };
        (name == prop && *start < time).then_some(change)
    });
    let mut all: Vec<Change<'_>> = all.collect();
    all.sort_by(|a, b| a.start.total_cmp(&b.start));
    all
}

/// How a prop looks since the last change that gave it a new look.
fn look<'a>(cast: &'a [Performer], prop: &str, time: f32) -> Option<&'a str> {
    let done = cast.iter().flat_map(|person| changes(person, prop, time));
    let done = done.filter(|one| one.end <= time).filter_map(|one| Some((one.end, one.look?)));
    done.max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, look)| look)
}

impl Keep<'_> {
    /// Where the front points, once every change that was started is done.
    pub(crate) fn front_at(&self, cast: &[Performer], time: f32) -> Front {
        let fronts = changes(&cast[self.person], self.prop, time).into_iter().filter(|one| one.start >= self.start);
        fronts.filter_map(|one| one.front).next_back().unwrap_or(self.front)
    }

    /// Degrees between the front and the way that the holder faces: 0 is away from them, and 180 is to their eyes.
    pub(crate) fn turn(&self, cast: &[Performer], time: f32) -> f32 {
        let degrees = |front: Front| if front == Front::Holder { 180.0 } else { 0.0 };
        let mut turn = degrees(self.front);
        for change in changes(&cast[self.person], self.prop, time).iter().filter(|one| one.start >= self.start) {
            let share = smooth(((time - change.start) / (change.end - change.start).max(0.05)).min(1.0));
            turn += change.front.map_or(0.0, |front| (degrees(front) - turn) * share);
        }
        turn
    }
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Action, Front, from_json};

    use crate::Stage;

    #[test]
    fn a_gift_shows_the_taker_what_the_giver_turned_away() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let given = scene
            .cast
            .iter()
            .flat_map(|person| &person.actions)
            .find_map(|action| if let Action::Give { start, .. } = action { Some(*start) } else { None });
        let given = given.unwrap();
        let front = |scene: &_, time: f32| {
            let stage = Stage::new(scene);
            let moment = stage.at(time);
            let letter = moment.props.iter().find(|prop| prop.id == "letter").unwrap().axes[1];
            let wren = moment.people.iter().find(|person| person.id == "wren").unwrap().facing;
            letter.dot(crate::forward(wren))
        };
        assert!(front(&scene, given - 0.1) > 0.8);
        // The other hand has it now, and it still points the way that Wren faces: to the eyes of Osric.
        assert!(front(&scene, given + 0.1) > 0.8);
        let turns = Action::Change {
            prop: "letter".to_owned(),
            does: "turns the letter over".to_owned(),
            front: Some(Front::Away),
            look: None,
            start: given + 0.2,
            end: given + 0.6,
        };
        scene.cast.iter_mut().find(|person| person.id == "osric").unwrap().actions.push(turns);
        assert!(front(&scene, given + 0.7) < -0.8);
    }
}
