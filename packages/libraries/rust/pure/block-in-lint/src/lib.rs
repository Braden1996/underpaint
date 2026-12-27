//! The rules a scene is held to, and what they report.
//!
//! A finding is written for the agent that has to act on it. It says where and when, what was
//! measured, what the limit is, and one change that would settle it.

mod acting;
mod action;
mod blanket;
mod boxes;
mod causes;
mod changes;
mod chase;
mod clip;
mod continuity;
mod copied;
mod cut;
mod direction;
mod expect;
mod fidelity;
mod finding;
mod light;
mod look;
mod misses;
mod motion;
mod moved;
mod names;
mod rig;
mod running;
mod sight;
mod sound;
mod support;
mod talk;
mod touch;
mod upright;
mod walk;
mod weights;

pub use fidelity::{Choice, Form, Shown, fidelity, guided, shown};
pub use finding::{Finding, Rule, Severity};
pub use light::{unlit, unpictured};
pub use look::{Gap, Look, Part, ShotLook, look};
pub use sight::check_view;

use block_in_motion::Stage;
use block_in_schema::Scene;

/// Checks the whole scene. The order of the findings depends only on the scene.
pub fn lint(scene: &Scene) -> Vec<Finding> {
    inspect(scene).0
}

/// Keep the solved performance for subsequent camera measurements in the same revision.
pub fn inspect(scene: &Scene) -> (Vec<Finding>, Option<Stage<'_>>) {
    let mut found = structural(scene);
    if cannot_stage(&found) {
        return (found, None);
    }
    let stage = Stage::new(scene);
    performed(&stage, &mut found);
    (found, Some(stage))
}

/// The same checks on an existing performance, including a camera-only revision.
pub fn lint_staged(stage: &Stage<'_>) -> Vec<Finding> {
    let mut found = structural(stage.scene());
    if !cannot_stage(&found) {
        performed(stage, &mut found);
    }
    found
}

fn structural(scene: &Scene) -> Vec<Finding> {
    let mut found = names::check(scene);
    found.extend(moved::check(scene));
    found.extend(rig::check(scene));
    found
}

fn cannot_stage(found: &[Finding]) -> bool {
    found.iter().any(|finding| matches!(finding.rule, Rule::CarriedInCircles | Rule::InvalidRig))
}

fn performed(stage: &Stage<'_>, found: &mut Vec<Finding>) {
    let scene = stage.scene();
    found.extend(motion::check(stage));
    found.extend(rig::aims(stage));
    found.extend(walk::check(stage));
    let clips = clip::check(stage, found);
    found.extend(clips);
    found.extend(touch::check(stage));
    found.extend(sight::check(stage));
    found.extend(cut::check(stage));
    found.extend(continuity::check(stage));
    found.extend(changes::check(stage));
    found.extend(acting::check(scene));
    found.extend(running::check(scene));
    found.extend(copied::check(stage));
    found.extend(upright::check(stage));
    found.extend(weights::check(stage));
    found.extend(support::check(stage));
    found.extend(causes::check(stage));
    found.extend(chase::check(stage));
    let hard = action::check(stage, found);
    found.extend(hard);
    found.extend(boxes::check(scene));
    found.extend(blanket::check(scene));
    found.extend(sound::check(scene));
    found.extend(talk::check(stage));
    found.extend(direction::check(stage));
    found.extend(expect::check(stage));
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Action, Operator, Pace, Scene, Side, Size, Spot, from_json};

    use super::{Finding, Rule, lint};

    fn read(bytes: &[u8]) -> Scene {
        from_json(bytes).unwrap()
    }

    fn rules(found: &[Finding]) -> Vec<Rule> {
        found.iter().map(|finding| finding.rule).collect()
    }

    #[test]
    fn a_good_scene_is_quiet() {
        assert_eq!(lint(&read(&std::fs::read("../../../../../examples/gate.scene.json").unwrap())), []);
    }

    #[test]
    fn the_example_for_agents_is_quiet() {
        let page = std::fs::read_to_string("../../../../../README.agents.md").unwrap();
        let example = page.split("```json\n").nth(1).and_then(|rest| rest.split("```").next()).unwrap();
        assert_eq!(lint(&read(example.as_bytes())), []);
    }

    #[test]
    fn each_fault_is_found_once() {
        let found = lint(&read(&std::fs::read("../../../../../examples/gate-broken.scene.json").unwrap()));
        assert_eq!(
            rules(&found),
            [
                Rule::UnknownName,
                Rule::WalkPace,
                Rule::WalkThrough,
                Rule::CameraBlocked,
                Rule::HiddenSubject,
                Rule::CrossesLine,
                Rule::TimeJump
            ]
        );
    }

    #[test]
    fn a_hard_scene_is_quiet() {
        assert_eq!(lint(&read(&std::fs::read("../../../../../examples/letter.scene.json").unwrap())), []);
        assert_eq!(lint(&read(&std::fs::read("../../../../../examples/manners.scene.json").unwrap())), []);
        assert_eq!(lint(&read(&std::fs::read("../../../../../examples/ledge.scene.json").unwrap())), []);
    }

    /// The tavern scene with one change, and the only rule that it breaks.
    fn broken(change: impl Fn(&mut Scene)) -> Vec<Rule> {
        let mut scene = read(&std::fs::read("../../../../../examples/letter.scene.json").unwrap());
        scene.expect.clear();
        change(&mut scene);
        let mut rules = rules(&lint(&scene));
        rules.dedup();
        rules
    }

    #[test]
    fn hands_that_miss_are_found() {
        let far = broken(|scene| {
            for action in &mut scene.cast[0].actions {
                if let Action::Strike { spot, .. } = action {
                    *spot = Spot::Chest;
                }
                if let Action::Walk { to, .. } = action
                    && to[0] < 2.0
                {
                    to[0] = 1.9;
                }
            }
        });
        assert!(far.contains(&Rule::OutOfReach), "{far:?}");
    }

    #[test]
    fn a_door_that_hits_somebody_is_found() {
        let hit = broken(|scene| {
            for action in &mut scene.cast[0].actions {
                if let Action::Open { degrees, .. } = action {
                    *degrees = -*degrees;
                }
            }
        });
        assert_eq!(hit, [Rule::SwingsInto]);
    }

    #[test]
    fn a_locked_camera_keeps_somebody_who_falls() {
        for seconds in [1.3, 1.9, 2.6] {
            let longer = broken(|scene| {
                scene.shots.iter_mut().find(|shot| shot.id == "blow").unwrap().seconds = seconds;
            });
            assert!(!longer.contains(&Rule::OutOfPicture), "{seconds}: {longer:?}");
        }
    }

    #[test]
    fn somebody_who_leaves_the_picture_is_found() {
        let gone = broken(|scene| {
            let shot = scene.shots.iter_mut().find(|shot| shot.id == "enters").unwrap();
            shot.size = Size::Close;
            shot.operator = Operator::Locked;
        });
        assert_eq!(gone, [Rule::OutOfPicture]);
    }

    #[test]
    fn a_way_that_no_body_goes_is_found() {
        // Eight metres from standing to standing in 1.6 seconds.
        let forced = broken(|scene| {
            scene.cast[0].at = [-20.0, 9.0];
            let walk = Action::Walk { to: [-12.0, 9.0], pace: Pace::Run, start: 1.0, end: 2.6, how: None };
            scene.cast[0].actions = vec![walk];
        });
        assert!(forced.contains(&Rule::ForcedStep), "{forced:?}");
    }

    #[test]
    fn somebody_who_falls_into_a_table_is_found() {
        let into = broken(|scene| {
            // Osric stands behind the table from the start, and falls backwards.
            scene.props.iter_mut().find(|prop| prop.id == "table").unwrap().at = [-0.45, 1.1];
            scene.cast[1].at = [0.5, 1.1];
            scene.cast[1].actions.retain(|action| matches!(action, Action::Pose { on: None, .. }));
        });
        assert!(into.contains(&Rule::InsideProp), "{into:?}");
    }

    #[test]
    fn a_line_that_is_too_long_is_found() {
        let fast = broken(|scene| {
            for action in &mut scene.cast[1].actions {
                if let Action::Say { line, .. } = action {
                    *line = "I have never in my whole life had anything like a brother".to_owned();
                }
            }
        });
        assert_eq!(fast, [Rule::RushedLine]);
    }

    #[test]
    fn an_unmet_expectation_names_a_camera_that_works() {
        let mut scene = read(&std::fs::read("../../../../../examples/letter.scene.json").unwrap());
        let shot = scene.shots.iter_mut().find(|shot| shot.id == "brother").unwrap();
        shot.side = Side::BackLeft;
        let found = lint(&scene);
        assert_eq!(rules(&found), [Rule::Unmet], "{found:?}");
        assert!(found[0].fix.starts_with("side \"front"), "{}", found[0].fix);
    }

    #[test]
    fn people_who_swap_places_at_a_cut_are_found_also_without_a_reverse() {
        let swapped = broken(|scene| {
            // Osric looks at Wren from both sides of the line between them.
            let mut shots: Vec<_> = scene.shots.iter().filter(|shot| shot.id == "denies").cloned().collect();
            shots.push(shots[0].clone());
            (shots[0].side, shots[1].side) = (Side::FrontRight, Side::FrontLeft);
            shots[1].from = shots[0].from + shots[0].seconds;
            shots[1].id = "again".to_owned();
            scene.shots = shots;
        });
        assert!(swapped.contains(&Rule::CrossesLine), "{swapped:?}");
    }

    #[test]
    fn things_that_carry_each_other_and_keys_out_of_order_are_found() {
        let carry = |scene: &mut Scene, name: &str, on: &str| {
            scene.props.iter_mut().find(|prop| prop.id == name).unwrap().on = Some(on.to_owned());
        };
        let round = broken(|scene| {
            carry(scene, "letter", "table");
            carry(scene, "table", "letter");
        });
        assert_eq!(round, [Rule::CarriedInCircles]);
        let mixed = broken(|scene| {
            let key = |time: f32| block_in_schema::Key { time, lift: Some(0.0), ..Default::default() };
            scene.props.iter_mut().find(|prop| prop.id == "table").unwrap().moves = vec![key(2.0), key(1.0)];
        });
        assert_eq!(mixed, [Rule::KeysOutOfOrder]);
    }

    #[test]
    fn a_shot_may_break_a_rule_for_a_reason() {
        let mut scene = read(&std::fs::read("../../../../../examples/gate-broken.scene.json").unwrap());
        for shot in &mut scene.shots {
            shot.allow.insert("crosses-line".to_owned(), "the fight turns round".to_owned());
        }
        assert!(!rules(&lint(&scene)).contains(&Rule::CrossesLine));
    }
}
