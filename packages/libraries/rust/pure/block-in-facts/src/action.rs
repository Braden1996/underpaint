//! The same action landmarks for a projected estimate and a rendered frame.
//! The solver owns contact time. A cut never moves it into a neighbouring shot.
use std::collections::BTreeMap;

use block_in_camera::View;
use block_in_motion::{Impact, Kind, Moment, Stage};
use block_in_schema::{Direction, Hand};
use glam::Vec3;

use crate::{Occurrence, frame_times, hides};

/// A point to look for. Being in frame does not prove physical contact or a successful performance.
#[derive(Debug)]
pub struct ActionMark {
    pub who: String,
    pub with: String,
    pub kind: &'static str,
    pub hand: Option<Hand>,
    at: Vec3,
    target: Option<Vec3>,
    pub time: f32,
    /// Distance from a posed palm to its requested target, independent of framing.
    pub gap: Option<f32>,
}

impl ActionMark {
    /// Check both ends of a reach, even when the hand misses its target.
    pub fn points(&self) -> impl Iterator<Item = Vec3> {
        std::iter::once(self.at).chain(self.target)
    }

    pub fn in_view(&self, moment: &Moment, camera: &View) -> bool {
        let omitted = moment.props.iter().any(|p| p.away && (self.who == p.id || self.with == p.id));
        !omitted
            && self.points().all(|at| {
                let image = camera.project(at);
                image.z > 0.1
                    && image.x.abs() < 1.0
                    && image.y.abs() < 1.0
                    && hides(moment, &self.who, camera.eye, at).is_none_or(|name| name == self.with)
                    && hides(moment, &self.with, camera.eye, at).is_none_or(|name| name == self.who)
            })
    }
}

/// Index transient events once for a participant. Grips and support move with the posed body.
#[derive(Debug)]
pub struct ActionTrack {
    subject: String,
    span: [f32; 2],
    hits: BTreeMap<usize, Vec<Impact>>,
}

impl ActionTrack {
    pub fn new(stage: &Stage<'_>, visits: &[Occurrence], subject: &str, span: [f32; 2]) -> Self {
        let [from, until] = span;
        let mut track = Self { subject: subject.to_owned(), span, hits: BTreeMap::new() };
        let impacts = stage
            .impacts()
            .into_iter()
            .filter(|hit| {
                (hit.what == subject || hit.with == subject)
                    && (from..until).contains(&hit.start)
                    && matches!(hit.kind, Kind::Hit | Kind::Break | Kind::Tear)
            })
            .collect::<Vec<_>>();
        for visit in visits.iter().filter(|v| v.from < until && v.until > from) {
            let mut times = Vec::new();
            let shot = &stage.scene().shots[visit.index];
            for hit in impacts.iter().filter(|hit| (visit.from..visit.until).contains(&hit.start)) {
                if times.is_empty() {
                    times.extend(
                        frame_times(stage.scene(), shot)
                            .enumerate()
                            .map(|(i, t)| (visit.first + i, visit.from + t))
                            .filter(|(_, t)| (from..until).contains(t)),
                    );
                }
                if let Some((index, _)) =
                    times.iter().min_by(|(_, a), (_, b)| (*a - hit.start).abs().total_cmp(&(*b - hit.start).abs()))
                {
                    track.hits.entry(*index).or_default().push(hit.clone());
                }
            }
        }
        track
    }

    pub fn events(&self) -> impl Iterator<Item = f32> + '_ {
        self.hits.values().flatten().map(|hit| hit.start)
    }

    pub fn marks(&self, stage: &Stage<'_>, moment: &Moment, frame: usize, time: f32) -> Vec<ActionMark> {
        if !(self.span[0]..self.span[1]).contains(&time) {
            return Vec::new();
        }
        let mut marks = vec![];
        for hit in self.hits.get(&frame).into_iter().flatten() {
            marks.push(ActionMark {
                who: hit.what.clone(),
                with: hit.with.clone(),
                kind: hit.kind.name(),
                time: hit.start,
                hand: None,
                at: hit.at,
                target: None,
                gap: None,
            });
        }
        let involved = |a: &str, b: &str| a == self.subject || b == self.subject;
        let actor = |id: &str| moment.people.iter().find(|p| p.id == id);
        for grip in stage.hand_contacts(moment, time) {
            if involved(&grip.who, &grip.what)
                && let Some(person) = actor(&grip.who)
            {
                marks.push(ActionMark {
                    who: grip.who,
                    with: grip.what,
                    kind: grip.kind,
                    time,
                    hand: Some(grip.hand),
                    at: person.hands[usize::from(grip.hand == Hand::Right)],
                    target: Some(grip.target),
                    gap: Some(grip.gap),
                });
            }
        }
        for cue in &stage.scene().direction {
            let (who, what, start, end, kind) = match cue {
                Direction::Support { who, on, start, end } => (who, on, start, end, "support"),
                Direction::Carry { who, what, start, end, .. } => (who, what, start, end, "carry"),
                Direction::Fixed { .. }
                | Direction::RunThrough { .. }
                | Direction::Assist { .. }
                | Direction::OnCamera { .. }
                | Direction::Cast { .. } => continue,
            };
            if involved(who, what)
                && (*start..*end).contains(&time)
                && let Some(person) = actor(who)
                && let Some(prop) = moment.props.iter().find(|p| p.id == *what)
            {
                let at = if kind == "support" {
                    let waist = person.marks.waist;
                    waist - prop.axes[2] * (prop.local(waist).z - prop.size.z / 2.0)
                } else {
                    prop.centre
                };
                marks.push(ActionMark {
                    who: who.clone(),
                    with: what.clone(),
                    kind,
                    time,
                    hand: None,
                    at,
                    target: None,
                    gap: None,
                });
            }
        }
        marks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tight_insert_can_show_the_palm_but_lose_the_wrist() {
        let mark = ActionMark {
            who: "one".to_owned(),
            with: "two".to_owned(),
            kind: "wrist",
            hand: Some(Hand::Left),
            at: Vec3::Y,
            target: Some(Vec3::Y + Vec3::X * 0.3),
            time: 1.0,
            gap: Some(0.3),
        };
        let moment = Moment { people: vec![], props: vec![], hazes: vec![] };
        let view = |lens| View::new(Vec3::ZERO, Vec3::Y, lens, 2.0, 0.0);
        assert!(mark.in_view(&moment, &view(35.0)));
        assert!(!mark.in_view(&moment, &view(85.0)));
    }
}
