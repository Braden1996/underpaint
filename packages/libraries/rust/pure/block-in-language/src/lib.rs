//! Suggestions for the director. Nothing here changes a scene or approves a take.

mod action;
mod catalogue;
mod compare;
mod notes;
mod observations;
mod plans;
mod speech;
#[cfg(test)]
mod tests;
mod validate;

pub use action::{Contact, action_tracks};
pub use catalogue::catalogue;
pub use compare::Alternative;
pub use compare::dialogue::dialogue_shift;
pub use compare::implicit::shared_approach;
pub use compare::reaction::reaction_split;
pub use notes::Advice;
pub use observations::{Observation, ProjectionStats};
pub use plans::recut_constraint;
pub use validate::{Problem, validate};

use std::collections::{BTreeMap, BTreeSet};

use block_in_facts::occurrences;
use block_in_motion::Stage;
use block_in_schema::{Beat, FilmLanguage, Scene};
use serde::Serialize;

#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub advice: Vec<Advice>,
    pub observations: Vec<Observation>,
    pub alternatives: Vec<Alternative>,
    pub skipped: Vec<String>,
}

#[derive(Debug)]
struct Intent {
    beat: Beat,
    origins: BTreeMap<String, String>,
    conflicts: BTreeSet<&'static str>,
}

impl Intent {
    fn resolve(language: &FilmLanguage, one: &Beat) -> Self {
        let mut preferences = language.preferences.clone();
        let mut origins = language.origins.clone();
        if origins.is_empty() {
            preferences.overlay(&language.preferences, "scene", &mut origins);
        }
        preferences.overlay(&one.preferences, "beat", &mut origins);
        let mut conflicts = BTreeSet::new();
        let overlaps = |b: &&Beat| b.from.max(one.from) < b.until.min(one.until);
        for other in language.beats.iter().filter(overlaps).filter(|b| b.id != one.id) {
            macro_rules! abstain {
                ($field:ident) => {
                    if other.preferences.$field.is_some() && other.preferences.$field != one.preferences.$field {
                        if one.preferences.$field.is_some() {
                            conflicts.insert(stringify!($field));
                        }
                        preferences.$field = None;
                        origins.remove(stringify!($field));
                    }
                };
            }
            abstain!(styles);
            abstain!(genre);
            abstain!(rhythm);
            abstain!(motion);
            abstain!(variation);
            if other.subject == one.subject {
                abstain!(attention);
                abstain!(viewpoint);
            }
        }
        Self { beat: Beat { preferences, ..one.clone() }, origins, conflicts }
    }
}

/// Optional creative advice. The caller reports validation errors separately.
/// The default tries one local repair. Exploration compares edits on the same performance.
pub fn suggest(scene: &Scene, beat: Option<&str>, explore: bool) -> Report {
    if scene.shots.is_empty() || !validate(scene).is_empty() {
        return Report::default();
    }
    suggest_staged(&Stage::new(scene), beat, explore)
}

/// Use a performance already solved by the structural checks for this revision.
pub fn suggest_staged(stage: &Stage<'_>, beat: Option<&str>, explore: bool) -> Report {
    let scene = stage.scene();
    let mut report = Report::default();
    if !validate(scene).is_empty() {
        return report;
    }
    let mut intents: Vec<_> = scene
        .film_language
        .iter()
        .flat_map(|language| language.beats.iter().map(|b| Intent::resolve(language, b)))
        .collect();
    intents.sort_by(|a, b| a.beat.from.total_cmp(&b.beat.from).then(a.beat.id.cmp(&b.beat.id)));
    let visits = occurrences(scene);
    let blocked = speech::review(stage, &visits, &intents, beat, &mut report);
    let mut conflicts = BTreeSet::new();
    let mut focus = None;
    let mut previous = None;
    let mut complete = true;
    for (index, intent) in intents.iter().enumerate() {
        if beat.is_some_and(|name| name != intent.beat.id)
            && beat.is_some_and(|name| intents.get(index + 1).is_none_or(|n| n.beat.id != name))
        {
            continue;
        }
        if report.observations.len() >= 24 {
            report.skipped.push("Projection budget reached. Select a shorter interval with --beat.".to_owned());
            complete = false;
            break;
        }
        let observation = observations::observe(stage, &visits, intent);
        if beat.is_none_or(|name| name == intent.beat.id) {
            for axis in &intent.conflicts {
                if conflicts.insert(*axis) {
                    report.advice.push(notes::conflict(&intent.beat, axis));
                }
            }
            if let Some(reason) = &observation.unknown {
                report.skipped.push(format!("{}: {reason}", intent.beat.id));
                complete = false;
            } else {
                notes::review(intent, &observation, previous.as_ref(), &mut report.advice);
                if focus.is_none() && (beat.is_some() || report.advice.iter().any(|n| n.beat == intent.beat.id)) {
                    focus = Some(index);
                }
            }
            report.observations.push(observation.clone());
        }
        previous = Some(observation);
    }
    report.advice.truncate(3);
    if !complete {
        return report;
    }
    if let Some(line) = &blocked {
        compare::angle::repair(stage, &intents, line, explore, &mut report);
    } else if !intents.is_empty()
        && (explore || focus.is_some())
        && let Some(index) = focus.or_else(|| beat.is_none().then_some(0))
    {
        compare::explore(stage, &intents, index, explore, &mut report);
    }
    if beat.is_none() && report.advice.is_empty() && report.alternatives.is_empty() {
        compare::implicit::review(stage, &visits, &intents, explore, &mut report);
    }
    report
}
