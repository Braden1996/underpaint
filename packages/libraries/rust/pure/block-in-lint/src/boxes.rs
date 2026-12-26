//! People whom the scene shows as boxes where it matters which way they look.
//!
//! In a film that was paid for, somebody was a box while they spoke, and turned their back to the man they spoke to.

use block_in_schema::{Action, Likeness, Performer, Scene, Shot, Size};

use crate::{Finding, Rule, Severity};

/// Words with which an act says which way somebody faces.
const WAYS: [&str; 12] =
    ["face", "faces", "facing", "look", "looks", "looking", "turn", "turns", "turned", "eyes", "stares", "watches"];

pub(crate) fn check(scene: &Scene) -> Vec<Finding> {
    let shots = scene.shots.iter().filter(|shot| !shot.allow.contains_key(Rule::BoxHidesFace.name()));
    let boxes = shots.flat_map(|shot| scene.cast.iter().map(move |person| (shot, person)));
    boxes
        .filter(|(shot, person)| scene.likeness(&person.id, Some(&shot.id)) == Some(Likeness::Box))
        .filter_map(|(shot, person)| Some((shot, person, matters(shot, person)?)))
        .filter(|(shot, person, _)| !told(shot, person))
        .map(|(shot, person, (at, why))| Finding {
            rule: Rule::BoxHidesFace,
            severity: Severity::Warning,
            who: person.id.clone(),
            at,
            measured: None,
            limit: None,
            message: format!("{} is a box in \"{}\" and {why}. A box has no front, so nobody sees which way they look", person.id, shot.id),
            fix: format!(
                "show their head there: add to \"guide\" {{ \"of\": [\"{}\"], \"shot\": \"{}\", \"shape\": \"blob\" }}. Or say in an \
                 `act` of these seconds whom or what they face",
                person.id, shot.id
            ),
        })
        .collect()
}

fn during(action: &Action, shot: &Shot) -> bool {
    let (from, to) = action.time();
    from < shot.from + shot.seconds && to > shot.from
}

/// When and why their face matters in this shot.
fn matters(shot: &Shot, person: &Performer) -> Option<(f32, &'static str)> {
    let says = person.actions.iter().find(|action| matches!(action, Action::Say { .. }) && during(action, shot));
    let close = matches!(shot.size, Size::MediumClose | Size::Close | Size::ExtremeClose) && shot.of == person.id;
    says.map(|says| (says.time().0.max(shot.from), "speaks"))
        .or_else(|| close.then_some((shot.from, "close to the camera")))
}

fn told(shot: &Shot, person: &Performer) -> bool {
    let acts = person.actions.iter().filter(|action| matches!(action, Action::Act { .. }) && during(action, shot));
    acts.filter_map(Action::told)
        .any(|words| words.to_lowercase().split(|sign: char| !sign.is_alphabetic()).any(|word| WAYS.contains(&word)))
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Detail, Likeness, from_json};

    use super::check;

    #[test]
    fn a_box_that_speaks_needs_a_head_or_words() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        assert_eq!(check(&scene), []);
        scene.guide = vec![Detail { shape: Some(Likeness::Box), ..Detail::default() }];
        let found = check(&scene);
        assert!(!found.is_empty() && found[0].fix.contains("\"blob\""), "{found:?}");
        // The fix settles it.
        let fixes = found.iter().map(|one| {
            let shot = scene.shots.iter().find(|shot| one.message.contains(&format!("\"{}\"", shot.id))).unwrap();
            let shape = Some(Likeness::Blob);
            Detail { of: vec![one.who.clone()], shot: Some(shot.id.clone()), shape, ..Detail::default() }
        });
        let fixes: Vec<Detail> = fixes.collect();
        scene.guide.extend(fixes);
        assert_eq!(check(&scene), []);
    }
}
