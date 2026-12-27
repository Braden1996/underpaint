//! One continuous performance, with a jointly selected camera path over all its shots.
mod guard;
mod path;
#[cfg(test)]
mod tests;

use crate::coverage::Grid;
use crate::kinematics::{self, Check, Evidence};
use crate::meter::{Options, fresh};
use crate::motion::{self, Rehearsal};
use crate::{Fault, Outcome, film, stretch};
use block_in_lint::{Finding, guided, lint};
use block_in_motion::Stage;
use block_in_schema::{Action, Pace, Scene};
use serde_json::{Value, json};
use std::io::Write;
use std::path::Path;

#[derive(Clone)]
struct Plan {
    scene: Scene,
    changes: Vec<String>,
}

impl Plan {
    /// At a run-to-sprint handoff the sprint recording can be the better continuation.
    /// Keep one alternative with its original acceleration and braking beats.
    fn recorded_sprints(&self) -> Option<Self> {
        let mut spans = vec![];
        let mut run = false;
        for person in self.scene.cast.iter().filter(|p| self.scene.motion.stride.contains(&p.id)) {
            for action in &person.actions {
                if let Action::Walk { start, end, pace, .. } = action {
                    if *pace == Pace::Sprint {
                        spans.push([(start - 0.15).max(0.0), end + 0.15]);
                    } else if pace.runs() {
                        run = true;
                    }
                }
            }
        }
        if !run || spans.is_empty() {
            return None;
        }
        let mut plan = self.clone();
        plan.scene.motion.protect.extend(spans);
        plan.changes.push("Keep the original sprint and its entry and exit steps.".into());
        Some(plan)
    }

    /// Retain a portion of recorded motion if an otherwise promising stride introduces
    /// a knee pop, a floor strike or a long flight. A cut can revisit the same scene time.
    fn recover(&self, before: &Evidence, after: &Evidence) -> Option<Self> {
        if self.scene.motion.stride.is_empty() {
            return None;
        }
        let mut times = vec![];
        let clock = self
            .scene
            .shots
            .iter()
            .flat_map(|s| film::times(&self.scene, s).map(move |t| s.from + t))
            .collect::<Vec<_>>();
        for (key, trace) in &after.0 {
            if !matches!(key.check, Check::Snap | Check::Sink | Check::Flight | Check::Plant | Check::Slip)
                || !self.scene.motion.stride.contains(&key.who)
            {
                continue;
            }
            let old = before.0.get(key)?;
            let limit = key.check.limit();
            if trace.flags(limit) <= old.flags(limit) && trace.peak().1 <= old.peak().1.max(limit) {
                continue;
            }
            for (&frame, &v) in &trace.0 {
                if v > old.0.get(&frame).copied().unwrap_or_default().max(limit) {
                    times.push(*clock.get(frame)?);
                }
            }
        }
        if times.is_empty() {
            return None;
        }
        times.sort_by(f32::total_cmp);
        let mut result = self.clone();
        let mut ends: Vec<[f32; 2]> = vec![];
        for time in times {
            if let Some(last) = ends.last_mut()
                && time <= last[1] + 1.2
            {
                last[1] = time + 0.28;
            } else {
                ends.push([(time - 0.28).max(0.0), time + 0.28]);
            }
        }
        for [a, b] in ends {
            result.scene.motion.protect.push([a, b]);
            result.changes.push(format!(
                "Blend into the recorded gait from {a:.2} to {b:.2} s to avoid a pose or support fault."
            ));
        }
        Some(result)
    }
}

fn performances(base: &Scene, seed: &Rehearsal, beasts: &[String]) -> Vec<Plan> {
    let mut plans = vec![Plan { scene: base.clone(), changes: vec![] }];
    let cast = base
        .cast
        .iter()
        .filter(|person| {
            !base.motion.stride.contains(&person.id)
                && person.actions.iter().any(|a| matches!(a,Action::Walk{pace,..} if pace.runs()))
        })
        .map(|p| p.id.clone())
        .collect::<Vec<_>>();
    let mut actors = vec![Vec::new()];
    if !cast.is_empty() {
        actors.push(cast.clone());
        if cast.len() > 1 {
            actors.extend(cast.into_iter().take(4).map(|name| vec![name]));
        }
    }
    for mut runners in actors {
        runners.sort();
        for animal in [false, true] {
            if animal && beasts.is_empty() {
                continue;
            }
            let mut scene = seed.scene.clone();
            let mut changes = seed.changes.clone();
            if !runners.is_empty() && base.motion.stride.is_empty() {
                let mut spans = runners
                    .iter()
                    .flat_map(|who| seed.evidence.contacts(who))
                    .map(|(a, b)| [(a - 0.42).max(0.0), b + 0.42])
                    .collect::<Vec<_>>();
                spans.sort_by(|a, b| a[0].total_cmp(&b[0]));
                let mut merged: Vec<[f32; 2]> = vec![];
                for [a, b] in spans {
                    if let Some(last) = merged.last_mut()
                        && last[1] + 0.35 >= a
                    {
                        last[1] = last[1].max(b);
                    } else {
                        merged.push([a, b]);
                    }
                }
                for [a, b] in merged {
                    scene.motion.protect.push([a, b]);
                    changes.push(format!("Preserve the recorded stride around impacts from {a:.2} to {b:.2} s."));
                }
            }
            for name in &runners {
                scene.motion.stride.push(name.clone());
                if !scene.motion.feet.contains(name) {
                    scene.motion.feet.push(name.clone());
                }
                changes.push(format!("Coordinate {name}’s stride, pelvis, torso and arm swing."));
            }
            if animal {
                for name in beasts {
                    scene.motion.paws.push(name.clone());
                    changes.push(format!("Fit {name}’s four paw plants on the moving support."));
                }
            }
            if scene != *base {
                plans.push(Plan { scene, changes });
            }
        }
    }
    plans
}

struct Finalist {
    plan: Plan,
    score: f64,
    cuts: f64,
    body: f64,
}

impl Finalist {
    fn summary(&self) -> Value {
        json!({"total":self.score,"motion":self.body,"framing":self.score-self.cuts-self.body,"cuts":self.cuts})
    }
}

#[derive(Default)]
struct Search {
    trials: Vec<Value>,
    plans: Vec<Value>,
    candidates: Vec<Finalist>,
}

impl Search {
    fn rank(&mut self, plan: &Plan, grid: Grid<'_>, before: &Evidence, recover: bool) -> Result<(), Fault> {
        let guide = guided(&plan.scene);
        let stage = Stage::new(&guide);
        let measured = kinematics::measure(&stage, true)?;
        let body = guard::body_cost(&measured);
        if let Err(reason) = guard::physical(before, &measured, false) {
            self.trials.push(json!({"proposal":plan.changes,"rejected":reason,"motion":body}));
            if recover && let Some(local) = plan.recover(before, &measured) {
                return self.rank(&local, grid, before, false);
            }
            return Ok(());
        }
        let (paths, scores) = path::search(&stage, grid)?;
        self.plans.push(json!({"changes":plan.changes,"shots":scores,"paths":paths.len(),"motion":body}));
        for path in paths {
            let mut scene = plan.scene.clone();
            let mut changes = plan.changes.clone();
            for (shot, (camera, why)) in scene.shots.iter_mut().zip(path.choices) {
                if !why.is_empty() {
                    changes.push(format!("{} — {why}.", shot.id));
                    *shot = camera;
                }
            }
            self.candidates.push(Finalist {
                plan: Plan { scene, changes },
                score: body + path.score,
                body,
                cuts: path.cuts,
            });
        }
        Ok(())
    }
}

struct Verify<'a> {
    options: &'a Options,
    evidence: &'a Evidence,
    findings: &'a [Finding],
    tape: &'a crate::improve::Tape,
}

impl Verify<'_> {
    fn check(&self, plan: &Plan) -> Result<Result<(Rehearsal, Value), String>, Fault> {
        let scene = &plan.scene;
        let evidence = kinematics::measure(&Stage::new(&guided(scene)), true)?;
        if let Err(reason) = guard::physical(self.evidence, &evidence, true) {
            return Ok(Err(reason));
        }
        let findings = lint(scene);
        if let Err(reason) = guard::findings(scene, self.findings, &findings) {
            return Ok(Err(reason));
        }
        let frames = motion::picture(scene, self.options)?;
        if let Err(reason) = guard::picture(self.tape, &frames) {
            return Ok(Err(reason));
        }
        Ok(Ok((
            Rehearsal { scene: scene.clone(), findings, evidence, changes: plan.changes.clone(), trials: vec![] },
            guard::summary(&frames),
        )))
    }
}

pub(crate) fn run(source: &str, folder: &Path, args: &[&str], out: &mut impl Write) -> Outcome {
    if stretch::split(source).1.is_some() || args.contains(&"--shot") || args.contains(&"--watch") {
        return Err("optimize an entire scene with its original clock and subjects".into());
    }
    let scene = crate::read(source)?;
    let options = Options::read(&scene, args, true)?;
    options.grid(&scene)?;
    fresh(folder)?;
    let grid = Grid::new(&scene, options.guide, scene.picture[0].min(224), &[])?;
    let guide = guided(&scene);
    let stage = Stage::new(&guide);
    let before = kinematics::measure(&stage, true)?;
    let findings = lint(&scene);
    let seed = Rehearsal::seed(&scene, &kinematics::measure(&stage, false)?, &findings)?;
    let beasts = stage
        .beasts()
        .filter(|name| !scene.motion.paws.iter().any(|id| id == name))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mut search = Search { trials: seed.trials.clone(), ..Search::default() };
    let mut plans = performances(&scene, &seed, &beasts);
    if scene.motion.stride.is_empty()
        && let Some(mixed) = plans
            .iter()
            .max_by_key(|p| p.scene.motion.stride.len() + p.scene.motion.paws.len())
            .and_then(Plan::recorded_sprints)
    {
        plans.push(mixed);
    }
    for plan in &plans {
        search.rank(plan, grid, &before, scene.motion.stride.is_empty())?;
    }
    search.candidates.sort_by(|a, b| a.score.total_cmp(&b.score));
    let original = search.candidates.iter().find(|c| c.plan.changes.is_empty()).ok_or("no complete reference path")?;
    let tape = motion::picture(&scene, &options)?;
    let verify = Verify { options: &options, evidence: &before, findings: &findings, tape: &tape };
    let mut trial = Rehearsal {
        scene: scene.clone(),
        findings: findings.clone(),
        evidence: before.clone(),
        changes: vec![],
        trials: vec![],
    };
    let mut accepted = original;
    let mut coverage = guard::summary(&tape);
    let mut tried = 0;
    for candidate in search.candidates.iter().filter(|c| c.score + 0.002 < original.score).take(16) {
        tried += 1;
        match verify.check(&candidate.plan)? {
            Ok((result, summary)) => {
                trial = result;
                coverage = summary;
                accepted = candidate;
                break;
            }
            Err(reason) => search
                .trials
                .push(json!({"proposal":candidate.plan.changes,"rejected":reason,"cost":candidate.summary()})),
        }
    }
    let detail = json!({"performances":plans.len(),"paths":search.candidates.len(),"verified":tried,
        "grid":[grid.width,grid.height],"plans":search.plans,"before":original.summary(),"after":accepted.summary(),
        "coverage":{"before":guard::summary(&tape),"after":coverage}});
    trial.trials = search.trials;
    motion::save(&scene, source, folder, &options, &before, &trial, false, Some(detail), out)
}
