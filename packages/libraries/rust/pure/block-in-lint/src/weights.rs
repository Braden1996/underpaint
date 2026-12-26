//! Heavy things obey their weight. What moves without one says what moves it, and nothing hangs in the air on its way down.

use block_in_motion::{Stage, weighed};
use block_in_schema::{Prop, Scene};

use crate::{Finding, Rule, Severity};

/// Looks in each second.
const RATE: f32 = 20.0;
/// Metres that a thing may settle by before it counts as a fall, and seconds in which it settles.
const SETTLES: f32 = 0.05;
const SOON: f32 = 0.5;
/// Metres in a second that count as falling, and as standing still.
const FALLS: f32 = 0.9;
const STILL: f32 = 0.12;
/// Seconds of standing still that a viewer sees, and the longest that is still a pause and not a rest.
const PAUSE: f32 = 0.12;
const REST: f32 = 1.5;

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let mut found = unheld(stage);
    let moves =
        scene.props.iter().filter(|prop| goes(prop) && weighed(scene, prop).is_none() && whose(scene, prop).is_none());
    for prop in moves {
        if let Some(finding) = pauses(stage, prop) {
            found.push(finding);
        } else if !scene.causes.is_empty() {
            found.push(unnamed(prop));
        }
    }
    found.extend(scene.props.iter().filter(|prop| prop.body.is_some() && goes(prop)).map(both));
    found
}

/// Whether its keys take it anywhere. A flame that flickers stays where it is.
fn goes(prop: &Prop) -> bool {
    prop.moves.iter().any(|key| key.at.is_some() || key.lift.is_some() || key.tilt.is_some() || key.facing.is_some())
}

/// What moves it, or what it is on. The leg of a horse needs no reason of its own, and what a person wears goes with them.
fn whose<'a>(scene: &'a Scene, prop: &'a Prop) -> Option<&'a str> {
    let on = |prop: &Prop| scene.props.iter().find(|one| Some(&one.id) == prop.on.as_ref());
    let person = |prop: &'a Prop| prop.on.as_deref().filter(|on| scene.cast.iter().any(|person| person.id == *on));
    let mut below = std::iter::successors(Some(prop), |one| on(one)).take(scene.props.len());
    below.find_map(|one| one.moved_by.as_deref().or_else(|| person(one)))
}

/// Things with a weight that fall at the start, before anything has happened.
fn unheld(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let (start, soon, end) = (stage.at(0.0), stage.at(SOON), stage.at(stage.end()));
    let early = scene.causes.iter().any(|cause| cause.at < SOON);
    let uncaused = stage.uncaused();
    // What a hand holds, or a cart or a person carries, goes with them and falls nowhere.
    let borne = |prop: &Prop| {
        whose(scene, prop).is_some()
            || stage.held().any(|held| held.prop == prop.id && held.start < SOON && held.end > 0.0)
    };
    let props = scene.props.iter().enumerate().filter(|(_, prop)| prop.body.is_some());
    let falls = props.filter_map(|(index, prop)| {
        let at = |moment: &block_in_motion::Moment| moment.props.get(index).map(|solid| solid.centre);
        let (from, to, last) = (at(&start)?, at(&soon)?, at(&end)?);
        let alone = uncaused.iter().find(|(name, _)| *name == prop.id).map(|(_, time)| *time);
        let time = alone.or_else(|| (!early && from.distance(to) > SETTLES && !borne(prop)).then_some(0.0))?;
        let down = from.z - last.z;
        Some(Finding {
            rule: Rule::NothingHoldsIt,
            severity: if scene.causes.is_empty() { Severity::Warning } else { Severity::Error },
            who: prop.id.clone(),
            at: time,
            measured: Some(from.distance(last)),
            limit: Some(SETTLES),
            message: format!("nothing holds \"{}\", so it falls {down:.2} m though nothing has happened", prop.id),
            fix: format!(
                "set its \"lift\" to {:.3}, hang it with a \"joint\", or name the cause that lets it go in \"until\"",
                (prop.lift - down).max(0.0)
            ),
        })
    });
    falls.collect()
}

/// A thing that comes down, stops in the air, and goes on down.
fn pauses(stage: &Stage<'_>, prop: &Prop) -> Option<Finding> {
    let scene = stage.scene();
    let index = scene.props.iter().position(|one| one.id == prop.id)?;
    let (first, last) = (prop.moves.first()?.time, prop.moves.last()?.time);
    let times = (0_u16..).map(|look| f32::from(look) / RATE + first).take_while(|time| *time <= last + 0.1);
    let mut before: Option<(f32, f32)> = None;
    // Whether it has fallen yet, and since when it stands still.
    let (mut fell, mut since) = (false, None);
    for time in times {
        let moment = stage.at(time);
        let solid = moment.props.get(index)?;
        let low = solid.centre.z
            - solid.axes.iter().zip(solid.size.to_array()).map(|(axis, long)| axis.z.abs() * long / 2.0).sum::<f32>();
        let Some((earlier, high)) = before.replace((time, low)) else { continue };
        let speed = (high - low) / (time - earlier);
        if speed > FALLS {
            if let Some(start) = since.take().filter(|start| fell && (PAUSE..REST).contains(&(earlier - start))) {
                return Some(finding(prop, start, earlier - start, !scene.causes.is_empty()));
            }
            fell = true;
        } else if speed.abs() < STILL && low > 0.1 {
            since = since.or(Some(earlier));
        } else {
            since = None;
        }
    }
    None
}

fn finding(prop: &Prop, at: f32, long: f32, strict: bool) -> Finding {
    Finding {
        rule: Rule::StopsInAir,
        severity: if strict { Severity::Error } else { Severity::Suggestion },
        who: prop.id.clone(),
        at,
        measured: Some(long),
        limit: Some(0.0),
        message: format!("\"{}\" falls, waits in the air for {long:.1} s and falls on, as if it knew what comes next", prop.id),
        fix: "take away its \"moves\", give it a \"body\" with \"until\" and the cause that sets it free, and expect it to \
              \"misses\" whoever has to get past"
            .to_owned(),
    }
}

fn unnamed(prop: &Prop) -> Finding {
    Finding {
        rule: Rule::MovesWithoutCause,
        severity: Severity::Error,
        who: prop.id.clone(),
        at: prop.moves.first().map_or(0.0, |key| key.time),
        measured: None,
        limit: None,
        message: format!("\"{}\" moves by its keys, and nothing says what moves it", prop.id),
        fix:
            "give it a \"body\" in place of its \"moves\", so that it falls as its weight says; or name what moves it: \
              \"movedBy\": \"its engine\""
                .to_owned(),
    }
}

fn both(prop: &Prop) -> Finding {
    Finding {
        rule: Rule::MovesWithoutCause,
        severity: Severity::Error,
        who: prop.id.clone(),
        at: prop.moves.first().map_or(0.0, |key| key.time),
        measured: None,
        limit: None,
        message: format!("\"{}\" has a weight and keys, and the keys do nothing", prop.id),
        fix: "take away its \"moves\", and push it with a cause: \"of\" and \"push\"".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::{Scene, from_json};

    use super::check;
    use crate::Rule;

    fn found(prop: &str, causes: &str) -> Vec<Rule> {
        let text = format!(
            r#"{{ "version": 1, "id": "door", "fps": 24, "props": [ {{ "id": "slab", "at": [0, 5], "size": [2, 0.3, 2.4], {prop} }} ],
            "causes": [ {causes} ],
            "shots": [ {{ "id": "all", "from": 0, "seconds": 5, "of": "slab", "size": "wide", "lens": 28 }} ] }}"#
        );
        let scene: Scene = from_json(text.as_bytes()).unwrap();
        check(&Stage::new(&scene)).into_iter().map(|finding| finding.rule).collect()
    }

    const KICK: &str = r#"{ "id": "kick", "at": 2, "does": "the wedge flies out" }"#;

    #[test]
    fn a_door_that_waits_on_its_way_down_is_found_also_in_an_old_scene() {
        let waits = r#""moves": [ { "time": 1, "lift": 3 }, { "time": 1.7, "lift": 1.4 }, { "time": 2.4, "lift": 1.4 }, { "time": 2.8, "lift": 0 } ]"#;
        assert_eq!(found(waits, ""), [Rule::StopsInAir]);
        let once = r#""moves": [ { "time": 1, "lift": 3 }, { "time": 1.7, "lift": 0 } ]"#;
        assert_eq!(found(once, ""), []);
    }

    #[test]
    fn a_scene_with_causes_has_a_reason_for_everything_that_moves() {
        let moves = r#""moves": [ { "time": 1, "lift": 0 }, { "time": 3, "lift": 3 } ]"#;
        assert_eq!(found(moves, KICK), [Rule::MovesWithoutCause]);
        assert_eq!(found(&format!(r#"{moves}, "movedBy": "a winch""#), KICK), []);
        assert_eq!(
            found(r#""lift": 3, "body": { "until": "kick", "joint": { "kind": "rail", "along": [0, 0, 1] } }"#, KICK),
            []
        );
    }

    #[test]
    fn a_thing_that_nothing_holds_is_found_and_the_fix_is_the_place_where_it_rests() {
        assert_eq!(found(r#""lift": 1, "body": {}"#, KICK), [Rule::NothingHoldsIt]);
        assert_eq!(found(r#""lift": 0, "body": {}"#, KICK), []);
    }

    #[test]
    fn what_a_hand_carries_does_not_fall() {
        let text = format!(
            r#"{{ "version": 1, "id": "carry", "fps": 24,
            "props": [ {{ "id": "lantern", "at": [0.3, 0.3], "lift": 0.8, "size": [0.15, 0.15, 0.3], "body": {{}} }} ],
            "causes": [ {KICK} ],
            "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "actions": [
                {{ "kind": "walk", "to": [0, 8], "pace": "run", "start": 0, "end": 3 }},
                {{ "kind": "hold", "prop": "lantern", "hand": "right", "start": 0, "end": 5 }} ] }} ],
            "shots": [ {{ "id": "all", "from": 0, "seconds": 5, "of": "red", "size": "wide", "lens": 28 }} ] }}"#
        );
        let scene: Scene = from_json(text.as_bytes()).unwrap();
        let stage = Stage::new(&scene);
        let [from, to] = [0.0, super::SOON].map(|time| stage.at(time).props[0].centre);
        assert!(from.distance(to) > super::SETTLES, "it has to move for this test");
        assert_eq!(check(&stage), []);
    }
}
