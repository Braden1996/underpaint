//! Whether a body moves as people do, measured on the drawn body and held to the ranges of the
//! person who was recorded. These are the numbers that were wrong when the walk was computed.

use block_in_schema::{Scene, from_json};
use glam::Vec3;

use crate::joint::{forward, right_of};
use crate::{Figure, Part, Stage};

/// One person walks five metres and stops, for as long as the numbers need.
fn scene(manner: &str, pace: &str, seconds: f32) -> Scene {
    let end = 1.5 + seconds;
    let text = format!(
        r#"{{"version":1,"id":"walk","fps":24,"cast":[{{"id":"a","height":1.8,"at":[0,0],"facing":90,
        "manner":"{manner}","actions":[{{"kind":"walk","to":[5,0],"pace":"{pace}","start":1.5,"end":{end}}}]}}],
        "shots":[{{"id":"s","from":0,"seconds":12,"of":"a","size":"wide","lens":35}}]}}"#
    );
    from_json(text.as_bytes()).unwrap()
}

fn figures(scene: &Scene, start: f32, end: f32) -> Vec<Figure> {
    let stage = Stage::new(scene);
    let times = (0_u16..).map(|step| f32::from(step) / 48.0 + start).take_while(|time| *time < end);
    times.flat_map(|time| stage.at(time).people).collect()
}

/// The start and the end of the nth bone of a kind.
fn bone(figure: &Figure, part: Part, nth: usize) -> (Vec3, Vec3) {
    figure.bones.iter().filter(|bone| bone.part == part).nth(nth).map(|bone| (bone.from, bone.to)).unwrap()
}

fn range(values: impl Iterator<Item = f32>) -> f32 {
    let (low, high) = values.fold((f32::MAX, f32::MIN), |(low, high), value| (low.min(value), high.max(value)));
    high - low
}

/// The bearing of the line from the left one to the right one, in degrees from square.
fn twist(figure: &Figure, part: Part) -> f32 {
    let across = bone(figure, part, 1).0 - bone(figure, part, 0).0;
    libm::atan2f(across.dot(forward(figure.facing)), across.dot(right_of(figure.facing))).to_degrees()
}

#[test]
fn a_walk_has_the_measures_of_a_real_one() {
    let walk = figures(&scene("plain", "walk", 5.0), 2.6, 5.6);
    let hips = range(walk.iter().map(|one| twist(one, Part::Thigh)));
    assert!((3.0..14.0).contains(&hips), "the hips turn {hips} degrees");
    let shoulders = range(walk.iter().map(|one| twist(one, Part::UpperArm)));
    assert!((3.0..16.0).contains(&shoulders), "the shoulders turn {shoulders} degrees");
    let against: f32 = walk.iter().map(|one| twist(one, Part::Thigh) * twist(one, Part::UpperArm)).sum();
    assert!(against < 0.0, "the shoulders turn with the hips and not against them");
    let swing = range(walk.iter().map(|one| {
        let (shoulder, wrist) = (bone(one, Part::UpperArm, 1).0, bone(one, Part::Forearm, 1).1);
        (wrist - shoulder).dot(forward(one.facing))
    }));
    assert!((0.12..0.6).contains(&swing), "the hand swings {swing} metres");
    let straightest = walk.iter().map(|one| {
        let ((shoulder, elbow), (_, wrist)) = (bone(one, Part::UpperArm, 1), bone(one, Part::Forearm, 1));
        (elbow - shoulder).angle_between(wrist - elbow).to_degrees()
    });
    let straightest = straightest.fold(f32::MAX, f32::min);
    assert!(straightest < 20.0, "the elbow never opens more than to {straightest} degrees");
    let bounce = range(walk.iter().map(|one| bone(one, Part::Trunk, 0).0.z));
    assert!((0.015..0.09).contains(&bounce), "the hips go up and down {bounce} metres");
}

#[test]
fn a_foot_that_carries_weight_does_not_slide() {
    for (manner, pace, seconds) in [("plain", "walk", 5.0), ("heavy", "stroll", 6.0), ("plain", "run", 2.0)] {
        let scene = scene(manner, pace, seconds);
        let feet = figures(&scene, 0.5, 2.0 + seconds);
        for side in [1, 3] {
            // The ball is where the first part of a foot ends and the second begins.
            let balls: Vec<Vec3> = feet.iter().map(|one| bone(one, Part::Foot, side).0).collect();
            let still = balls.windows(2).filter(|two| two[0].distance(two[1]) * 48.0 < 0.12).count();
            let slow = balls.windows(2).filter(|two| {
                let speed = two[0].truncate().distance(two[1].truncate()) * 48.0;
                two[0].z < 0.033 && two[1].z < 0.033 && speed > 0.12
            });
            let slow = slow.count();
            assert!(slow * 12 < still, "{manner} {pace}: {slow} moments slide and {still} do not");
        }
    }
}

#[test]
fn nobody_who_stands_is_frozen() {
    for manner in ["plain", "heavy", "old", "sad"] {
        let stands = figures(&scene(manner, "stroll", 6.0), 8.5, 12.0);
        let head = range(stands.iter().map(|one| one.marks.eyes.y)) + range(stands.iter().map(|one| one.marks.eyes.x));
        assert!((0.004..0.2).contains(&head), "{manner}: the head moves {head} metres");
    }
}

#[test]
fn prone_alone_gives_a_brace_and_clears_the_floor() {
    for (height, facing) in [(1.2, 0), (1.8, 67), (2.2, 180)] {
        let text = format!(
            r#"{{"version":1,"id":"floor","fps":24,"cast":[{{"id":"a","height":{height},"at":[1,2],"facing":{facing},
            "actions":[{{"kind":"pose","pose":"prone","start":1,"end":3}}]}}],
            "shots":[{{"id":"s","from":0,"seconds":5,"of":"a","size":"wide","lens":35}}]}}"#
        );
        let scene = from_json(text.as_bytes()).unwrap();
        let stage = Stage::new(&scene);
        let rise = stage.at(3.6);
        for frame in 0_u16..=420 {
            let time = 1.0 + f32::from(frame) / 120.0;
            let moment = stage.at(time);
            let actor = &moment.people[0];
            for foot in actor.bones.iter().filter(|b| b.part == Part::Foot) {
                let gap = (foot.from.z - foot.from_radius).min(foot.to.z - foot.to_radius);
                assert!(gap >= -0.005 * height, "{height} m at {time}: foot through floor by {} m", -gap);
            }
            for side in [0, 1] {
                let (knee, ankle) = bone(actor, Part::Shin, side);
                let length = knee.distance(ankle);
                assert!((length - crate::limbs::LEG[1] * height).abs() < 0.001, "{time}: shin length {length}");
            }
        }
        assert_eq!(stage.at(3.6), rise);
    }
}

#[test]
fn turning_away_from_a_ledge_keeps_each_heel_under_its_own_side() {
    let scene = from_json(&std::fs::read("../../../../../examples/ledge.scene.json").unwrap()).unwrap();
    let stage = Stage::new(&scene);
    let mut last = stage.at(5.0);
    for frame in 1_u16..=336 {
        let time = 5.0 + f32::from(frame) / 120.0;
        let now = stage.at(time);
        let helper = &now.people[1];
        let [left, right] = [0, 1].map(|side| bone(helper, Part::Thigh, side).0);
        for (foot, hip) in [(0, left), (2, right)] {
            let middle = left.midpoint(right);
            let heel = bone(helper, Part::Foot, foot).0;
            assert!((heel - middle).dot((hip - middle).with_z(0.0)) > 0.0, "{time}: heel crossed at {heel}");
        }
        for (actor, before) in now.people.iter().zip(&last.people) {
            for (foot, old) in actor.bones.iter().zip(&before.bones).filter(|(b, _)| b.part == Part::Foot) {
                let speed = foot.from.distance(old.from).max(foot.to.distance(old.to)) * 120.0;
                assert!(speed < 9.0, "{} at {time}: foot turns at {speed} m/s", actor.id);
            }
        }
        last = now;
    }
}

#[test]
fn no_joint_jumps() {
    for manner in ["plain", "heavy", "hurried", "old", "proud", "sad", "angry", "drunk", "limping"] {
        let all = figures(&scene(manner, "walk", 4.6), 0.0, 9.0);
        for two in all.windows(2) {
            for (before, after) in two[0].bones.iter().zip(&two[1].bones) {
                let speed = before.to.distance(after.to) * 48.0;
                // A foot goes about five times as fast as the body, and the trunk as fast as the body.
                let limit = if after.part == Part::Trunk { 3.2 } else { 12.0 };
                assert!(speed < limit, "{manner}: {:?} goes {speed} metres in a second", after.part);
            }
        }
    }
}
