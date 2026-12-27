//! Offline motion rehearsal. Contact and path repairs are persisted in the same scene used by pack.
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use block_in_lint::{Finding, Rule, guided, lint};
use block_in_motion::Stage;
use block_in_schema::Scene;
use serde_json::{Value, json};

use crate::improve::{Tape, kept, tape};
use crate::kinematics::{Check, Evidence, inspect};
use crate::meter::{Options, fresh};
use crate::{Fault, Outcome, film, horizon, print, snapshot, stretch};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Edit {
    Feet(String),
    Hands,
    Track(String, Check),
    Camera(usize),
}

impl Edit {
    fn targets(metrics: &Evidence) -> BTreeSet<Self> {
        metrics
            .concerns()
            .filter_map(|k| {
                Some(match k.check {
                    Check::Plant | Check::Slip => Self::Feet(k.who.clone()),
                    Check::Contact => Self::Hands,
                    Check::Drive | Check::Floor => Self::Track(k.who.clone(), k.check),
                    Check::Roll => Self::Camera(k.shot),
                    Check::Paw | Check::Skid | Check::Dig | Check::Flight | Check::Snap | Check::Sink | Check::Pole => {
                        return None;
                    }
                })
            })
            .collect()
    }

    fn propose(
        &self,
        source: &Scene,
        findings: &[Finding],
        before: &Evidence,
        attempt: usize,
    ) -> Option<(Scene, String)> {
        let mut next = source.clone();
        let description = match self {
            Self::Feet(id) if !source.motion.feet.contains(id) => {
                next.motion.feet.push(id.clone());
                format!("Steady {id}’s planted feet on their local floor.")
            }
            Self::Hands if !source.motion.hands => {
                next.motion.hands = true;
                "Bring free hands closer to their scripted grasp points.".to_owned()
            }
            Self::Track(id, check) => {
                let prop = next.props.iter_mut().find(|p| p.id == *id)?;
                let mut events = source.causes.iter().map(|c| c.at).collect::<Vec<_>>();
                let pad = [0.0, 0.15, 0.35][attempt];
                for (start, end) in before.contacts(id) {
                    events.extend([start - pad, end + pad]);
                    events.extend(prop.moves.iter().map(|k| k.time).filter(|t| (start - pad..=end + pad).contains(t)));
                }
                let count = crate::easing::ease(&mut prop.moves, *check, &events, source);
                if count == 0 {
                    return None;
                }
                format!("Ease {count} position keys on {id} while preserving stops and event times.")
            }
            Self::Camera(i)
                if findings.iter().any(|f| {
                    f.rule == Rule::SeemsToFloat
                        && source.shots[*i].from <= f.at
                        && f.at < source.shots[*i].from + source.shots[*i].seconds
                }) =>
            {
                if attempt == 0 {
                    next = horizon::level(source, *i)?;
                    format!("Follow the turning floor with the camera roll in {}.", source.shots[*i].id)
                } else {
                    let (factor, share) = [(1.0, 1.0), (0.87, 1.0), (0.92, 0.8), (0.84, 0.65)][attempt - 1];
                    next = horizon::framed(source, *i, factor, share)?;
                    format!(
                        "Roll with the floor and reframe the cast in {} (lens factor {factor}, roll share {share}).",
                        source.shots[*i].id
                    )
                }
            }
            Self::Feet(_) | Self::Hands | Self::Camera(_) => return None,
        };
        Some((next, description))
    }
}

pub(crate) fn picture(scene: &Scene, opts: &Options) -> Result<Tape, Fault> {
    let drawn = guided(scene);
    let stage = Stage::new(&drawn);
    let grid = opts.grid(&drawn)?;
    let mut frames = Vec::new();
    for shot in &drawn.shots {
        let times = film::times(&drawn, shot).map(|t| t + shot.from).collect::<Vec<_>>();
        frames.extend(tape(grid, &stage, shot, &times)?);
    }
    Ok(frames)
}

fn protects(old: &Tape, new: &Tape) -> Result<(), String> {
    if old.len() != new.len() {
        return Err("the duration changed".into());
    }
    for (i, (a, b)) in old.iter().zip(new).enumerate() {
        if a.len() != b.len() {
            return Err(format!("subjects changed at frame {i}"));
        }
        for (was, now) in a.iter().zip(b) {
            if !now.preserves(was) {
                return Err(format!(
                    "{} at frame {i}: {:?} to {:?}, {} to {} visible pixels",
                    was.name, was.risks, now.risks, was.visible_pixels, now.visible_pixels
                ));
            }
        }
    }
    Ok(())
}

pub(crate) struct Rehearsal {
    pub scene: Scene,
    pub findings: Vec<Finding>,
    pub evidence: Evidence,
    pub changes: Vec<String>,
    pub trials: Vec<Value>,
}

impl Rehearsal {
    /// Seed the joint search with local contact and propulsion repairs. The search supplies
    /// its own camera alternatives and verifies the combined result at native resolution.
    pub(crate) fn seed(source: &Scene, before: &Evidence, findings: &[Finding]) -> Result<Self, Fault> {
        let mut trial = Self {
            scene: source.clone(),
            findings: findings.to_vec(),
            evidence: before.clone(),
            changes: vec![],
            trials: vec![],
        };
        let mut edits = Edit::targets(before);
        edits.retain(|e| !matches!(e, Edit::Camera(_)));
        trial.adjust(&edits, None)?;
        Ok(trial)
    }

    fn adjust(&mut self, edits: &BTreeSet<Edit>, guard: Option<(&Tape, &Options)>) -> Result<(), Fault> {
        for edit in edits {
            if let Edit::Camera(index) = edit
                && let Some(shot) = self.scene.shots.get(*index).filter(|shot| shot.rig.is_some())
            {
                self.trials.push(json!({"proposal":format!("Reframe {}", shot.id),
                    "rejected":"timed rig cues require manual camera adjustment"}));
                continue;
            }
            let attempts = match edit {
                Edit::Camera(_) if guard.is_some() => 5,
                Edit::Track(id, _) if self.evidence.contacts(id).next().is_some() => 3,
                Edit::Camera(_) | Edit::Track(..) | Edit::Feet(_) | Edit::Hands => 1,
            };
            for attempt in 0..attempts {
                let Some((candidate, why)) = edit.propose(&self.scene, &self.findings, &self.evidence, attempt) else {
                    continue;
                };
                let next = inspect(&guided(&candidate))?;
                if let Err(reason) = next.improves(&self.evidence) {
                    self.trials.push(json!({"proposal":why,"rejected":reason}));
                    continue;
                }
                let findings = lint(&candidate);
                if !kept(&self.findings, &findings) {
                    self.trials.push(json!({"proposal":why,"rejected":"new or changed scene finding"}));
                    continue;
                }
                if let Some((tape, options)) = guard
                    && let Err(reason) = protects(tape, &picture(&candidate, options)?)
                {
                    self.trials.push(json!({"proposal":why,"rejected":reason}));
                    continue;
                }
                self.changes.push(why);
                self.findings = findings;
                self.scene = candidate;
                self.evidence = next;
                break;
            }
        }
        Ok(())
    }
}

pub(crate) fn run_trials(
    source: &Scene,
    opts: &Options,
    before: &Evidence,
    check_only: bool,
) -> Result<Rehearsal, Fault> {
    let findings = lint(source);
    let initial = || Rehearsal {
        scene: source.clone(),
        findings: findings.clone(),
        evidence: before.clone(),
        changes: vec![],
        trials: vec![],
    };
    let mut trial = initial();
    if check_only {
        return Ok(trial);
    }
    let edits = Edit::targets(before);
    trial.adjust(&edits, None)?;
    if !trial.changes.is_empty() {
        let baseline = picture(source, opts)?;
        if let Err(why) = protects(&baseline, &picture(&trial.scene, opts)?) {
            // A bad change must not prevent independent fixes to the rest of the performance.
            let mut fallback = initial();
            fallback.trials.push(json!({"proposal":trial.changes,"rejected":why}));
            fallback.adjust(&edits, Some((&baseline, opts)))?;
            return Ok(fallback);
        }
    }
    Ok(trial)
}

pub(crate) fn run(source: &str, folder: &Path, args: &[&str], out: &mut impl Write) -> Outcome {
    if stretch::split(source).1.is_some() || args.contains(&"--shot") || args.contains(&"--watch") {
        return Err("rehearse the full scene and its actual support tracks".into());
    }
    let original = crate::read(source)?;
    let flags = args.iter().copied().filter(|a| *a != "--check-only").collect::<Vec<_>>();
    let options = Options::read(&original, &flags, true)?;
    options.grid(&original)?;
    fresh(folder)?;
    let before = inspect(&guided(&original))?;
    let check_only = args.contains(&"--check-only");
    let trial = run_trials(&original, &options, &before, check_only)?;
    save(&original, source, folder, &options, &before, &trial, check_only, None, out)
}

#[expect(
    clippy::too_many_arguments,
    reason = "both commands export the same measured film, optional search and preview"
)]
pub(crate) fn save(
    original: &Scene,
    source: &str,
    folder: &Path,
    options: &Options,
    before: &Evidence,
    trial: &Rehearsal,
    check_only: bool,
    search: Option<Value>,
    out: &mut impl Write,
) -> Outcome {
    let mut offset = 0;
    let mut timeline = vec![];
    for shot in &original.shots {
        let frames = film::frames(original, shot);
        timeline.push(json!({"shot":shot.id,"first_frame":offset,"frames":frames,"from":shot.from}));
        offset += frames;
    }
    let mut report = json!({"scene":original.id,"version":1,"fps":original.fps,"frames":offset,"timeline":timeline,
        "guide":format!("{:?}",options.guide).to_lowercase(),"raster":original.picture,"check_only":check_only,
        "source":print::drawn(original)?,"candidate":print::drawn(&trial.scene)?,
        "changes":trial.changes,"trials":trial.trials,"metrics":before.report(original,&trial.evidence),
        "support":before.support(original,&trial.evidence),
        "protected_contacts":before.interactions(), "findings":trial.findings});
    let file_name = if let Some(detail) = search {
        report["search"] = detail;
        "sequence.json"
    } else {
        "motion.json"
    };
    snapshot::write(&trial.scene, source, folder)?;
    let text = serde_json::to_string_pretty(&report)?;
    fs::write(folder.join(file_name), &text)?;
    if options.preview {
        for (scene, name) in [(original, "before"), (&trial.scene, "after")] {
            let drawn = [guided(scene)];
            let render = |suffix: &str, guide| -> Result<(), Fault> {
                let file = folder.join(format!("{name}{suffix}.mp4"));
                let path = file.to_str().ok_or("the preview path is not Unicode")?;
                let count = film::film(&drawn, path, film::For::Model(guide, 0), None)?;
                if count != offset {
                    return Err("preview and measurement frame counts differ".into());
                }
                Ok(())
            };
            render("", options.guide)?;
            if report.get("search").is_some() && options.guide == block_in_draw::Guide::Plain {
                render("-jointed", block_in_draw::Guide::Jointed)?;
            }
        }
        let data = serde_json::to_string(&report)?.replace('<', "\\u003c");
        fs::write(
            folder.join("index.html"),
            include_str!("motion.html").replace("motion.json", file_name).replace("__REPORT__", &data),
        )?;
    }
    writeln!(out, "{text}")?;
    Ok(ExitCode::SUCCESS)
}
