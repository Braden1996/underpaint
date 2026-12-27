//! Camera search with a cheap first pass and a native-resolution veto on every frame.
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use block_in_draw::clay;
use block_in_lint::{Finding, Severity, guided, lint};
use block_in_motion::Stage;
use block_in_schema::{Scene, Shot};
use rayon::prelude::*;
use serde_json::{Value, json};

use crate::coverage::{Grid, Risk, Subject};
use crate::meter::{Issues, Options, fresh};
use crate::{Fault, Outcome, cameras, film, gate, print, snapshot, stretch};

pub(crate) type Tape = Vec<Vec<Subject>>;
const FINALISTS: usize = 8;

pub(crate) fn tape(grid: Grid<'_>, stage: &Stage<'_>, shot: &Shot, times: &[f32]) -> Result<Tape, Fault> {
    times.par_iter().map(|time| Ok(grid.sample(stage, shot, *time)?.subjects)).collect()
}

fn risks(frame: &[Subject]) -> usize {
    frame.iter().map(|s| s.risks.len()).sum()
}

fn summary(tape: &Tape) -> Value {
    let mut issues = Issues::default();
    for frame in tape {
        issues.add(frame);
    }
    issues.summary()
}

fn safe(before: &Tape, after: &Tape) -> bool {
    before.len() == after.len()
        && before
            .iter()
            .zip(after)
            .all(|(a, b)| a.len() == b.len() && a.iter().zip(b).all(|(old, new)| new.preserves(old)))
}

/// Editorial tradeoffs, even when the change is too small to veto. One pixel counts here.
fn visibility(before: &Tape, after: &Tape) -> Vec<Value> {
    let mut lost = std::collections::BTreeMap::<&str, Vec<usize>>::new();
    for (frame, (was, now)) in before.iter().zip(after).enumerate() {
        for (a, b) in was.iter().zip(now) {
            if a.visible_pixels > 0 && b.visible_pixels == 0 {
                lost.entry(&a.name).or_default().push(frame);
            }
        }
    }
    lost.into_iter().map(|(name, frames)| json!({"name":name,"frames":frames})).collect()
}

/// Compare counts only after requiring each new frame to preserve the old frame's readable subjects.
fn count(tape: &Tape) -> usize {
    tape.iter().map(|f| risks(f)).sum()
}

pub(crate) fn kept(before: &[Finding], after: &[Finding]) -> bool {
    let mut old = before.to_vec();
    after.iter().filter(|f| f.severity != Severity::Suggestion).all(|issue| {
        if let Some(at) = old.iter().position(|f| f == issue) {
            old.remove(at);
            true
        } else {
            false
        }
    })
}

/// Include the cut, the last frame and each boundary where an issue begins or ends.
/// Bound work on noisy clips. Native verification still covers every single frame.
fn probes(times: &[f32], base: &Tape) -> Vec<f32> {
    let step = times.len().div_ceil(10).max(1);
    let mut samples = vec![];
    for (i, &time) in times.iter().enumerate() {
        if i % step == 0
            || i + 1 == times.len()
            || (i > 0 && risks(&base[i]) != risks(&base[i - 1]) && samples.len() < 24)
        {
            samples.push(time);
        }
    }
    samples
}

struct Search<'a> {
    grid: Grid<'a>,
    folder: &'a Path,
    index: usize,
}

impl Search<'_> {
    fn frame(&self, stage: &Stage<'_>, at: f32, which: &str) -> Result<String, Fault> {
        let shot = &stage.scene().shots[self.index];
        let view = film::camera(stage, shot, at)?;
        let moment = stage.filmed(shot, at);
        let picture = clay(&moment, &view, self.grid.width, self.grid.height, self.grid.guide);
        let file = format!("{:03}-{which}.png", self.index + 1);
        fs::write(self.folder.join(&file), picture.png()?)?;
        Ok(file)
    }

    fn choose(&self, source: &mut Scene) -> Result<Value, Fault> {
        let guide = guided(source);
        let stage = Stage::new(&guide);
        let shot = &guide.shots[self.index];
        let times = film::times(&guide, shot).map(|t| shot.from + t).collect::<Vec<_>>();
        let base = tape(self.grid, &stage, shot, &times)?;
        let mut record = json!({"shot":shot.id,"before":summary(&base),"status":"unchanged"});
        let skip = if times.is_empty() {
            Some("no frames")
        } else if shot.rig.is_some() {
            Some("timed rig cues require manual camera adjustment")
        } else if shot.image.is_some() {
            Some("a painted plate depends on this camera")
        } else if !shot.allow.is_empty() {
            Some("the director allowed an exception")
        } else if count(&base) == 0 {
            Some("no measured framing risk")
        } else {
            None
        };
        if let Some(why) = skip {
            record["reason"] = json!(why);
            return Ok(record);
        }
        let mut trials = cameras::follow(&stage, shot, film::aspect(&guide));
        trials.extend(cameras::alternatives(shot, film::aspect(&guide)));
        if base.iter().flatten().any(|s| s.risks.contains(&Risk::FacingAway) || s.risks.contains(&Risk::FaceBlocked)) {
            trials.extend(cameras::dialogue(&stage, shot));
        }
        let samples = probes(&times, &base);
        let coarse = Grid::new(&guide, self.grid.guide, guide.picture[0].min(224), self.grid.watch)?;
        let reference = tape(coarse, &stage, shot, &samples)?;
        let mut ranked = trials
            .par_iter()
            .enumerate()
            .map(|(i, trial)| {
                let seen = tape(coarse, &stage, &trial.shot, &samples)?;
                let penalty = usize::from(!safe(&reference, &seen));
                let face = seen.iter().flatten().filter_map(|s| s.face_cosine).fold(1.0_f32, f32::min);
                let profile = usize::from(face < 0.34);
                Ok::<_, Fault>((count(&seen), penalty, profile, i))
            })
            .collect::<Result<Vec<_>, _>>()?;
        ranked.sort_unstable();
        let prior = lint(source);
        let mut log = vec![];
        let mut best: Option<(Scene, Tape, usize)> = None;
        for (_, _, _, i) in ranked.iter().copied().take(FINALISTS) {
            let trial = &trials[i];
            let mut proposal = source.clone();
            proposal.shots[self.index] = trial.shot.clone();
            let mut entry = json!({"change":trial.why});
            let findings = lint(&proposal);
            if !kept(&prior, &findings) {
                entry["findings"] = json!(findings);
                entry["rejected"] = json!("new or changed finding in the scene");
                log.push(entry);
                continue;
            }
            // A camera can change the automatic guide shape. Recompute it from the unmodified source.
            let new = guided(&proposal);
            let seen = tape(self.grid, &Stage::new(&new), &new.shots[self.index], &times)?;
            let total = count(&seen);
            entry["risk_count"] = json!(total);
            if !safe(&base, &seen) {
                entry["rejected"] = json!("lost a protected subject or introduced a new risk");
                if let Some((index, old, new)) = base.iter().zip(&seen).enumerate().find_map(|(index, (a, b))| {
                    a.iter().zip(b).find(|(old, new)| !new.preserves(old)).map(|(old, new)| (index, old, new))
                }) {
                    entry["regression"] = json!({"frame":index,"old":old,"new":new});
                }
            } else if total >= count(&base) {
                entry["rejected"] = json!("no improvement");
            } else if best.as_ref().is_none_or(|(_, b, _)| total < count(b)) {
                best = Some((proposal, seen, i));
            }
            log.push(entry);
            if best.as_ref().is_some_and(|(_, b, _)| count(b) == 0) {
                break;
            }
        }
        record["tested"] = json!(ranked.len());
        record["sample_times"] = json!(samples);
        record["finalists"] = json!(log);
        if let Some((proposal, seen, i)) = best {
            let frame =
                base.iter().zip(&seen).position(|(old, new)| risks(new) < risks(old)).ok_or("no changed frame")?;
            let time = times[frame];
            record["status"] = json!("changed");
            record["change"] = json!(trials[i].why);
            record["after"] = summary(&seen);
            record["lost_visibility"] = json!(visibility(&base, &seen));
            record["example"] = json!({"shot_frame":frame,"scene_s":time,
                "before":self.frame(&stage,time,"before")?,
                "after":self.frame(&Stage::new(&guided(&proposal)),time,"after")?});
            *source = proposal;
        } else {
            record["reason"] = json!("no safe improvement among the finalists");
        }
        Ok(record)
    }
}

fn preview(original: &Scene, candidate: &Scene, grid: Grid<'_>, folder: &Path, result: &Value) -> Result<(), Fault> {
    for (scene, name) in [(original, "before.mp4"), (candidate, "after.mp4")] {
        let path = folder.join(name);
        film::film(
            &[guided(scene)],
            path.to_str().ok_or("the preview path is not Unicode")?,
            film::For::Model(grid.guide, 0),
            None,
        )?;
    }
    // JSON embedded in a script must never terminate it, even for a user-authored shot name.
    let data = serde_json::to_string(result)?.replace('<', "\\u003c");
    let html = include_str!("compare.html").replace("__REPORT__", &data);
    fs::write(folder.join("index.html"), html)?;
    Ok(())
}

pub(crate) fn run(source: &str, folder: &Path, args: &[&str], out: &mut impl Write) -> Outcome {
    if stretch::split(source).1.is_some() {
        return Err("improve the whole scene before slicing it so that checks include both sides of each cut".into());
    }
    let original = crate::read(source)?;
    let mut scene = original.clone();
    let options = Options::read(&scene, args, true)?;
    let grid = options.grid(&scene)?;
    let baseline = print::drawn(&scene)?;
    fresh(folder)?;
    let mut report = vec![];
    let mut timeline = vec![];
    let mut offset = 0;
    for index in 0..scene.shots.len() {
        let shot = &scene.shots[index];
        let frames = film::frames(&scene, shot);
        timeline.push(json!({"shot":shot.id,"frames":frames,"first_frame":offset}));
        offset += frames;
        if options.includes(&scene.shots[index].id) {
            report.push(Search { grid, folder, index }.choose(&mut scene)?);
        }
    }
    let remaining = gate::open(&scene);
    let result = json!({"version":1,"scene":scene.id,"source":baseline,"candidate":print::drawn(&scene)?,
        "guide":format!("{:?}",grid.guide).to_lowercase(),"raster":scene.picture,"fps":scene.fps,
        "timeline":timeline,"shots":report,"preflight":remaining,"changed":report.iter().filter(|one|one["status"]=="changed").count()});
    snapshot::write(&scene, source, folder)?;
    let text = serde_json::to_string_pretty(&result)?;
    fs::write(folder.join("changes.json"), &text)?;
    if options.preview {
        preview(&original, &scene, grid, folder, &result)?;
    }
    writeln!(out, "{text}")?;
    Ok(ExitCode::SUCCESS)
}
