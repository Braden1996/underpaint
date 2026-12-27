//! Invalid annotations are diagnostics. Disagreement between valid intentions is a choice for the director.
use std::collections::BTreeSet;

use block_in_schema::{Preferences, Scene};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Problem {
    pub code: &'static str,
    pub path: String,
    pub message: String,
    pub fix: String,
}

fn problem(code: &'static str, path: String, message: &str, fix: &str) -> Problem {
    Problem { code, path, message: message.to_owned(), fix: fix.to_owned() }
}

fn styles(p: &Preferences, path: &str, found: &mut Vec<Problem>) {
    let Some(blend) = p.styles.as_ref().filter(|b| !b.is_empty()) else { return };
    let mut known = BTreeSet::new();
    let mut positive = false;
    for (i, item) in blend.iter().enumerate() {
        let weight = item.weight.unwrap_or(1.0);
        if !known.insert(item.name) {
            found.push(problem(
                "duplicate-profile",
                format!("{path}.styles[{i}].name"),
                "A profile is listed twice.",
                "Combine its weights into one entry.",
            ));
        }
        if !weight.is_finite() || weight < 0.0 {
            found.push(problem(
                "invalid-weight",
                format!("{path}.styles[{i}].weight"),
                "A weight must be finite and nonnegative.",
                "Use weight 1, or omit it.",
            ));
            return;
        }
        positive |= weight > 0.0;
    }
    if !positive {
        found.push(problem(
            "empty-blend",
            format!("{path}.styles"),
            "Every weight is zero.",
            "Give one profile a positive weight or clear the list with [].",
        ));
    }
}

/// Check all beat references even when advice will focus on a single moment.
pub fn validate(scene: &Scene) -> Vec<Problem> {
    let mut found = vec![];
    let Some(language) = &scene.film_language else { return found };
    let mut ids = BTreeSet::new();
    let person = |name: &str| scene.cast.iter().any(|p| p.id == name);
    let subject = |name: &str| person(name) || scene.props.iter().any(|p| p.id == name);
    styles(&language.preferences, "filmLanguage", &mut found);
    for (i, beat) in language.beats.iter().enumerate() {
        let path = format!("filmLanguage.beats[{i}]");
        if beat.id.trim().is_empty() || !ids.insert(&beat.id) {
            found.push(problem(
                "invalid-beat-id",
                format!("{path}.id"),
                "Each beat needs a unique, nonempty ID.",
                &format!("Give beat {} its own name.", i + 1),
            ));
        }
        if !beat.from.is_finite() || !beat.until.is_finite() || beat.from < 0.0 || beat.from >= beat.until {
            found.push(problem(
                "invalid-beat-time",
                format!("{path}.until"),
                "A beat needs two increasing times on the scene clock.",
                "Use a nonnegative from and a later until in seconds.",
            ));
        }
        if let Some(name) = beat.subject.as_deref().filter(|s| !subject(s)) {
            found.push(problem(
                "unknown-subject",
                format!("{path}.subject"),
                &format!("No person or prop named {name}."),
                "Use a cast or prop ID from this scene.",
            ));
        }
        if let Some(name) = beat.listener.as_deref().filter(|s| !person(s) || Some(*s) == beat.subject.as_deref()) {
            found.push(problem(
                "invalid-listener",
                format!("{path}.listener"),
                &format!("{name} cannot be the other person here."),
                "Name another cast member or omit listener.",
            ));
        }
        styles(&beat.preferences, &path, &mut found);
    }
    found
}
