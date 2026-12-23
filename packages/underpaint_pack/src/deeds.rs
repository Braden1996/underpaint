//! What people do during a shot, second by second.

use std::collections::BTreeSet;

use glam::Vec2;
use underpaint_facts::metres;
use underpaint_motion::Stage;
use underpaint_schema::{Action, Ground, Hand, Pace, Performer, Pose, Scene, Shot, Spot};

use crate::words::{clock, named, plain, subject, visible};

/// One shot on the clock of the finished film.
struct Slate<'a> {
    stage: &'a Stage<'a>,
    shot: &'a Shot,
    /// The second of the film at which the shot starts.
    start: f32,
}

/// A sentence for everything that is done in the picture, in the order in which it happens.
pub(crate) fn deeds(stage: &Stage<'_>, shot: &Shot, start: f32) -> Vec<String> {
    let slate = Slate { stage, shot, start };
    // A model that reads about somebody outside the picture puts them in it.
    let shown: BTreeSet<String> = [0.02, 0.25, 0.5, 0.75, 0.98]
        .iter()
        .flat_map(|share| visible(stage, shot, *share))
        .map(|one| one.name)
        .collect();
    let mut deeds: Vec<(f32, String)> = Vec::new();
    for held in stage.held().filter(|held| shown.contains(held.who) && slate.runs(held.start, held.end - 0.05)) {
        let since = held.start.max(shot.from);
        let when =
            if held.start > shot.from { format!("After {} seconds ", slate.clock(since)) } else { String::new() };
        let (who, what) = (named(held.who), plain(held.prop));
        deeds.push((since, format!("{when}{who} holds the {what} in the {} hand.", side(held.hand))));
    }
    for person in &stage.scene().cast {
        let seen = shown.contains(&person.id);
        let mut from = person.at;
        for action in &person.actions {
            let deed = if seen { slate.deed(person, action, from) } else { slate.voice(person, action) };
            deeds.extend(deed);
            if let Action::Walk { to, .. } = action {
                from = *to;
            }
        }
    }
    deeds.sort_by(|a, b| a.0.total_cmp(&b.0));
    deeds.into_iter().map(|(_, words)| words).collect()
}

impl Slate<'_> {
    fn end(&self) -> f32 {
        self.shot.from + self.shot.seconds
    }

    /// A second of the scene as a second of the film, no earlier and no later than the shot.
    fn clock(&self, time: f32) -> String {
        clock(time.clamp(self.shot.from, self.end()) - self.shot.from + self.start)
    }

    fn within(&self, time: f32) -> bool {
        (self.shot.from..self.end()).contains(&time)
    }

    fn runs(&self, start: f32, end: f32) -> bool {
        start < self.end() && end > self.shot.from
    }

    /// Somebody who is heard and not seen.
    fn voice(&self, person: &Performer, action: &Action) -> Option<(f32, String)> {
        let Action::Say { line, start, end } = action else { return None };
        let (name, first, last) = (named(&person.id), self.clock(*start), self.clock(*end));
        let words = format!("From {first} to {last} seconds {name}, outside the picture, says: \"{line}\"");
        self.runs(*start, *end).then_some((*start, words))
    }

    fn deed(&self, person: &Performer, action: &Action, from: Ground) -> Option<(f32, String)> {
        let scene = self.stage.scene();
        let name = named(&person.id);
        let (start, end, words) = match action {
            Action::Walk { to, pace, start, end } => {
                let far = Vec2::from(*to).distance(Vec2::from(from));
                let share = (end.min(self.end()) - start.max(self.shot.from)) / (end - start).max(1e-3);
                (start, Some(end), format!("{name} {} {}", goes(*pace), metres(far * share)))
            }
            Action::Reach { at, spot, hand, start, end } => {
                let on = spot_of(scene, at, *spot);
                (start, Some(end), format!("{name}'s {} hand rests on {on}", side(*hand)))
            }
            Action::Open { prop, start, end, .. } => {
                (start, Some(end), format!("{name} swings the {} open by hand", plain(prop)))
            }
            Action::Say { line, start, end } => (start, Some(end), format!("{name} says: \"{line}\"")),
            Action::Look { at, start } => (start, None, format!("{name} turns to look at {}", subject(scene, at))),
            Action::Turn { start, .. } => (start, None, format!("{name} turns round")),
            Action::Give { prop, to, start, .. } => {
                (start, None, format!("{name} puts the {} into the hand of {}, and lets go", plain(prop), named(to)))
            }
            Action::Strike { at, spot, hand, start } => {
                let with = self.weapon(person, *hand, *start);
                (start, None, format!("{name} hits {} with {with}, and the blow lands", spot_of(scene, at, *spot)))
            }
            Action::Pose { pose, on, start, .. } => {
                let on = on.as_ref().map_or_else(String::new, |prop| format!(" on the {}", plain(prop)));
                (start, None, format!("{name} {}{on}", poses(*pose)))
            }
            Action::Hold { .. } => return None,
        };
        let stop = if words.ends_with('"') { "" } else { "." };
        match end {
            Some(end) if self.runs(*start, *end) => {
                let (first, last) = (self.clock(*start), self.clock(*end));
                Some((*start, format!("From {first} to {last} seconds {words}{stop}")))
            }
            None if self.within(*start) => Some((*start, format!("At {} seconds {words}{stop}", self.clock(*start)))),
            Some(_) | None => None,
        }
    }

    /// What a blow is struck with.
    fn weapon(&self, person: &Performer, with: Hand, time: f32) -> String {
        let held = self
            .stage
            .held()
            .find(|held| held.who == person.id && held.hand == with && (held.start..held.end).contains(&time));
        held.map_or_else(|| format!("the {} hand", side(with)), |held| format!("the {}", plain(held.prop)))
    }
}

const fn side(hand: Hand) -> &'static str {
    match hand {
        Hand::Left => "left",
        Hand::Right => "right",
    }
}

fn spot_of(scene: &Scene, at: &str, spot: Spot) -> String {
    if !scene.cast.iter().any(|person| person.id == at) {
        return format!("the {}", plain(at));
    }
    let spot = match spot {
        Spot::Head => "head",
        Spot::Shoulder => "shoulder",
        Spot::Chest => "chest",
        Spot::Waist => "waist",
        Spot::Hand => "hand",
    };
    format!("the {spot} of {}", named(at))
}

const fn poses(pose: Pose) -> &'static str {
    match pose {
        Pose::Bow => "bows",
        Pose::Crouch => "crouches down",
        Pose::Kneel => "goes down on both knees",
        Pose::Sit => "sits down",
        Pose::Lie => "falls and lies on their back",
    }
}

const fn goes(pace: Pace) -> &'static str {
    match pace {
        Pace::Stroll => "strolls",
        Pace::Walk => "walks",
        Pace::Run => "runs",
    }
}

#[cfg(test)]
mod tests {
    use underpaint_motion::Stage;
    use underpaint_schema::from_json;

    use super::deeds;

    #[test]
    fn a_letter_that_was_given_is_in_the_other_hand() {
        let scene = from_json(&std::fs::read("../../examples/letter.scene.json").unwrap()).unwrap();
        let stage = Stage::new(&scene);
        let told = |id: &str| {
            let shot = scene.shots.iter().find(|shot| shot.id == id).unwrap();
            deeds(&stage, shot, shot.from).join(" ")
        };
        assert!(told("brother").contains("Wren holds the letter"), "{}", told("brother"));
        assert!(told("denies").contains("Osric holds the letter"), "{}", told("denies"));
        assert!(!told("denies").contains("Wren holds"), "{}", told("denies"));
        // Osric is not in the first picture, so nothing is said about him.
        assert!(!told("enters").contains("Osric turns"), "{}", told("enters"));
        assert!(told("blow").contains("hits the head of Osric with the right hand"), "{}", told("blow"));
    }
}
