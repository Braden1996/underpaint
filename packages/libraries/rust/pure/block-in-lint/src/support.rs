//! Everybody is held up by something: a floor, a seat, or an edge that a hand is on. A model that sees somebody in the air
//! beside a wall films them in the air beside a wall.

use block_in_motion::{Moment, Solid, Stage, needs_support};
use block_in_schema::{Action, Performer, Pose, Scene};
use glam::Vec3;

use crate::{Finding, Rule, Severity};

/// Seconds between two looks, and seconds in the air that are still a step or a jump.
const STEP: f32 = 0.1;
const JUMP: f32 = 0.7;
/// Metres between the feet and what is under them, and metres in a second that count as a fall.
const GAP: f32 = 0.3;
const FALLS: f32 = 1.2;

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let hangs = (0..scene.cast.len()).filter_map(|index| lets_go(stage, index));
    let floats = scene
        .cast
        .iter()
        .filter(|person| person.on.is_some() || person.lift != 0.0)
        .filter_map(|person| floats(stage, person));
    hangs.chain(floats).collect()
}

/// Seconds at which a shot films the scene, unless it allows this.
fn filmed(scene: &Scene, from: f32, to: f32) -> impl Iterator<Item = f32> {
    let times = std::iter::successors(Some(from), |time| Some(time + STEP)).take_while(move |time| *time < to);
    times.filter(|time| {
        scene.shots.iter().any(|shot| {
            (shot.from..shot.from + shot.seconds).contains(time)
                && !shot.allow.contains_key(Rule::NothingHoldsThem.name())
        })
    })
}

fn finding(who: &str, at: f32, severity: Severity, message: String, fix: String) -> Finding {
    let (measured, limit) = (None, None);
    Finding { rule: Rule::NothingHoldsThem, severity, who: who.to_owned(), at, measured, limit, message, fix }
}

/// Somebody who hangs with neither hand on the edge, and whom nobody has by the wrist.
fn lets_go(stage: &Stage<'_>, index: usize) -> Option<Finding> {
    let scene = stage.scene();
    let person = &scene.cast[index];
    let name = &person.id;
    person.actions.iter().find_map(|action| {
        let Action::Pose { pose: Pose::Hang, on, start, end, .. } = action else { return None };
        let Some(on) = on else {
            return Some(finding(
                name,
                *start,
                Severity::Error,
                format!("{name} hangs from nothing"),
                "say what from: `on` with the id of the prop whose top edge the hands hold".to_owned(),
            ));
        };
        let loose = filmed(scene, *start, *end).find(|time| {
            if !needs_support(person, *time) {
                return false;
            }
            stage.support(&stage.at(*time), *time)[index].missing()
        })?;
        Some(finding(
            name,
            loose,
            Severity::Error,
            format!("{name} hangs from \"{on}\" at {loose:.1} s but neither hand nor a helper supports them"),
            "keep one hand free of `hold` and `reach` until a supported helper reaches their wrist within 4 cm"
                .to_owned(),
        ))
    })
}

/// Somebody whose feet stay in the air for longer than a jump.
fn floats(stage: &Stage<'_>, person: &Performer) -> Option<Finding> {
    let scene = stage.scene();
    let busy = |time: f32| {
        person.actions.iter().any(|action| match action {
            // A seat is looked at by a rule of its own, and an edge by the one above.
            Action::Pose { pose, on, start, end, .. } => {
                (*pose == Pose::Hang || on.is_some()) && (start - 0.2..end + 1.7).contains(&time)
            }
            Action::Stunt { start, end, .. } => (start - 0.2..end + 0.2).contains(&time),
            Action::Walk { .. }
            | Action::Look { .. }
            | Action::Turn { .. }
            | Action::Hold { .. }
            | Action::Reach { .. }
            | Action::Give { .. }
            | Action::Strike { .. }
            | Action::Open { .. }
            | Action::Say { .. }
            | Action::Change { .. }
            | Action::Act { .. } => false,
        })
    };
    let mut air: Option<(f32, f32)> = None;
    let mut last: Option<(f32, Vec3)> = None;
    for time in filmed(scene, 0.0, stage.end()) {
        let moment = stage.at(time);
        let feet = moment.people.iter().find(|one| one.id == person.id)?.marks.feet;
        let before = last.replace((time, feet)).filter(|(then, _)| time - then < 1.5 * STEP);
        let falling =
            before.is_some_and(|(then, place)| place.distance(feet) / (time - then) > FALLS && place.z > feet.z);
        let gap = under(scene, &moment, feet);
        if gap < GAP || falling || busy(time) {
            air = None;
            continue;
        }
        let (since, most) = air.map_or((time, gap), |(since, most)| (since, gap.max(most)));
        air = Some((since, most));
        if time - since > JUMP {
            let name = &person.id;
            let mut found = finding(
                name,
                since,
                Severity::Warning,
                format!("{name} stays in the air from {since:.1} s, {most:.1} m from anything that the camera sees"),
                "put what they stand on under their feet, or let them hold on: a `pose` \"hang\" with `on` the prop whose \
                 edge is above them"
                    .to_owned(),
            );
            (found.measured, found.limit) = (Some(most), Some(GAP));
            return Some(found);
        }
    }
    None
}

/// Metres from the feet to the nearest thing that can be seen, or to the ground.
fn under(scene: &Scene, moment: &Moment, feet: Vec3) -> f32 {
    // What the guide leaves out holds nobody.
    let shown =
        scene.props.iter().zip(&moment.props).filter(|(prop, _)| prop.guide.as_ref().is_none_or(|all| !all.is_empty()));
    let away = |solid: &Solid| (solid.local(feet).abs() - solid.size / 2.0).max(Vec3::ZERO).length();
    shown.map(|(_, solid)| away(solid)).fold(feet.z.abs(), f32::min)
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::{Action, Hand, Pose, Scene, Spot, from_json};

    use super::check;

    fn haul() -> Scene {
        from_json(&std::fs::read("../../../../../examples/ledge.scene.json").unwrap()).unwrap()
    }

    fn messages(scene: &Scene) -> Vec<String> {
        check(&Stage::new(scene)).into_iter().map(|finding| finding.message).collect()
    }

    #[test]
    fn whoever_hangs_by_a_hand_and_a_wrist_is_held() {
        assert_eq!(messages(&haul()), Vec::<String>::new());
    }

    #[test]
    fn two_busy_hands_hold_nobody() {
        let mut scene = haul();
        scene.cast[1].actions.retain(|action| !matches!(action, Action::Reach { .. }));
        let left =
            Action::Reach { at: "blue".into(), spot: Spot::Hand, hand: Hand::Left, start: 3.0, end: 4.5, how: None };
        scene.cast[0].actions.push(left);
        assert!(messages(&scene)[0].contains("neither hand"), "{:?}", messages(&scene));
    }

    #[test]
    fn a_wrist_reach_out_of_range_cannot_replace_the_last_hand() {
        let mut scene = haul();
        scene.cast[1].at = [-2.35, 1.4];
        assert_eq!(messages(&scene), Vec::<String>::new());
        scene.cast[0].actions.push(Action::Reach {
            at: "blue".into(),
            spot: Spot::Shoulder,
            hand: Hand::Left,
            start: 3.2,
            end: 4.5,
            how: None,
        });
        let errors = check(&Stage::new(&scene));
        assert_eq!(errors.len(), 1);
        let fault = &errors[0];
        assert_eq!(fault.who, "red");
        assert!((2.6..4.5).contains(&fault.at));
        assert!(fault.fix.contains("wrist"));
    }

    #[test]
    fn a_body_beside_a_wall_with_no_edge_in_the_hands_floats() {
        let mut scene = haul();
        scene.cast[0]
            .actions
            .retain(|action| !matches!(action, Action::Pose { pose: Pose::Hang, .. } | Action::Walk { .. }));
        assert!(messages(&scene)[0].contains("stays in the air"), "{:?}", messages(&scene));
    }
}
