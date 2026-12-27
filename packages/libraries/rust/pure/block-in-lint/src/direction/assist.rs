//! A wrist reach declares the timing. The posed palm must actually meet the wrist.
use block_in_facts::frame_times;
use block_in_motion::{ContactGap, Stage};
use block_in_schema::{Action, Hand, Performer, Pose, Spot};
use glam::Vec2;

use super::{Finding, Rule, fault, frames, invalid, limit};

pub(super) fn check(stage: &Stage<'_>, person: &Performer, by: &str, edge: &str) -> Option<Finding> {
    let who = person.id.as_str();
    let Some(helper) = stage.scene().cast.iter().find(|p| p.id == by && by != who) else {
        return Some(invalid(by, "expected a different helper"));
    };
    let mut reaches: Vec<_> = helper
        .actions
        .iter()
        .filter_map(|a| {
            let Action::Reach { at, spot: Spot::Wrist, start, end, .. } = a else { return None };
            (at == who && start < end).then_some([*start, *end])
        })
        .collect();
    reaches.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut hangs = person
        .actions
        .iter()
        .filter_map(|a| {
            let Action::Pose { pose: Pose::Hang, on: Some(place), start, end, .. } = a else { return None };
            (place == edge).then_some((*start, *end))
        })
        .peekable();
    if hangs.peek().is_none() {
        return Some(invalid(who, "no hang on this edge"));
    }
    let mut worst: Option<(f32, ContactGap)> = None;
    let mut unheld = None;
    for (hang, release) in hangs {
        let Some([start, end]) = supporting(&reaches, release) else {
            return Some(missing(by, who, edge, release));
        };
        for time in probes(stage, &reaches, start.max(hang), release, end) {
            let best = stage
                .hand_contacts(&stage.at(time), time)
                .into_iter()
                .filter(|g| g.kind == "wrist" && g.who == by && g.what == who)
                .min_by(|a, b| a.gap.total_cmp(&b.gap));
            let Some(grip) = best else { return Some(missing(by, who, edge, time)) };
            if grip.gap > ContactGap::LIMIT && worst.as_ref().is_none_or(|(_, old)| grip.gap > old.gap) {
                worst = Some((time, grip));
            }
        }
        unheld = unheld.or_else(|| late_pull(person, helper, release, end));
    }
    worst.map(|(time, grip)| missed(&grip, edge, time)).or(unheld)
}

/// Authored walks in the floor's coordinates. A moving floor or an automatic slide is not a second walk.
fn walks(person: &Performer) -> impl Iterator<Item = ([f32; 2], Vec2, Vec2)> {
    let mut place = Vec2::from(person.at);
    person.actions.iter().filter_map(move |a| {
        let (Action::Walk { start, end, to, .. } | Action::Stunt { start, end, to, .. }) = a else { return None };
        let from = std::mem::replace(&mut place, Vec2::from(*to));
        matches!(a, Action::Walk { .. }).then_some(([*start, *end], from, place - from))
    })
}

/// A short move onto the lip belongs to the climb. Look for two longer, parallel routes:
/// the helper backs away only after letting go, and the other actor follows while prone.
fn late_pull(person: &Performer, helper: &Performer, rise: f32, release: f32) -> Option<Finding> {
    if !block_in_motion::same_floor(person, helper) {
        return None;
    }
    let (who, by) = (&person.id, &helper.id);
    for ([start, end], from, travel) in walks(person) {
        let prone = person.actions.iter().any(|a| {
            matches!(a, Action::Pose { pose: Pose::Prone, on: None, start: down, end: up, .. }
                if *down <= release && *up >= end)
        });
        if !prone || !(rise..=release).contains(&start) || end <= release {
            continue;
        }
        for ([back, until], here, retreat) in walks(helper) {
            let together = end.min(until) - back;
            if back < release || together <= 0.0 || retreat.dot(here - from) <= 0.0 {
                continue;
            }
            // Require at least half a body length of both routes in the same direction
            // during the overlap. A pause, a small adjustment or crossing paths is fine.
            let follow = travel.dot(retreat.normalize_or_zero()) * together / (end - start);
            let pull = retreat.length() * together / (until - back);
            if follow >= 0.5 * person.height && pull >= 0.5 * helper.height {
                return Some(fault(
                    Rule::MissingGrip,
                    by,
                    back,
                    format!(
                        "{by} starts backing away after releasing {who}'s wrist at {release:.2} s, while {who} still moves prone"
                    ),
                    &format!("remove {who}'s walk while prone and keep {by}'s wrist grip through the backward walk"),
                ));
            }
        }
    }
    None
}

fn probes(stage: &Stage<'_>, reaches: &[[f32; 2]], start: f32, release: f32, end: f32) -> Vec<f32> {
    // Include hand changes and release even when they fall between two film frames.
    let mut times = vec![start, release, end.next_down()];
    times.extend(reaches.iter().flatten().copied().filter(|at| (start..end).contains(at)));
    let scene = stage.scene();
    for shot in &scene.shots {
        if shot.from < end && shot.from + shot.seconds > start {
            times.extend(frame_times(scene, shot).map(|t| t + shot.from).filter(|t| (start..end).contains(t)));
        }
    }
    times.sort_by(f32::total_cmp);
    times.dedup();
    // The commitment also applies between shots or before a camera has been chosen.
    let mut result = Vec::with_capacity(times.len());
    let mut previous = start;
    for time in times {
        if time - previous > 1.01 / f32::from(scene.fps.max(1)) {
            result.extend(frames(stage, previous, time).skip(1).take_while(|t| *t < time));
        }
        result.push(time);
        previous = time;
    }
    result
}

/// Touching or overlapping reaches allow either hand to take the weight. A separate earlier
/// attempt or later gesture carries no promise about this lift.
fn supporting(reaches: &[[f32; 2]], release: f32) -> Option<[f32; 2]> {
    let mut current: Option<[f32; 2]> = None;
    for &[start, end] in reaches {
        match &mut current {
            Some([_, until]) if start <= *until => *until = end.max(*until),
            Some([_, until]) if release < *until => break,
            _ => current = Some([start, end]),
        }
    }
    current.filter(|[start, end]| (*start..*end).contains(&release))
}

fn missing(by: &str, who: &str, edge: &str, time: f32) -> Finding {
    fault(
        Rule::MissingGrip,
        by,
        time,
        format!("{by} has no wrist grip on {who} during the lift over {edge}"),
        "keep a free hand reaching for the wrist from before the hang ends through the lift",
    )
}

fn missed(contact: &ContactGap, edge: &str, time: f32) -> Finding {
    let (by, who) = (&contact.who, &contact.what);
    let hand = if contact.hand == Hand::Left { "left" } else { "right" };
    limit(
        fault(
            Rule::MissingGrip,
            by,
            time,
            format!("{by}'s {hand} palm is {:.3} m from {who}'s wrist during the lift over {edge}", contact.gap),
            &format!(
                "keep {by} low until {who} rises or move them closer so the palm stays within {:.2} m",
                ContactGap::LIMIT
            ),
        ),
        contact.gap,
        ContactGap::LIMIT,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use block_in_schema::{Direction, Scene, from_json};

    fn ledge() -> Scene {
        let mut scene = from_json(include_bytes!("../../../../../../../examples/ledge.scene.json")).unwrap();
        scene.motion.hands = true;
        scene.direction.push(Direction::Assist { who: "red".into(), by: "blue".into(), edge: "ledge".into() });
        scene
    }

    fn problems(scene: &Scene) -> Vec<Finding> {
        super::super::check(&Stage::new(scene))
    }

    #[test]
    fn a_reach_in_the_script_is_not_a_grip() {
        let mut scene = ledge();
        assert_eq!(problems(&scene), []);
        scene.cast[1].at = [-4.0, 1.4];
        let bad = problems(&scene);
        assert_eq!(bad.len(), 1);
        assert_eq!(bad[0].rule, Rule::MissingGrip);
        assert_eq!(bad[0].who, "blue");
        assert!(bad[0].measured.unwrap() > ContactGap::LIMIT);
        assert_eq!(bad[0].limit, Some(ContactGap::LIMIT));
        scene.direction.clear();
        assert_eq!(problems(&scene), []);
    }

    #[test]
    fn a_retreat_after_letting_go_cannot_explain_a_long_prone_walk() {
        let mut scene = ledge();
        for actor in &mut scene.cast {
            for action in &mut actor.actions {
                if let Action::Reach { end, .. } = action {
                    *end = 5.4;
                }
            }
        }
        scene.cast[1].actions.push(Action::Walk {
            pace: block_in_schema::Pace::Walk,
            to: [-1.7, 3.4],
            start: 6.3,
            end: 8.0,
            how: None,
        });
        // The ordinary short climb route, as produced by Actor.hang(), is still fine.
        assert_eq!(problems(&scene), []);
        for action in &mut scene.cast[0].actions {
            if let Action::Walk { end, to, .. } = action {
                *end = 8.0;
                *to = [0.68, 2.8];
            }
            if let Action::Pose { pose: Pose::Prone, end, .. } = action {
                *end = 8.0;
            }
        }
        let found = problems(&scene);
        assert_eq!(found.len(), 1, "{found:?}");
        let slip = &found[0];
        assert_eq!(slip.rule, Rule::MissingGrip);
        assert_eq!(slip.who, "blue");
        assert_eq!(slip.at.to_bits(), 6.3_f32.to_bits(), "{slip:?}");
        assert!(slip.message.contains("red") && slip.fix.contains("walk"));
        assert_eq!(late_pull(&scene.cast[0], &scene.cast[1], 5.0, 7.8), None);
        scene.direction.clear();
        assert_eq!(problems(&scene), []);
    }

    #[test]
    fn a_late_slip_reports_the_worst_separation_even_after_release() {
        let mut scene = ledge();
        // A walk turns the shoulders in advance. Leave enough time to hold past the release at 5.0.
        scene.cast[1].actions.push(Action::Walk {
            pace: block_in_schema::Pace::Walk,
            to: [-3.0, 2.0],
            start: 5.4,
            end: 5.9,
            how: None,
        });
        let found = problems(&scene);
        assert_eq!(found.len(), 1);
        let slip = &found[0];
        assert_eq!(slip.rule, Rule::MissingGrip);
        assert!((5.4..5.7).contains(&slip.at), "{slip:?}");
        let stage = Stage::new(&scene);
        let gap = |time| {
            stage
                .hand_contacts(&stage.at(time), time)
                .into_iter()
                .find(|g| g.who == "blue" && g.kind == "wrist")
                .unwrap()
                .gap
        };
        for frame in 72_u16..=126 {
            assert!(gap(f32::from(frame) / 24.0) <= ContactGap::LIMIT, "frame {frame}");
        }
        let peak = slip.measured.unwrap();
        assert_eq!(peak.to_bits(), gap(slip.at).to_bits());
        for frame in 120_u16..137 {
            assert!(gap(f32::from(frame) / 24.0) <= peak);
        }
    }

    #[test]
    fn a_reach_ending_at_release_cannot_carry_the_lift() {
        let mut scene = ledge();
        for action in &mut scene.cast[1].actions {
            if let Action::Reach { end, .. } = action {
                *end = 5.0;
            }
        }
        let found = problems(&scene);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].rule, Rule::MissingGrip);
        assert_eq!(found[0].at.to_bits(), 5.0_f32.to_bits());
        assert_eq!(found[0].measured, None);
    }

    #[test]
    fn the_handoff_includes_only_the_continuous_assist() {
        let reaches = [[1.0, 2.0], [3.0, 4.5], [4.0, 5.0], [5.0, 5.7], [6.0, 7.0]];
        assert_eq!(supporting(&reaches, 5.0), Some([3.0, 5.7]));
        assert_eq!(supporting(&reaches, 5.7), None);
        assert_eq!(supporting(&reaches, 2.5), None);
    }
}
