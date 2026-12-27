//! Interval evidence. A cut is a boundary between views and never camera travel.
use std::collections::BTreeMap;

use block_in_facts::{Occurrence, Projection, Seen, project_at};
use block_in_motion::Stage;
use block_in_schema::{Attention, CameraBase, Preferences, Shot};
use serde::Serialize;

use crate::{Contact, Intent, action};

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Observation {
    pub beat: String,
    pub scene_seconds: [f32; 2],
    /// The effective brief, excluding any private notes or unresolved preferences.
    pub preferences: Preferences,
    pub origins: BTreeMap<String, String>,
    pub shots: Vec<String>,
    pub cuts: Vec<f32>,
    pub subjects: Vec<String>,
    /// Half-open frame ranges in the edited film.
    pub frames: Vec<[usize; 2]>,
    pub samples: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub contacts: Vec<Contact>,
    pub projected: Option<ProjectionStats>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectionStats {
    pub travel_metres: f32,
    pub turn_degrees: f32,
    pub lens_change_mm: f32,
    pub visible_share: f32,
    pub face_share: f32,
    pub listener_share: Option<f32>,
    pub shared_share: f32,
    pub single_share: f32,
    pub height_share: f32,
    pub mounted_share: f32,
    pub first_half_speed: f32,
    pub second_half_speed: f32,
    pub subject_travel: f32,
}

pub(super) fn round(x: f32) -> f32 {
    (x * 1000.0).round() / 1000.0
}

impl Observation {
    pub(super) fn seconds(&self) -> f32 {
        self.scene_seconds[1] - self.scene_seconds[0]
    }
    pub(super) fn axes(&self, p: &ProjectionStats) -> [u8; 4] {
        let level = |x: f32, tiers: [f32; 4]| tiers.into_iter().map(|t| u8::from(x >= t)).sum::<u8>();
        let seconds = self.seconds();
        let speed =
            (p.travel_metres / seconds).max(p.turn_degrees / seconds / 45.0).max(p.lens_change_mm / seconds / 25.0);
        let cuts = f32::from(u16::try_from(self.cuts.len()).unwrap_or(u16::MAX)) / seconds;
        [
            level(p.height_share, [0.32, 0.65, 1.25, 2.8]),
            level(speed, [0.015, 0.15, 0.65, 1.8]),
            level(cuts, [0.001, 0.25, 0.5, 0.9]),
            level(p.shared_share, [0.1, 0.33, 0.6, 0.85]),
        ]
    }
}

fn face(one: &Seen) -> bool {
    one.shows_face(0.5)
}

fn coverage(sample: &Projection, intent: &Intent, shot: &Shot, p: &mut ProjectionStats) {
    let name = intent.beat.subject.as_ref().unwrap_or(&shot.of);
    let listener = intent.beat.listener.as_deref();
    let w = sample.weight;
    let target = sample.seen.iter().find(|one| one.name == *name);
    let pair = sample.seen.iter().any(|one| {
        one.name != *name
            && listener.is_none_or(|id| id == one.name)
            && one.shown > 0.1
            && (intent.beat.preferences.attention != Some(Attention::Face) || face(one))
    });
    if pair && let Some(seconds) = &mut p.listener_share {
        *seconds += w;
    }
    if let Some(one) = target {
        p.height_share += one.tall.min(8.0) * w;
        if one.shown > 0.02 {
            p.visible_share += w;
            if face(one) {
                p.face_share += w;
            }
            if pair && (intent.beat.preferences.attention != Some(Attention::Face) || face(one)) {
                p.shared_share += w;
            }
            if !sample.seen.iter().any(|s| s.person && s.name != *name && face(s)) {
                p.single_share += w;
            }
        }
    }
    if shot.rig.as_ref().is_some_and(|r| matches!(r.base, CameraBase::Mount { .. })) {
        p.mounted_share += w;
    }
}

pub(super) fn motion(path: &[Projection], middle: f32, p: &mut ProjectionStats) {
    let mut prior = None;
    for (i, point) in path.iter().enumerate() {
        if let Some(subject) = point.position {
            if let Some(last) = prior {
                p.subject_travel += subject.distance(last);
            }
            prior = Some(subject);
        }
        if i == 0 {
            continue;
        }
        let a = path[i - 1].camera;
        let b = point.camera;
        let distance = a.eye.distance(b.eye);
        p.travel_metres += distance;
        let amount = a.ahead.angle_between(b.ahead).max(a.up.angle_between(b.up)).to_degrees();
        p.turn_degrees += amount;
        p.lens_change_mm += (a.lens - b.lens).abs();
        let centre = point.scene_time.midpoint(path[i - 1].scene_time);
        if centre < middle {
            p.first_half_speed += distance;
        } else {
            p.second_half_speed += distance;
        }
    }
}

fn finish(mut p: ProjectionStats, seconds: f32) -> ProjectionStats {
    let share = |x| round(x / seconds);
    p.travel_metres = round(p.travel_metres);
    p.turn_degrees = round(p.turn_degrees);
    p.lens_change_mm = round(p.lens_change_mm);
    p.subject_travel = round(p.subject_travel);
    p.visible_share = share(p.visible_share);
    p.face_share = share(p.face_share);
    p.shared_share = share(p.shared_share);
    p.single_share = share(p.single_share);
    p.mounted_share = share(p.mounted_share);
    p.listener_share = p.listener_share.map(share);
    p.height_share = share(p.height_share);
    p.first_half_speed = share(p.first_half_speed * 2.0);
    p.second_half_speed = share(p.second_half_speed * 2.0);
    p
}

pub(super) fn observe(stage: &Stage<'_>, visits: &[Occurrence], intent: &Intent) -> Observation {
    let beat = &intent.beat;
    let (a, b) = (beat.from, beat.until);
    let mut obs = Observation {
        beat: beat.id.clone(),
        scene_seconds: [a, b],
        preferences: beat.preferences.clone(),
        origins: intent.origins.clone(),
        ..Observation::default()
    };
    let mut p = ProjectionStats { listener_share: beat.listener.as_ref().map(|_| 0.0), ..ProjectionStats::default() };
    let mut cursor = a;
    let track = action::track(stage, visits, beat);
    for visit in visits.iter().filter(|v| v.from < b && v.until > a) {
        let shot = &stage.scene().shots[visit.index];
        if visit.repeat || visit.from > cursor + 0.0001 {
            obs.unknown =
                Some("Repeated coverage or a gap in performance time. Review the continuous edit first.".to_owned());
            return obs;
        }
        if obs.shots.len() >= 32 {
            obs.unknown = Some("Projection budget reached. Mark a shorter beat.".to_owned());
            return obs;
        }
        if visit.from > a && visit.from < b {
            obs.cuts.push(visit.from);
        }
        cursor = visit.until;
        obs.shots.push(shot.id.clone());
        obs.subjects.push(shot.of.clone());
        let name = beat.subject.as_ref().unwrap_or(&shot.of);
        let Some(samples) = project_at(stage, *visit, [a, b], |id| id == name, track.as_ref()) else {
            obs.unknown =
                Some("No reliable projected samples in this interval. Check the view and the frame times.".to_owned());
            return obs;
        };
        if let (Some(first), Some(last)) = (samples.first(), samples.last()) {
            obs.frames.push([first.film_frame, last.film_frame + 1]);
        }
        obs.samples += samples.len();
        if obs.samples > 384 {
            obs.unknown = Some("Projection budget reached. Mark a shorter beat.".to_owned());
            return obs;
        }
        for sample in &samples {
            coverage(sample, intent, shot, &mut p);
            action::measure(sample, &mut obs.contacts);
        }
        motion(&samples, a.midpoint(b), &mut p);
    }
    if cursor + 0.0001 < b || obs.samples == 0 {
        obs.unknown = Some("The edit does not cover this entire performance interval.".to_owned());
        return obs;
    }
    obs.projected = Some(finish(p, b - a));
    obs
}
