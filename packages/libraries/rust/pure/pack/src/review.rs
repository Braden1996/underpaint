//! A finished film beside its plan: what a machine can measure, and what somebody has to look at.

use serde::Serialize;
use underpaint_motion::Stage;
use underpaint_schema::{Expect, Scene, Shot, Way};

use crate::deeds::deeds;
use crate::fit::{Judged, Wrong};
use crate::words::{clock, named, people, plain, sentence, visible};

/// How far a cut may be from its place, in seconds. A viewer does not notice three frames.
const LATE: f32 = 0.13;
/// A cut this far away is another cut.
const LOST: f32 = 0.6;

/// One planned cut in the finished film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Cut {
    pub planned: f32,
    /// Where it was found. Nothing stands here when the film goes on without a cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<f32>,
    pub good: bool,
}

/// What must be seen in one shot. Each line is true or false of the finished film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Questions {
    pub shot: String,
    /// The first and the last second in the finished film.
    pub film: [f32; 2],
    pub lines: Vec<String>,
}

/// One frame of a take beside its plan.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Look {
    /// The number under which it stands on the sheets.
    pub number: usize,
    pub shot: String,
    pub film: f32,
    /// Why this moment, in the words of the plan.
    pub why: String,
    #[serde(flatten)]
    pub judged: Judged,
}

/// Everything about one take.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Review {
    pub planned_seconds: f32,
    pub seconds: f32,
    pub cuts: Vec<Cut>,
    /// Cuts that nobody planned.
    pub extra: Vec<f32>,
    /// The film has another shape than its plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<Wrong>,
    /// The frames in which people were measured. It is empty when no program was there to find them.
    pub looks: Vec<Look>,
    pub questions: Vec<Questions>,
}

/// The frames at which the picture changes at once. `changes` holds, for each frame, how much it
/// differs from the one before, from 0 to 1.
pub fn cuts(changes: &[f32]) -> Vec<usize> {
    let mut found = Vec::new();
    for (index, change) in changes.iter().enumerate() {
        let near = |reach: usize| {
            let mut near = changes[index.saturating_sub(reach)..(index + reach + 1).min(changes.len())].to_vec();
            near.sort_by(f32::total_cmp);
            near
        };
        let (calm, close) = (near(6), near(3));
        let usual = calm.get(calm.len() / 2).copied().unwrap_or(0.0);
        // The most that any other frame near it changes, if this one changes the most.
        let next = close.iter().rev().nth(1).copied().unwrap_or(0.0);
        // A fast move changes many frames in a row. A cut changes one.
        if *change > 0.035 && *change > 4.0 * usual && *change > 1.6 * next {
            found.push(index);
        }
    }
    found
}

/// Puts what was measured in a take beside the plan. `found` holds the second of each cut.
pub fn review(scene: &Scene, seconds: f32, found: &[f32]) -> Review {
    let stage = Stage::new(scene);
    let mut start = 0.0;
    let mut left = found.to_vec();
    let mut cuts = Vec::new();
    let mut questions = Vec::new();
    for (index, shot) in scene.shots.iter().enumerate() {
        if index > 0 {
            let away = |time: &f32| (time - start).abs();
            let near = left.iter().copied().enumerate().min_by(|a, b| away(&a.1).total_cmp(&away(&b.1)));
            let near = near.filter(|(_, time)| away(time) < LOST);
            if let Some((place, _)) = near {
                left.remove(place);
            }
            let found = near.map(|(_, time)| time);
            cuts.push(Cut { planned: start, found, good: found.is_some_and(|time| away(&time) <= LATE) });
        }
        questions.push(Questions {
            shot: shot.id.clone(),
            film: [start, start + shot.seconds],
            lines: lines(&stage, shot, start),
        });
        start += shot.seconds;
    }
    Review { planned_seconds: start, seconds, cuts, extra: left, shape: None, looks: Vec::new(), questions }
}

impl Review {
    /// Whether everything that a machine can measure is right.
    pub fn good(&self) -> bool {
        let cut = self.cuts.iter().all(|cut| cut.good) && self.extra.is_empty();
        let people = self.shape.is_none() && self.looks.iter().all(|look| look.judged.wrong.is_empty());
        cut && people && self.seconds > self.planned_seconds - 0.3
    }
}

fn lines(stage: &Stage<'_>, shot: &Shot, start: f32) -> Vec<String> {
    let scene = stage.scene();
    let asked = scene.expect.iter().filter(|expect| expect.shot() == Some(shot.id.as_str()));
    let mut lines: Vec<String> = asked.filter_map(|expect| expected(scene, expect)).collect();
    let (first, last) = (visible(stage, shot, 0.05), visible(stage, shot, 0.95));
    lines.push(format!("At the start, from left to right: {}.", people(stage.scene(), &first)));
    if first.len() != last.len() || !first.iter().zip(&last).all(|(a, b)| a.like(b)) {
        lines.push(format!("At the end: {}.", people(stage.scene(), &last)));
    }
    lines.extend(deeds(stage, shot).iter().map(|deed| deed.timed(shot, start)));
    let events = shot.events.iter().filter(|event| (shot.from..shot.from + shot.seconds).contains(&event.time));
    lines.extend(
        events.map(|event| format!("At {} seconds: {}", clock(event.time - shot.from + start), sentence(&event.what))),
    );
    lines.push("Nobody else is there, and everybody has the same face and clothes as in the other shots.".to_owned());
    lines
}

/// An expectation as a sentence. The height of a camera cannot be seen in a finished film.
fn expected(scene: &Scene, expect: &Expect) -> Option<String> {
    let name =
        |id: &str| if scene.cast.iter().any(|one| one.id == id) { named(id) } else { format!("the {}", plain(id)) };
    let line = match expect {
        Expect::Sees { what, .. } => format!("{} can be seen.", name(what)),
        Expect::Hides { what, .. } => format!("{} cannot be seen.", name(what)),
        Expect::ShowsFace { who, .. } => format!("The face of {} can be seen, and not only a profile.", name(who)),
        Expect::Reads { what, .. } => format!("The front of {} is turned to the viewer and can be read.", name(what)),
        Expect::LeftOf { what, of, .. } => format!("{} is left of {}.", name(what), name(of)),
        Expect::Fills { what, least, most, .. } => {
            format!("{} takes {:.0} to {:.0}% of the height of the picture.", name(what), least * 100.0, most * 100.0)
        }
        Expect::Goes { what, way, .. } => {
            let way = match way {
                Way::Left => "to the left",
                Way::Right => "to the right",
                Way::Nearer => "towards the camera",
                Way::Farther => "away from the camera",
            };
            format!("{} goes {way}.", name(what))
        }
        Expect::CameraHeight { .. } | Expect::Near { .. } | Expect::Faces { .. } | Expect::Holds { .. } => return None,
    };
    let mut letters = line.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect())
}

#[cfg(test)]
mod tests {
    use underpaint_schema::from_json;

    use super::{cuts, review};

    #[test]
    fn a_cut_is_one_change_and_a_fast_move_is_many() {
        let mut changes = vec![0.01; 60];
        changes[20] = 0.2;
        for change in &mut changes[40..46] {
            *change = 0.12;
        }
        assert_eq!(cuts(&changes), [20]);
    }

    #[test]
    fn a_late_cut_and_an_extra_one_are_found() {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let good = [2.2, 4.5, 7.0, 8.5, 10.3, 12.2];
        assert!(review(&scene, 17.0, &good).good());
        let taken = review(&scene, 17.0, &[2.2, 4.9, 7.0, 8.5, 10.3, 12.2, 15.0]);
        assert_eq!(taken.cuts.iter().filter(|cut| !cut.good).count(), 1);
        assert_eq!(taken.extra, [15.0]);
    }
}
