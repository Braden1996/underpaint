//! The cheap authoring loop. Only an explicit preview may draw or write a scene.
mod action;
mod preview;
#[cfg(test)]
mod tests;
mod types;
mod watch;

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use block_in_lint::{Finding, Rule, Severity};
use block_in_motion::Stage;
use block_in_schema::Scene;
use serde::Serialize;
use serde_json::{Value, json};

use crate::{Fault, Outcome, read, sounds, stretch};
use types::{Compiler, Mode};
use watch::Revision;

#[derive(Default)]
struct Options<'a> {
    beat: Option<&'a str>,
    types: Mode,
    json: bool,
    watch: bool,
    explore: bool,
    preview: Option<&'a Path>,
}

impl<'a> Options<'a> {
    fn parse(words: &[&'a str]) -> Result<Self, Fault> {
        let mut args = words.iter().copied();
        let mut options = Self::default();
        while let Some(word) = args.next() {
            match word {
                "--beat" => options.beat = Some(args.next().ok_or("name a beat after --beat")?),
                "--json" => options.json = true,
                "--watch" => options.watch = true,
                "--explore" => options.explore = true,
                "--preview" => {
                    options.preview = Some(Path::new(args.next().ok_or("choose a new folder for --preview")?));
                }
                "--types" => {
                    options.types = match args.next() {
                        Some("auto") => Mode::Auto,
                        Some("off") => Mode::Off,
                        Some("required") => Mode::Required,
                        _ => return Err("use --types auto, required or off".into()),
                    };
                }
                _ => return Err(format!("unknown option {word}. Run underpaint help for suggest options").into()),
            }
        }
        if options.preview.is_some() && (options.watch || !options.explore) {
            return Err("use --preview with --explore on a single revision. Omit --watch".into());
        }
        Ok(options)
    }
}

/// Structural faults reach check and production gates. Taste never enters a finding.
pub(crate) fn checked(scene: &Scene) -> Vec<Finding> {
    inspect(scene).0
}

pub(crate) fn inspect(scene: &Scene) -> (Vec<Finding>, Option<Stage<'_>>) {
    let (mut found, stage) = block_in_lint::inspect(scene);
    for problem in block_in_language::validate(scene) {
        let beat = scene.film_language.as_ref().and_then(|language| {
            language.beats.iter().enumerate().find(|(i, _)| problem.path.contains(&format!("beats[{i}]")))
        });
        found.push(Finding {
            rule: Rule::InvalidBeat,
            severity: Severity::Error,
            who: problem.path,
            at: beat.map_or(0.0, |(_, b)| b.from),
            measured: None,
            limit: None,
            message: format!("{}: {}", problem.code, problem.message),
            fix: problem.fix,
        });
    }
    (found, stage)
}

#[derive(Serialize)]
struct Pass {
    version: u8,
    scene: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    fingerprint: Option<String>,
    status: u8,
    types: &'static str,
    diagnostics: Vec<Value>,
    #[serde(flatten)]
    direction: block_in_language::Report,
    #[serde(skip_serializing_if = "Option::is_none")]
    preview: Option<Value>,
}

/// Serialize the report directly in both modes. A detour through Value promotes every f32 to f64.
#[derive(Serialize)]
struct Envelope<'a> {
    version: u8,
    revision: u64,
    fingerprint: String,
    report: &'a Pass,
}

impl Pass {
    fn start(source: &str) -> Self {
        Self {
            version: 1,
            scene: source.to_owned(),
            fingerprint: None,
            status: 0,
            types: "notApplicable",
            diagnostics: Vec::new(),
            preview: None,
            direction: block_in_language::Report::default(),
        }
    }

    fn fail(&mut self, message: &str) {
        self.status = 2;
        self.diagnostics.push(json!({"code":"setup","message":message}));
    }

    fn prepare(&mut self, source: &str, options: &Options<'_>, compiler: &mut Compiler) -> Result<(), Fault> {
        if stretch::split(source).1.is_some() || Path::new(source).is_dir() {
            return Err("choose a whole scene file. Use --beat to focus on part of the performance".into());
        }
        let check = compiler.check(source, options.types).inspect_err(|_| self.types = "unavailable")?;
        self.types = check.state;
        self.status = check.status;
        self.diagnostics = check.diagnostics;
        Ok(())
    }

    fn analyse(&mut self, source: &str, options: &Options<'_>) -> Result<(), Fault> {
        let scene = read(source)?;
        self.scene.clone_from(&scene.id);
        self.fingerprint = Some(crate::print::hash(&block_in_schema::to_json(&scene)?));
        let (found, stage) = inspect(&scene);
        for issue in &found {
            let mut diagnostic = serde_json::to_value(issue)?;
            diagnostic["code"] = json!(issue.rule.name());
            if issue.rule == Rule::InvalidBeat {
                diagnostic["path"] = json!(issue.who);
            }
            self.diagnostics.push(diagnostic);
        }
        let mut said = Vec::new();
        let allowed = sounds::check(&scene, source, &mut said)?;
        if !said.is_empty() {
            self.diagnostics.push(json!({"code":"sound","message":String::from_utf8_lossy(&said).trim()}));
        }
        if !allowed || found.iter().any(|f| f.severity == Severity::Error) {
            self.status = 1;
            return Ok(());
        }
        if let Some(id) = options.beat
            && !scene.film_language.as_ref().is_some_and(|l| l.beats.iter().any(|b| b.id == id))
        {
            return Err(format!("no beat named {id}. Choose an id in filmLanguage.beats or omit --beat").into());
        }
        if let Some(stage) = stage {
            self.direction = block_in_language::suggest_staged(&stage, options.beat, options.explore);
        }
        if let Some(folder) = options.preview {
            self.preview = Some(preview::write(source, &scene, &self.direction, folder)?);
        }
        Ok(())
    }

    fn tell(&self, out: &mut impl Write) -> Result<(), Fault> {
        writeln!(out, "{} · types {} · status {}", self.scene, self.types, self.status)?;
        for item in &self.diagnostics {
            if let Some(file) = item["file"].as_str() {
                write!(out, "{file}({},{}) ", item["line"], item["column"])?;
            }
            if let Some(who) = item["who"].as_str() {
                write!(out, "{who} at {} s · ", item["at"])?;
            }
            writeln!(
                out,
                "{}  {}",
                item["code"].as_str().unwrap_or_default(),
                item["message"].as_str().unwrap_or_default()
            )?;
            if let Some(fix) = item["fix"].as_str() {
                writeln!(out, "  {fix}")?;
            }
        }
        for beat in &self.direction.observations {
            for mark in &beat.contacts {
                writeln!(
                    out,
                    "{} · {} and {} · {} at {:.3} s (frame {}) · in view {}/{}",
                    beat.beat,
                    mark.who,
                    mark.with,
                    mark.kind,
                    mark.first_time,
                    mark.first_frame,
                    mark.in_view,
                    mark.samples
                )?;
                if let (Some(gap), Some(at)) = (mark.maximum_gap_metres, mark.maximum_gap_at) {
                    writeln!(
                        out,
                        "  Largest sampled grip gap {:.1} cm at {at:.3} s. Inspect the jointed guide.",
                        gap * 100.0
                    )?;
                }
            }
        }
        for item in &self.direction.advice {
            let [start, end] = item.scene_seconds;
            let subject = item.subject.as_deref().unwrap_or("scene");
            writeln!(
                out,
                "{} · {subject} · {start:.2}–{end:.2} s\n  {}\n  {}\n  {}",
                item.beat, item.reason, item.attempt, item.tradeoff
            )?;
        }
        for item in &self.direction.alternatives {
            writeln!(out, "{} · {} · {}", item.id, item.gain, item.cost)?;
        }
        for reason in &self.direction.skipped {
            writeln!(out, "  {reason}")?;
        }
        if let Some(preview) = &self.preview {
            writeln!(out, "Comparison: {}", preview["index"])?;
        }
        Ok(())
    }
}

pub(crate) fn run(source: &str, words: &[&str], out: &mut impl Write) -> Outcome {
    let options = match Options::parse(words) {
        Ok(options) => options,
        Err(e) if words.contains(&"--json") => {
            let mut pass = Pass::start(source);
            pass.fail(&e.to_string());
            writeln!(out, "{}", serde_json::to_string(&pass)?)?;
            return Ok(ExitCode::from(2));
        }
        Err(e) => return Err(e),
    };
    let mut compiler = Compiler::default();
    let mut revision = 0_u64;
    let mut before = options.watch.then(|| Revision::read(source, &compiler.dependencies));
    loop {
        let mut pass = Pass::start(source);
        if let Err(error) = pass.prepare(source, &options, &mut compiler) {
            pass.fail(&error.to_string());
        }
        // A compiler may discover more inputs, or a save may arrive while it runs.
        // Stabilise that revision before executing the author's script, which can have side effects.
        if let Some(previous) = &before
            && pass.types == "passed"
        {
            let now = Revision::read(source, &compiler.dependencies);
            if previous.stale(&now) {
                before = Some(now);
                continue;
            }
        }
        if pass.status == 0
            && let Err(error) = pass.analyse(source, &options)
        {
            pass.fail(&error.to_string());
        }
        if let Some(previous) = &before {
            let now = Revision::read(source, &compiler.dependencies);
            if previous.stale(&now) {
                before = Some(now);
                continue;
            }
            revision += 1;
            if options.json {
                let envelope = Envelope { version: 1, revision, fingerprint: now.fingerprint(), report: &pass };
                writeln!(out, "{}", serde_json::to_string(&envelope)?)?;
            } else {
                writeln!(out, "\nRevision {revision}")?;
                pass.tell(out)?;
            }
            out.flush()?;
            before = Some(now.wait(source, &compiler.dependencies));
        } else {
            if options.json {
                writeln!(out, "{}", serde_json::to_string(&pass)?)?;
            } else {
                pass.tell(out)?;
            }
            return Ok(ExitCode::from(pass.status));
        }
    }
}
