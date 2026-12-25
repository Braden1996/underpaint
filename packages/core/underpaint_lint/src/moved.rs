//! What moves by itself or is carried can be worked out.

use underpaint_schema::{Prop, Scene};

use crate::{Finding, Rule, Severity};

pub(crate) fn check(scene: &Scene) -> Vec<Finding> {
    let mut found = Vec::new();
    for prop in &scene.props {
        found.extend(ordered(&prop.id, prop.moves.iter().map(|key| key.time)));
        if ends(scene, prop).is_none() {
            let message = format!("what carries \"{}\" is carried by it in the end", prop.id);
            let fix = "take away one \"on\", so that the last thing stands on the ground".to_owned();
            found.push(finding(Rule::CarriedInCircles, &prop.id, 0.0, message, fix));
        }
    }
    for person in &scene.cast {
        // The place of somebody follows from what carries them, so that thing cannot follow from a person.
        let raft = person.on.as_ref().and_then(|on| scene.props.iter().find(|prop| prop.id == *on));
        let holder = raft.and_then(|raft| ends(scene, raft)).filter(|end| scene.cast.iter().any(|one| one.id == *end));
        let nobody = person.on.as_ref().is_some_and(|on| scene.cast.iter().any(|one| one.id == *on));
        if holder.is_some() || nobody {
            let message = format!("{} is carried by a person, and only a prop carries people", person.id);
            let fix = "let a prop carry them that stands on the ground or moves by itself".to_owned();
            found.push(finding(Rule::CarriedInCircles, &person.id, 0.0, message, fix));
        }
    }
    for shot in &scene.shots {
        found.extend(ordered(&shot.id, shot.path.iter().map(|key| key.time)));
    }
    found
}

/// What carries a prop in the end. Nothing comes back when it goes round in circles.
fn ends<'a>(scene: &'a Scene, prop: &'a Prop) -> Option<&'a str> {
    let mut name = prop.id.as_str();
    for _ in 0..=scene.props.len() {
        let Some(on) = scene.props.iter().find(|one| one.id == name).and_then(|one| one.on.as_deref()) else {
            return Some(name);
        };
        name = on;
    }
    None
}

fn ordered(who: &str, times: impl Iterator<Item = f32>) -> Option<Finding> {
    let times: Vec<f32> = times.collect();
    let [_, late] = *times.windows(2).find(|pair| pair[1] <= pair[0])? else { return None };
    let message = format!("the key at {late:.2} s comes after one that is not earlier");
    Some(finding(
        Rule::KeysOutOfOrder,
        who,
        late,
        message,
        "sort the keys by time, with one key for each time".to_owned(),
    ))
}

fn finding(rule: Rule, who: &str, at: f32, message: String, fix: String) -> Finding {
    Finding { rule, severity: Severity::Error, who: who.to_owned(), at, measured: None, limit: None, message, fix }
}

#[cfg(test)]
mod tests {
    use underpaint_schema::from_json;

    use crate::{Rule, lint};

    fn rules(props: &str, cast: &str) -> Vec<Rule> {
        let scene = format!(
            r#"{{ "version": 1, "id": "moved", "fps": 24, "props": [{props}], "cast": [{cast}],
                "shots": [ {{ "id": "all", "from": 0, "seconds": 4, "of": "raft", "size": "wide", "lens": 28 }} ] }}"#
        );
        lint(&from_json(scene.as_bytes()).unwrap()).iter().map(|finding| finding.rule).collect()
    }

    #[test]
    fn a_raft_that_sails_with_a_lamp_on_it_is_quiet() {
        let raft = r#"{ "id": "raft", "at": [0, 0], "size": [2, 3, 0.3], "moves": [ { "time": 0, "at": [0, 0] }, { "time": 4, "at": [0, 2] } ] },
            { "id": "lamp", "on": "raft", "at": [0, 1], "lift": 0.3, "size": [0.2, 0.2, 0.4] }"#;
        assert_eq!(rules(raft, ""), []);
    }

    #[test]
    fn a_thing_that_carries_itself_is_found() {
        let round = r#"{ "id": "raft", "on": "lamp", "at": [0, 0], "size": [2, 3, 0.3] },
            { "id": "lamp", "on": "raft", "at": [0, 1], "size": [0.2, 0.2, 0.4] }"#;
        assert!(rules(round, "").contains(&Rule::CarriedInCircles));
    }

    #[test]
    fn a_person_on_a_person_is_found() {
        let cast = r#"{ "id": "ada", "height": 1.7, "at": [3, 0], "facing": 0, "actions": [] },
            { "id": "finn", "height": 1.7, "at": [0, 0], "facing": 0, "on": "ada", "actions": [] }"#;
        assert!(
            rules(r#"{ "id": "raft", "at": [0, 0], "size": [2, 3, 0.3] }"#, cast).contains(&Rule::CarriedInCircles)
        );
    }

    #[test]
    fn keys_that_go_back_are_found() {
        let raft = r#"{ "id": "raft", "at": [0, 0], "size": [2, 3, 0.3], "moves": [ { "time": 2, "lift": 0 }, { "time": 1, "lift": 1 } ] }"#;
        assert!(rules(raft, "").contains(&Rule::KeysOutOfOrder));
    }
}
