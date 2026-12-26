//! Every name points at something that is in the scene.

use std::collections::BTreeSet;

use block_in_schema::{Action, Scene};

use crate::{Finding, Rule, Severity};

pub(crate) fn check(scene: &Scene) -> Vec<Finding> {
    let mut names = BTreeSet::new();
    let mut found = Vec::new();
    let props = scene.props.iter().map(|prop| prop.id.as_str());
    for name in props.chain(scene.cast.iter().map(|person| person.id.as_str())) {
        if !names.insert(name) {
            found.push(finding(Rule::DuplicateName, name, 0.0, format!("two things are named \"{name}\""), {
                format!("rename one of them, for example \"{name}-2\"")
            }));
        }
    }
    let mut point = |who: &str, at: f32, name: &str| {
        if !names.contains(name) {
            let fix = nearest(&names, name)
                .map_or_else(|| format!("add \"{name}\" to the scene"), |near| format!("write \"{near}\""));
            found.push(finding(Rule::UnknownName, who, at, format!("nothing is named \"{name}\""), fix));
        }
    };
    for (who, on) in scene.props.iter().filter_map(|prop| Some((&prop.id, prop.on.as_ref()?))) {
        point(who, 0.0, on);
    }
    for person in &scene.cast {
        if let Some(on) = &person.on {
            point(&person.id, 0.0, on);
        }
        for action in &person.actions {
            match action {
                Action::Walk { .. }
                | Action::Stunt { .. }
                | Action::Turn { .. }
                | Action::Say { to: None, .. }
                | Action::Act { .. }
                | Action::Pose { on: None, .. } => {}
                Action::Say { to: Some(at), start, .. }
                | Action::Look { at, start, .. }
                | Action::Reach { at, start, .. }
                | Action::Strike { at, start, .. }
                | Action::Hold { prop: at, start, .. }
                | Action::Open { prop: at, start, .. }
                | Action::Change { prop: at, start, .. }
                | Action::Pose { on: Some(at), start, .. } => point(&person.id, *start, at),
                Action::Give { prop, to, start, .. } => {
                    point(&person.id, *start, prop);
                    point(&person.id, *start, to);
                }
            }
        }
    }
    for cause in &scene.causes {
        for name in cause.by.iter().chain(&cause.of).chain(&cause.answers) {
            point(&cause.id, cause.at, name);
        }
    }
    for blur in &scene.blurs {
        for name in &blur.of {
            point("blurs", blur.start, name);
        }
    }
    for detail in &scene.guide {
        for name in &detail.of {
            point("guide", 0.0, name);
        }
    }
    for sound in &scene.sounds {
        if let Some(of) = &sound.of {
            point(sound.caption.as_deref().unwrap_or("sound"), sound.start, of);
        }
    }
    for shot in &scene.shots {
        point(&shot.id, shot.from, &shot.of);
        for name in shot.over.iter().chain(&shot.toward) {
            point(&shot.id, shot.from, name);
        }
        for name in &shot.without {
            point(&shot.id, shot.from, name);
        }
    }
    for expect in &scene.expect {
        for name in expect.names() {
            point("expect", 0.0, name);
        }
    }
    let causes: BTreeSet<&str> = scene.causes.iter().map(|cause| cause.id.as_str()).collect();
    let waits = scene.props.iter().filter_map(|prop| Some((&prop.id, prop.body.as_ref()?.until.as_ref()?)));
    let follows = scene.causes.iter().filter_map(|cause| Some((&cause.id, cause.after.as_ref()?)));
    for (who, name) in waits.chain(follows).filter(|(_, name)| !causes.contains(name.as_str())) {
        let fix = nearest(&causes, name)
            .map_or_else(|| format!("add a cause \"{name}\""), |near| format!("write \"{near}\""));
        found.push(finding(Rule::UnknownName, who, 0.0, format!("no cause is named \"{name}\""), fix));
    }
    let shots: BTreeSet<&str> = scene.shots.iter().map(|shot| shot.id.as_str()).collect();
    let expects = scene.expect.iter().filter_map(block_in_schema::Expect::shot).map(|name| ("expect", name));
    let details = scene.guide.iter().filter_map(|one| Some(("guide", one.shot.as_deref()?)));
    for (who, name) in expects.chain(details).filter(|(_, name)| !shots.contains(name)) {
        let fix =
            nearest(&shots, name).map_or_else(|| format!("add a shot \"{name}\""), |near| format!("write \"{near}\""));
        found.push(finding(Rule::UnknownName, who, 0.0, format!("no shot is named \"{name}\""), fix));
    }
    found
}

fn finding(rule: Rule, who: &str, at: f32, message: String, fix: String) -> Finding {
    Finding { rule, severity: Severity::Error, who: who.to_owned(), at, measured: None, limit: None, message, fix }
}

/// The name that was probably meant: the closest one, if at most a third of it is different.
fn nearest<'a>(names: &BTreeSet<&'a str>, wrong: &str) -> Option<&'a str> {
    let (steps, name) = names.iter().map(|name| (edits(name, wrong), *name)).min()?;
    (steps * 3 <= wrong.chars().count().max(3)).then_some(name)
}

/// How many letters have to be added, removed or changed to turn one word into the other.
fn edits(from: &str, to: &str) -> usize {
    let mut row: Vec<usize> = (0..=to.chars().count()).collect();
    for (i, a) in from.chars().enumerate() {
        let mut diagonal = i;
        let mut left = i + 1;
        for (cell, b) in row.iter_mut().skip(1).zip(to.chars()) {
            let above = *cell;
            left = (diagonal + usize::from(a != b)).min(above + 1).min(left + 1);
            diagonal = above;
            *cell = left;
        }
        if let Some(first) = row.first_mut() {
            *first = i + 1;
        }
    }
    row.last().copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::edits;

    #[test]
    fn edits_are_counted() {
        assert_eq!(edits("guard", "guards"), 1);
        assert_eq!(edits("guard", "guard"), 0);
        assert_eq!(edits("", "abc"), 3);
    }
}
