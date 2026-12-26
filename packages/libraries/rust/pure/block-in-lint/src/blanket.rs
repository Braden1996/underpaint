//! One reason for a whole film is no reason. Whoever allows a rule for every shot has switched it off, and then it is quiet
//! about the one shot that it was made for.

use std::collections::BTreeMap;

use block_in_schema::{Scene, Shot};

use crate::{Finding, Rule, Severity};

/// More shots than this never share a reason.
const MOST: usize = 2;

pub(crate) fn check(scene: &Scene) -> Vec<Finding> {
    let guarded = Rule::GUARDS.iter().filter(|rule| **rule != Rule::AllowedForAll);
    guarded.flat_map(|rule| shared(scene, *rule)).collect()
}

/// The reason without what makes no difference to a reader.
fn plain(reason: &str) -> String {
    let letters = reason.chars().map(|letter| if letter.is_alphanumeric() { letter } else { ' ' });
    letters.collect::<String>().to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn shared(scene: &Scene, rule: Rule) -> Vec<Finding> {
    let mut reasons: BTreeMap<String, Vec<&Shot>> = BTreeMap::new();
    for shot in &scene.shots {
        if let Some(reason) = shot.allow.get(rule.name()) {
            reasons.entry(plain(reason)).or_default().push(shot);
        }
    }
    let name = rule.name();
    let found = reasons.into_iter().filter(|(reason, shots)| reason.is_empty() || shots.len() > MOST);
    let found = found.map(|(reason, shots)| Finding {
        rule: Rule::AllowedForAll,
        severity: Severity::Warning,
        who: shots[0].id.clone(),
        at: shots[0].from,
        measured: Some(f32::from(u16::try_from(shots.len()).unwrap_or(u16::MAX))),
        limit: Some(f32::from(u16::try_from(MOST).unwrap_or(u16::MAX))),
        message: if reason.is_empty() {
            format!("\"{name}\" is allowed here without a reason")
        } else {
            format!("{} shots allow \"{name}\" with one and the same reason, so nobody looked at each of them", shots.len())
        },
        fix: format!(
            "take \"{name}\" out of `allow`, run `check` again, and settle what it finds. Allow it only on a shot that it \
             names, with what is true of that shot"
        ),
    });
    found.collect()
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Scene, from_json};

    use super::check;

    fn scene(rule: &str, reasons: [&str; 3]) -> Scene {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        for (shot, reason) in scene.shots.iter_mut().zip(reasons) {
            shot.allow.insert(rule.to_owned(), reason.to_owned());
        }
        scene
    }

    #[test]
    fn one_reason_for_every_shot_is_none() {
        let same =
            check(&scene("copied-pose", ["They lie on the ledge", "they lie on the ledge.", "they lie on the ledge"]));
        assert_eq!(same.len(), 1, "{same:?}");
        assert!(same[0].message.contains("3 shots"), "{same:?}");
        let own = ["she lies on the ledge", "he hangs from the edge, boots on the rock", "both lie on the grass"];
        assert_eq!(check(&scene("copied-pose", own)), []);
        assert_eq!(check(&scene("copied-pose", ["", own[1], own[2]])).len(), 1);
        // Coverage of one event from every side is one reason, and it costs nobody a film.
        assert_eq!(check(&scene("time-jump", ["coverage"; 3])), []);
    }
}
