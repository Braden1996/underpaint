//! Search the edit as a chain of camera choices. Each state keeps the best incoming cuts,
//! so a locally weaker shot can win when it hands movement to the next one more clearly.
use std::collections::BTreeMap;

use block_in_motion::Stage;
use block_in_schema::{Operator, Shot};
use glam::Vec2;
use rayon::prelude::*;
use serde_json::{Value, json};

use super::guard::n;
use crate::cameras::Trial;
use crate::coverage::Grid;
use crate::{Fault, cameras, film, tracking};

const KEEP: usize = 4;
#[cfg(test)]
mod tests;

#[derive(Default)]
struct Edge {
    subjects: BTreeMap<String, Mark>,
    reverse: bool,
}

#[derive(Default)]
struct Mark {
    centre: Vec2,
    height: f32,
    travel: Vec2,
}

impl Edge {
    fn handover(&self, next: &Self) -> f64 {
        self.subjects
            .iter()
            .filter_map(|(name, a)| {
                let b = next.subjects.get(name)?;
                let jump = a.centre.distance(b.centre);
                let size = (a.height / b.height).ln().abs();
                let reverse =
                    if !self.reverse && !next.reverse && a.travel.length() > 0.035 && b.travel.length() > 0.035 {
                        (-a.travel.normalize().dot(b.travel.normalize())).max(0.0)
                    } else {
                        0.0
                    };
                Some(f64::from(0.24 * jump + 0.12 * size.min(2.0) + 0.6 * reverse))
            })
            .sum()
    }
}

struct OptionShot {
    trial: Trial,
    cost: f64,
    start: Edge,
    end: Edge,
    samples: usize,
}

fn options(stage: &Stage<'_>, index: usize) -> Vec<Trial> {
    let scene = stage.scene();
    let shot = &scene.shots[index];
    let mut all = vec![Trial { shot: shot.clone(), why: String::new() }];
    if scene.image.is_some()
        || shot.rig.is_some()
        || shot.image.is_some()
        || !shot.allow.is_empty()
        || shot.operator == Operator::Locked
    {
        return all;
    }
    all.extend(tracking::alternatives(scene, stage, index));
    let aspect = film::aspect(scene);
    if shot.path.is_empty() {
        all.extend(cameras::follow(stage, shot, aspect).into_iter().take(3));
        all.extend(cameras::dialogue(stage, shot).into_iter().take(3));
    }
    all.extend(cameras::alternatives(shot, aspect).into_iter().take(4));
    all
}

fn evaluate(stage: &Stage<'_>, grid: Grid<'_>, trial: Trial) -> Result<OptionShot, Fault> {
    let shot = &trial.shot;
    let scene = stage.scene();
    let times = film::times(scene, shot).map(|t| shot.from + t).collect::<Vec<_>>();
    let stride = times.len().div_ceil(46).max(1);
    let mut edges = vec![];
    let mut value = 0.0;
    let mut angles = vec![];
    for (i, &time) in times.iter().enumerate() {
        let sample = i % stride == 0
            || i + 1 == times.len()
            || scene.causes.iter().any(|cause| (cause.at - time).abs() <= 0.5 / f32::from(scene.fps));
        if !sample {
            continue;
        }
        let frame = grid.sample(stage, shot, time)?;
        let view = frame.view;
        angles.push((time, view.up, view.ahead));
        let mut edge = Edge { reverse: shot.allow.contains_key("crosses-line"), ..Edge::default() };
        for subject in &frame.subjects {
            value += 3.0 * n(subject.risks.len());
            let Some(actor) = frame.moment.people.iter().find(|p| p.id == subject.name) else { continue };
            if let Some(floor) = scene
                .cast
                .iter()
                .find(|p| p.id == actor.id)
                .and_then(|p| p.on.as_ref())
                .and_then(|id| frame.moment.props.iter().find(|p| p.id == *id))
            {
                let up = floor.axes[2];
                if up.z < 0.9999 {
                    let pole = up.dot(view.ahead).abs();
                    let tilt = up.dot(view.right).abs().atan2(up.dot(view.up));
                    value += if pole > 0.95 { 4.0 } else { f64::from(tilt.min(2.0).powi(2) * 1.6) };
                }
            }
            if subject.visible_pixels == 0 {
                continue;
            }
            let now = view.project(actor.marks.waist);
            let height = actor.height * view.lens * view.aspect / (36.0 * now.z.max(0.05));
            if now.z > 0.05 {
                let centre = now.truncate().clamp(Vec2::splat(-1.2), Vec2::splat(1.2));
                if shot.of == actor.id && !shot.allow.contains_key("hidden-subject") {
                    let target = block_in_camera::span(shot.size).share;
                    value += 0.14 * f64::from((height / target.max(0.1)).ln().abs().min(3.0));
                    value += 0.15 * (1.0 - subject.visible_fraction.unwrap_or_default());
                }
                edge.subjects.insert(actor.id.clone(), Mark { centre, height, ..Mark::default() });
            }
        }
        edges.push(edge);
    }
    let samples = edges.len();
    for group in angles.windows(3) {
        let rates = |a: usize, b: usize| {
            let dt = (group[b].0 - group[a].0).max(0.001);
            ((group[b].1 - group[a].1) / dt, (group[b].2 - group[a].2) / dt)
        };
        let (up, aim) = rates(0, 1);
        let (other, dir) = rates(1, 2);
        value += 0.08 * f64::from((up.distance(other) + aim.distance(dir)).min(12.0));
    }
    let mut start = Edge::default();
    let mut end = Edge::default();
    if let Some(last) = edges.len().checked_sub(1) {
        if last > 0 {
            for i in [0, last] {
                let near = if i == 0 { 1 } else { last - 1 };
                let (prev, post) = if i == 0 { (i, near) } else { (near, i) };
                let movement = edges[prev]
                    .subjects
                    .iter()
                    .filter_map(|(k, v)| Some((k.clone(), edges[post].subjects.get(k)?.centre - v.centre)))
                    .collect::<Vec<_>>();
                for (name, travel) in movement {
                    if let Some(point) = edges[i].subjects.get_mut(&name) {
                        point.travel = travel;
                    }
                }
            }
        }
        end = edges.pop().unwrap_or_default();
        start = edges.into_iter().next().unwrap_or_default();
    }
    let cost = value / n(samples).max(1.0) + if trial.why.is_empty() { 0.0 } else { 0.035 };
    Ok(OptionShot { trial, cost, start, end, samples })
}

#[derive(Clone, Default)]
struct Route {
    picks: Vec<usize>,
    cost: f64,
    cuts: f64,
}

fn extend(prev: &Route, index: usize, cost: f64, edge: f64) -> Route {
    let mut path = prev.clone();
    path.picks.push(index);
    path.cuts += edge;
    path.cost += cost + edge;
    path
}

fn solve(rows: &[Vec<OptionShot>]) -> Vec<Route> {
    let mut paths = vec![vec![Route::default()]];
    let mut source = Route::default();
    for (i, row) in rows.iter().enumerate() {
        let cut = |a: usize, b: usize| if i == 0 { 0.0 } else { rows[i - 1][a].end.handover(&row[b].start) };
        source = extend(&source, 0, row[0].cost, cut(0, 0));
        paths = row
            .iter()
            .enumerate()
            .map(|(j, shot)| {
                let mut options = vec![];
                for (k, previous) in paths.iter().enumerate() {
                    let transition = cut(k, j);
                    options.extend(previous.iter().map(|p| extend(p, j, shot.cost, transition)));
                }
                options.sort_by(|a, b| a.cost.total_cmp(&b.cost));
                options.truncate(KEEP);
                options
            })
            .collect();
    }
    let mut result = paths.into_iter().flatten().collect::<Vec<_>>();
    result.sort_by(|a, b| a.cost.total_cmp(&b.cost));
    result.truncate(KEEP * 2);
    if !result.iter().any(|p| p.picks == source.picks) {
        result.push(source);
    }
    result
}

pub(super) struct Cameras {
    pub choices: Vec<(Shot, String)>,
    pub score: f64,
    pub cuts: f64,
}

pub(super) fn search(stage: &Stage<'_>, grid: Grid<'_>) -> Result<(Vec<Cameras>, Value), Fault> {
    let rows = (0..stage.scene().shots.len())
        .map(|i| {
            options(stage, i)
                .into_par_iter()
                .map(|trial| evaluate(stage, grid, trial))
                .collect::<Result<Vec<_>, Fault>>()
        })
        .collect::<Result<Vec<_>, Fault>>()?;
    let stats = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|choice| json!({"why":choice.trial.why,"score":choice.cost,"samples":choice.samples}))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let results = solve(&rows)
        .into_iter()
        .map(|route| {
            let choices = route
                .picks
                .iter()
                .enumerate()
                .map(|(i, &p)| {
                    let trial = &rows[i][p].trial;
                    (trial.shot.clone(), trial.why.clone())
                })
                .collect();
            Cameras { choices, score: route.cost, cuts: route.cuts }
        })
        .collect();
    Ok((results, json!(stats)))
}
