//! Somebody who is hunted runs for their life, and the hunter gains on them and loses ground again. An even distance at an
//! even speed looks like a jog with a dog.

use block_in_motion::{Moment, Stage};
use block_in_schema::{Cause, Performer};
use glam::Vec2;

use crate::{Finding, Rule, Severity};

/// Metres in a second below which nobody believes that a person runs for their life.
const FLAT_OUT: f32 = 5.8;
/// Seconds after the cause in which they get up to speed, and in which their speed is measured.
const RISE: f32 = 1.2;
const SPAN: f32 = 1.5;
/// A hunter is this near, and goes at least this fast, in metres and metres in a second.
const NEAR: f32 = 12.0;
const HUNTS: f32 = 2.5;
/// Seconds of a chase after which the distance has to have changed by this much, in metres.
const LONG: f32 = 3.0;
const EVEN: f32 = 1.0;
/// Looks in each second.
const RATE: f32 = 5.0;

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let hunts = scene.causes.iter().filter(|cause| cause.of.is_some() && !cause.answers.is_empty());
    hunts
        .flat_map(|cause| {
            let prey = scene.cast.iter().filter(|person| cause.answers.contains(&person.id));
            prey.filter_map(|person| chased(stage, cause, person))
        })
        .collect()
}

fn place(moment: &Moment, name: &str) -> Option<Vec2> {
    let person = moment.people.iter().find(|person| person.id == name).map(|person| person.place.truncate());
    person.or_else(|| moment.props.iter().find(|prop| prop.id == name).map(|prop| prop.centre.truncate()))
}

fn chased(stage: &Stage<'_>, cause: &Cause, person: &Performer) -> Option<Finding> {
    let hunter = cause.of.as_deref().filter(|of| *of != person.id)?;
    let last = stage.scene().shots.iter().map(|shot| shot.from + shot.seconds).fold(0.0, f32::max);
    let start = cause.at + RISE;
    let times = (0_u16..).map(|look| f32::from(look) / RATE + start).take_while(|time| *time <= last);
    let both: Vec<(f32, Vec2, Vec2)> = times
        .map_while(|time| {
            let moment = stage.at(time);
            Some((time, place(&moment, &person.id)?, place(&moment, hunter)?))
        })
        .collect();
    let speeds = |pick: fn(&(f32, Vec2, Vec2)) -> Vec2, long: f32| -> Option<f32> {
        let (first, end) = (both.first()?, both.iter().take_while(|one| one.0 <= start + long).last()?);
        (end.0 > first.0).then(|| pick(first).distance(pick(end)) / (end.0 - first.0))
    };
    let (own, theirs) = (speeds(|one| one.1, SPAN)?, speeds(|one| one.2, SPAN)?);
    let near = both.first().is_some_and(|(_, one, other)| one.distance(*other) < NEAR);
    if !near || theirs < HUNTS || own < 1.0 {
        return None;
    }
    let finding = |measured: f32, limit: f32, message: String, fix: String| Finding {
        rule: Rule::EvenChase,
        severity: Severity::Warning,
        who: person.id.clone(),
        at: start,
        measured: Some(measured),
        limit: Some(limit),
        message,
        fix,
    };
    if own < FLAT_OUT {
        let message = format!("{} has \"{hunter}\" behind them and goes {own:.1} m/s, which is a jog", person.id);
        let fix = format!(
            "from {:.2} s on use the pace \"sprint\", 6.5 to 8.5 m/s, make the way longer, and let \"{hunter}\" go faster still",
            cause.at + 0.2
        );
        return Some(finding(own, FLAT_OUT, message, fix));
    }
    let gaps: Vec<f32> = both.iter().map(|(_, one, other)| one.distance(*other)).collect();
    let range = gaps.iter().copied().fold(0.0, f32::max) - gaps.iter().copied().fold(f32::INFINITY, f32::min);
    let long = both.last()?.0 - start;
    (long > LONG && range < EVEN).then(|| {
        let message = format!("\"{hunter}\" stays {:.1} m behind {} for {long:.1} s and never gains", gaps[0], person.id);
        let fix = "let the hunter gain until it nearly has them, and let something cost it ground: a corner, a thing that falls in its way".to_owned();
        finding(range, EVEN, message, fix)
    })
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::{Scene, from_json};

    use super::check;

    fn found(pace: &str, far: f32, wolf: &str) -> Vec<String> {
        let text = format!(
            r#"{{ "version": 1, "id": "hunt", "fps": 24, "props": [ {{ "id": "wolf", "at": [0, -4], "size": [0.7, 1.8, 1.2], "movedBy": "its legs", "moves": [ {wolf} ] }} ],
            "causes": [ {{ "id": "wolf-comes", "at": 0.5, "of": "wolf", "does": "a wolf comes", "answers": ["red"] }} ],
            "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "actions": [
                {{ "kind": "walk", "to": [0, {far}], "pace": "{pace}", "start": 0.7, "end": 6.5 }} ] }} ],
            "shots": [ {{ "id": "all", "from": 0, "seconds": 5, "of": "red", "size": "wide", "lens": 28 }} ] }}"#
        );
        let scene: Scene = from_json(text.as_bytes()).unwrap();
        check(&Stage::new(&scene)).into_iter().map(|finding| finding.message).collect()
    }

    #[test]
    fn a_jog_in_front_of_a_wolf_is_found_and_a_sprint_with_a_wolf_that_gains_is_not() {
        let jog = found("run", 26.0, r#"{ "time": 0.5, "at": [0, -4] }, { "time": 6.5, "at": [0, 23] }"#);
        assert!(jog.len() == 1 && jog[0].contains("a jog"), "{jog:?}");
        let gains = r#"{ "time": 0.5, "at": [0, -6] }, { "time": 3.5, "at": [0, 17] }, { "time": 6.5, "at": [0, 36] }"#;
        assert_eq!(found("sprint", 42.0, gains), [""; 0]);
        let even = r#"{ "time": 0.5, "at": [0, -3.6] }, { "time": 1.2, "at": [0, -2.69] }, { "time": 1.7, "at": [0, -0.24] }, { "time": 2.2, "at": [0, 3.83] }, { "time": 3.7, "at": [0, 18.48] }, { "time": 5.0, "at": [0, 31.17] }, { "time": 5.7, "at": [0, 38.01] }"#;
        let even = found("sprint", 42.0, even);
        assert!(even.len() == 1 && even[0].contains("never gains"), "{even:?}");
    }
}
