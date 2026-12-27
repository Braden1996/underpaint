//! How a performance appears on the film clock. Always round each shot independently.

use std::collections::BTreeSet;

use block_in_camera::View;
use block_in_motion::Stage;
use block_in_schema::{CameraCue, Scene, Shot};
use serde::Serialize;

use crate::{ActionMark, ActionTrack, Seen, camera, seen::in_camera};

/// Frame offsets within the shot. Add shot.from for performance time.
pub fn frame_times(scene: &Scene, shot: &Shot) -> impl Iterator<Item = f32> {
    let (fps, seconds) = (f32::from(scene.fps.max(1)), shot.seconds);
    (0_u16..=u16::MAX).map(move |count| f32::from(count) / fps).take_while(move |time| time + 0.5 / fps < seconds)
}

/// The same seconds can be filmed more than once. Only the first visit belongs to an ordinary continuous edit.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Occurrence {
    pub index: usize,
    /// First film frame, counting from zero.
    pub first: usize,
    pub frames: usize,
    /// Half-open range on the scene clock.
    pub from: f32,
    pub until: f32,
    /// The shot goes back into performance time already covered by an earlier shot.
    pub repeat: bool,
}

pub fn occurrences(scene: &Scene) -> Vec<Occurrence> {
    let mut first = 0;
    let mut end = 0.0_f32;
    scene
        .shots
        .iter()
        .enumerate()
        .map(|(index, shot)| {
            let frames = frame_times(scene, shot).count();
            let (from, until) = (shot.from, shot.from + shot.seconds);
            let repeat = from < end - 0.0001;
            let occurrence = Occurrence { index, first, frames, from, until, repeat };
            first += frames;
            end = end.max(until);
            occurrence
        })
        .collect()
}

/// An estimate from projected body marks and sight lines. Absence of a view makes this sample unknown.
#[derive(Debug)]
pub struct Projection {
    pub scene_time: f32,
    pub film_frame: usize,
    /// Seconds represented by this sample on the performance clock.
    pub weight: f32,
    pub camera: View,
    pub seen: Vec<Seen>,
    /// World position of the first selected subject, even outside the frame.
    pub position: Option<glam::Vec3>,
    pub marks: Vec<(ActionMark, bool)>,
}

/// Deterministic fixed and event samples, refined on steep angular moves. None means no reliable evidence within budget.
pub fn project(
    stage: &Stage<'_>,
    visit: Occurrence,
    interval: [f32; 2],
    about: impl Fn(&str) -> bool,
) -> Option<Vec<Projection>> {
    project_at(stage, visit, interval, about, None)
}

/// An arc can finish facing exactly where it began. Sample the unwrapped turn at least every 18°.
fn divisions(cue: &CameraCue) -> f32 {
    match cue {
        CameraCue::Orbit { .. }
        | CameraCue::VerticalArc { .. }
        | CameraCue::Pan { .. }
        | CameraCue::Tilt { .. }
        | CameraCue::Roll { .. } => (cue.amount().abs() / 18.0).ceil().max(2.0),
        CameraCue::Truck { .. }
        | CameraCue::Pedestal { .. }
        | CameraCue::Dolly { .. }
        | CameraCue::DollyZoom { .. }
        | CameraCue::Zoom { .. } => 2.0,
    }
}

/// Include the film frames nearest to the requested events as well as the ordinary sample schedule.
pub fn project_at(
    stage: &Stage<'_>,
    visit: Occurrence,
    interval: [f32; 2],
    about: impl Fn(&str) -> bool,
    action: Option<&ActionTrack>,
) -> Option<Vec<Projection>> {
    let scene = stage.scene();
    let shot = scene.shots.get(visit.index)?;
    let [start, end] = interval;
    let fps = f32::from(scene.fps.max(1));
    let times = frame_times(scene, shot)
        .enumerate()
        .map(|(i, t)| (visit.first + i, visit.from + t))
        .filter(|(_, time)| (start..end).contains(time))
        .collect::<Vec<_>>();
    let last = times.len().checked_sub(1)?;
    let mut indices = BTreeSet::from([0, last]);
    let step = usize::from(scene.fps / 4).max(1).max(times.len().div_ceil(48));
    indices.extend((0..=last).step_by(step));
    let actions = scene.cast.iter().flat_map(|actor| &actor.actions).flat_map(|action| <[f32; 2]>::from(action.time()));
    let events = shot.events.iter().map(|e| e.time).chain(scene.causes.iter().map(|cause| cause.at));
    let beats = scene.film_language.iter().flat_map(|l| &l.beats).flat_map(|b| [b.from, b.until]);
    let extra = action.into_iter().flat_map(ActionTrack::events);
    for t in actions.chain(events).chain(beats).chain(extra).filter(|t| (start..end).contains(t)) {
        let i = times.partition_point(|(_, time)| *time < t);
        indices.extend([i.saturating_sub(1), i.min(last), (i + 1).min(last)]);
        if indices.len() > 160 {
            return None;
        }
    }
    if let Some(rig) = &shot.rig {
        let [from, seconds] = rig.clock.unwrap_or([shot.from, shot.seconds]);
        for cue in &rig.cues {
            let [a, b] = cue.timing().0.map(|at| from + at * seconds);
            let divisions = divisions(cue);
            if divisions > 160.0 {
                return None;
            }
            for part in (0_u8..=160).take_while(|n| f32::from(*n) <= divisions) {
                let at = a + (b - a) * f32::from(part) / divisions;
                indices.insert(times.partition_point(|(_, t)| *t < at).min(last));
            }
        }
    }
    let mut views = std::collections::BTreeMap::new();
    loop {
        if indices.len() > 192 {
            return None;
        }
        for &i in &indices {
            if let std::collections::btree_map::Entry::Vacant(entry) = views.entry(i) {
                entry.insert(camera(stage, shot, times[i].1)?);
            }
        }
        let before = indices.len();
        for ((&i, a), (&j, b)) in views.iter().zip(views.iter().skip(1)) {
            if j > i + 1 && (a.ahead.dot(b.ahead) < 0.94 || a.up.dot(b.up) < 0.94) {
                indices.insert(i.midpoint(j));
            }
        }
        if before == indices.len() {
            break;
        }
    }
    let mut samples = vec![];
    let mut left = start.max(visit.from);
    let mut ordered = views.into_iter().peekable();
    while let Some((i, camera)) = ordered.next() {
        let (film_frame, scene_time) = times[i];
        let right = ordered.peek().map_or_else(
            || end.min(visit.until),
            |(next, _)| scene_time.midpoint(times[*next].1).max(scene_time + 0.5 / fps).min(end),
        );
        let moment = stage.filmed(shot, scene_time);
        let seen = in_camera(stage, &moment, camera, &about);
        let position = moment
            .people
            .iter()
            .find(|p| about(&p.id))
            .map(|p| p.place)
            .or_else(|| moment.props.iter().find(|p| about(&p.id)).map(|p| p.centre));
        let marks = action
            .into_iter()
            .flat_map(|track| track.marks(stage, &moment, film_frame, scene_time))
            .map(|mark| {
                let visible = mark.in_view(&moment, &camera);
                (mark, visible)
            })
            .collect();
        samples.push(Projection {
            scene_time,
            film_frame,
            camera,
            seen,
            position,
            marks,
            weight: (right - left).max(0.0),
        });
        left = right;
    }
    Some(samples)
}
