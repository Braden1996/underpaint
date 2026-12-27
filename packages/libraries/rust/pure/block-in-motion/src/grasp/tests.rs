use block_in_schema::{Scene, from_json};

use crate::{ContactGap, Part, Stage};

fn ledge() -> Scene {
    from_json(include_bytes!("../../../../../../../examples/ledge.scene.json")).unwrap()
}

#[test]
fn a_mutual_wrist_catch_closes_without_stretching_either_arm() {
    let scene = ledge();
    assert!(!scene.motion.hands);
    let after = Stage::new(&scene);
    assert!(!after.mutual(2.0));
    assert!(after.mutual(2.8));
    assert!(after.mutual(5.9));
    assert!(!after.mutual(6.4));
    let mut flags = [0, 0];
    let mut worst = [0.0_f32, 0.0];
    let mut total = [0.0_f32, 0.0];
    let mut contacts = 0;
    let mut previous = after.at(0.0);
    let mut speed = 0.0_f32;
    for frame in 0_u8..192 {
        let time = f32::from(frame) / 24.0;
        // Compare with the same loaded pose before either hand moves to close the grip.
        let original = after.unsettled(time);
        let result = after.at(time);
        for (a, b) in result.people.iter().zip(&previous.people) {
            for (old, new) in a.bones.iter().zip(&b.bones).filter(|(o, _)| o.part == Part::Hand) {
                speed = speed.max(old.to.distance(new.to) * 24.0);
            }
        }
        previous = result.clone();
        let base = after.contacts_at(&original, time);
        let now = after.hand_contacts(&result, time);
        assert_eq!(base.len(), now.len());
        for (was, is) in base.iter().zip(&now) {
            assert_eq!((&was.who, was.hand, was.kind), (&is.who, is.hand, is.kind));
            assert!(is.gap <= was.gap + 0.00002, "{frame}: {was:?} -> {is:?}");
            if is.kind == "wrist" {
                contacts += 1;
                for (i, gap) in [was.gap, is.gap].into_iter().enumerate() {
                    flags[i] += usize::from(gap > ContactGap::LIMIT);
                    worst[i] = worst[i].max(gap);
                    total[i] += gap;
                }
            }
        }
        for (a, b) in original.iter().zip(&result.people) {
            assert_eq!(a.marks, b.marks);
            for (old, new) in a.bones.iter().zip(&b.bones) {
                if matches!(old.part, Part::Hand | Part::Forearm | Part::UpperArm) {
                    let change = old.from.distance(old.to) - new.from.distance(new.to);
                    assert!(change.abs() < 0.00001, "{frame}: {old:?} -> {new:?}, {change}");
                    assert!(old.from.distance(new.from).max(old.to.distance(new.to)) < 0.1001);
                } else {
                    assert_eq!(old, new);
                }
            }
        }
    }
    assert_eq!(contacts, 130);
    assert!(flags[0] > 100 && flags[1] < 8, "{flags:?}");
    assert!(total[1] < total[0] * 0.15 && worst[1] < 0.055, "{worst:?} {total:?}");
    assert!(speed < 9.0, "a finger exceeds the ledge scene's speed limit at {speed} m/s");
    let meetings = after.meetings();
    assert!(meetings.iter().all(|m| m.gap < ContactGap::LIMIT), "{meetings:?}");
}

#[test]
fn before_a_catch_the_hands_are_free_and_repeated_samples_are_equal() {
    let scene = ledge();
    let mut fixed = scene.clone();
    fixed.motion.hands = true;
    let stage = Stage::new(&fixed);
    let first = stage.at(0.3);
    assert_eq!(Stage::new(&scene).at(0.3), first);
    assert_eq!(stage.hand_contacts(&first, 0.3), []);
    let mid = stage.at(3.5);
    let grips = stage.hand_contacts(&mid, 3.5);
    assert_eq!(grips.iter().filter(|c| c.kind == "edge").count(), 1);
    assert_eq!(grips.iter().filter(|c| c.kind == "wrist").count(), 2);
    assert_eq!(stage.at(0.3), first);
    assert_eq!(stage.at(3.5), mid);
}

#[test]
fn an_unreachable_partner_still_reports_a_miss() {
    let mut scene = ledge();
    scene.motion.hands = true;
    scene.cast[1].at = [-4.0, 1.4];
    let stage = Stage::new(&scene);
    let grips = stage.hand_contacts(&stage.at(3.5), 3.5);
    let missed = grips.iter().filter(|g| g.kind == "wrist" && g.gap > ContactGap::LIMIT);
    assert_eq!(missed.count(), 2);
}
