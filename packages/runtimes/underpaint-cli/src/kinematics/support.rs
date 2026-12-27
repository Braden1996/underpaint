//! Keep the peak of each continuous load on the film clock. A cut always starts a new observation.
use std::collections::BTreeMap;
use std::ops::Range;

use block_in_motion::{Moment, Stage, Support, load_windows, needs_support};
use block_in_schema::{Hand, Scene};
use serde_json::{Value, json};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Edge,
    Transfer { by: usize, right: bool },
    Unsupported,
    Response,
}

#[derive(Clone, Copy)]
struct Clock {
    shot: usize,
    frame: usize,
    at: f32,
}

#[derive(Clone)]
struct Span {
    first: usize,
    last: usize,
    when: Clock,
    peak: f32,
    share: f32,
}

#[derive(Clone, Default)]
pub(super) struct Report {
    relevant: Vec<Range<f32>>,
    spans: BTreeMap<(usize, usize, Kind), Vec<Span>>,
}

impl Report {
    pub(super) fn new(scene: &Scene) -> Self {
        Self { relevant: load_windows(scene).collect(), ..Self::default() }
    }

    fn record(&mut self, when: Clock, who: usize, kind: Kind, value: f32, share: f32) {
        let spans = self.spans.entry((when.shot, who, kind)).or_default();
        if let Some(span) = spans.last_mut()
            && (kind == Kind::Response || span.last + 1 >= when.frame)
        {
            span.last = when.frame;
            if value > span.peak {
                (span.when, span.peak, span.share) = (when, value, share);
            }
        } else {
            spans.push(Span { first: when.frame, last: when.frame, when, peak: value, share });
        }
    }

    pub(super) fn sample(&mut self, stage: &Stage<'_>, moment: &Moment, shot: usize, frame: usize, at: f32) {
        let when = Clock { shot, frame, at };
        for index in 0..stage.scene().cast.len() {
            let cm = stage.response(index, at).length() * 100.0;
            if cm > 0.0 {
                self.record(when, index, Kind::Response, cm, 0.0);
            }
        }
        if self.relevant.iter().any(|span| span.contains(&at)) {
            self.loads(stage.scene(), when, &stage.support(moment, at));
        }
    }

    fn loads(&mut self, scene: &Scene, when: Clock, support: &[Support]) {
        let share = |who: usize, force: f32| {
            let total = support[who].weight + support[who].carrying;
            if total > 0.0 { force / total } else { 0.0 }
        };
        for (index, body) in support.iter().enumerate() {
            if body.edge > 0.0 {
                let held = share(index, body.edge);
                self.record(when, index, Kind::Edge, held, held);
            }
            if body.missing() && needs_support(&scene.cast[index], when.at) {
                let missing = share(index, body.unsupported);
                self.record(when, index, Kind::Unsupported, missing, missing);
            }
            for load in &body.loads {
                if load.force > 0.0 {
                    let kind = Kind::Transfer { by: index, right: load.hand == Hand::Right };
                    self.record(when, load.actor, kind, load.force, share(load.actor, load.force));
                }
            }
        }
    }

    pub(super) fn describe(&self, scene: &Scene) -> Value {
        let mut edges = Vec::new();
        let mut transfers = Vec::new();
        let mut unsupported = Vec::new();
        let mut responses = Vec::new();
        for (&(shot, who, kind), spans) in &self.spans {
            for span in spans {
                let mut row = json!({"shot":scene.shots[shot].id, "who":scene.cast[who].id,
                    "frame":span.when.frame, "at":span.when.at});
                if kind != Kind::Response {
                    row["first_frame"] = json!(span.first);
                    row["last_frame"] = json!(span.last);
                    row["share"] = json!(span.share);
                }
                match kind {
                    Kind::Edge => edges.push(row),
                    Kind::Transfer { by, right } => {
                        row["by"] = json!(scene.cast[by].id);
                        row["hand"] = json!(if right { Hand::Right } else { Hand::Left });
                        row["estimated_newtons"] = json!(span.peak);
                        transfers.push(row);
                    }
                    Kind::Unsupported => unsupported.push(row),
                    Kind::Response => {
                        row["cm"] = json!(span.peak);
                        responses.push(row);
                    }
                }
            }
        }
        json!({"edges":edges, "transfers":transfers, "unsupported":unsupported, "responses":responses})
    }
}

#[cfg(test)]
mod tests {
    use block_in_motion::{Load, Support};
    use block_in_schema::{Action, Hand, Scene, Stunt, from_json};
    use serde_json::json;

    use super::{Clock, Kind, Report};

    fn ledge() -> Scene {
        from_json(include_bytes!("../../../../../examples/ledge.scene.json")).unwrap()
    }

    fn clock(frame: u16) -> Clock {
        Clock { shot: usize::from(frame >= 96), frame: usize::from(frame), at: f32::from(frame) / 24.0 }
    }

    #[test]
    fn loads_split_at_a_gap_handoff_or_cut_and_keep_the_first_peak() {
        let scene = ledge();
        let mut report = Report::new(&scene);
        for (frame, force) in [(90, 150.0), (91, 300.0), (92, 300.0), (94, 180.0), (95, 180.0), (96, 180.0)] {
            let hand = if frame < 95 { Hand::Left } else { Hand::Right };
            let load = Load { actor: 0, hand, point: glam::Vec3::ZERO, force };
            let held =
                Support { weight: 500.0, carrying: 100.0, edge: 600.0 - force, carried: force, ..Support::default() };
            let helper = Support { carrying: force, loads: vec![load], ..Support::default() };
            report.loads(&scene, clock(frame), &[held, helper]);
            report.record(clock(frame), 1, Kind::Response, force / 100.0, 0.0);
        }
        let summary = report.describe(&scene);
        let loads = summary["transfers"].as_array().unwrap();
        assert_eq!(loads.len(), 4);
        assert_eq!(
            loads[0],
            json!({"shot":"catches","who":"red","by":"blue","hand":"left",
            "first_frame":90,"last_frame":92,"frame":91,"at":clock(91).at,"estimated_newtons":300.0,"share":0.5})
        );
        assert_eq!(loads[1]["first_frame"], 94);
        assert_eq!(loads[2]["hand"], "right");
        assert_eq!(loads[3]["shot"], "hauls");
        assert_eq!(summary["edges"][0]["share"], 0.75);
        assert_eq!(summary["responses"].as_array().unwrap().len(), 2);
        assert_eq!(summary["responses"][0]["cm"], 3.0);
        assert_eq!(summary["responses"][0]["frame"], 91);
    }

    #[test]
    fn only_an_established_hang_counts_as_unsupported() {
        let mut scene = ledge();
        scene.cast[0].actions.push(Action::Stunt {
            stunt: Stunt::Dive,
            start: 2.0,
            end: 3.0,
            to: [0.0, 0.0],
            how: None,
        });
        let mut report = Report::new(&scene);
        let mut supports = [Support { weight: 600.0, ..Support::default() }, Support::default()];
        for frame in 0..192 {
            supports[0].unsupported = if (96..120).contains(&frame) { 6.0 } else { 600.0 };
            report.loads(&scene, clock(frame), &supports);
        }
        let summary = report.describe(&scene);
        let missing = summary["unsupported"].as_array().unwrap();
        assert_eq!(missing.len(), 2);
        assert_eq!(missing[0]["first_frame"], 27);
        assert_eq!(missing[0]["last_frame"], 47);
        assert_eq!(missing[1]["first_frame"], 72);
        assert_eq!(missing[1]["last_frame"], 95);
    }
}
