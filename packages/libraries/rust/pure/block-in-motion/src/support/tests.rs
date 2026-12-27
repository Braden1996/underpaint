use block_in_schema::{Action, Hand, Scene, Spot, from_json};
use glam::{Quat, Vec2, Vec3};

use super::{Base, Link, Rest, Stage, Support, route};

fn ledge() -> Scene {
    from_json(include_bytes!("../../../../../../../examples/ledge.scene.json")).unwrap()
}

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.01, "{actual} vs {expected}");
}

fn balance(stage: &Stage<'_>, time: f32) -> Vec<Support> {
    let moment = stage.at(time);
    let supports = stage.support(&moment, time);
    let mut weight = 0.0;
    let mut supported = 0.0;
    for b in &supports {
        close(b.weight + b.carrying, b.ground + b.edge + b.carried + b.unsupported);
        close(b.carrying, b.loads.iter().map(|load| load.force).sum());
        assert!(b.feet[0] + b.feet[1] <= b.ground + 0.01);
        weight += b.weight;
        supported += b.ground + b.edge + b.unsupported;
    }
    close(weight, supported);
    supports
}

#[test]
fn one_reciprocal_grip_takes_weight_off_the_rim_then_the_chest_takes_over() {
    let scene = ledge();
    let stage = Stage::new(&scene);
    let before = balance(&stage, 2.0);
    close(before[0].edge, before[0].weight);
    let caught = balance(&stage, 3.1);
    let held = balance(&stage, 4.0);
    let lifted = balance(&stage, 5.5);
    let over = balance(&stage, 5.9);
    assert!(caught[0].carried > 0.0 && caught[0].carried < held[0].carried);
    assert!(lifted[0].carried > held[0].carried * 1.15);
    assert!(lifted[0].edge < held[0].edge);
    assert_eq!(held[1].loads.len(), 1);
    let load = held[1].loads[0];
    assert_eq!((load.actor, load.hand), (0, Hand::Left));
    close(load.force, held[0].carried);
    close(held[1].ground, held[1].weight + load.force);
    close(over[0].ground, over[0].weight);
    close(over[0].feet.iter().sum(), 0.0);
    assert_eq!(over[1].loads, []);
    assert_eq!(held, balance(&stage, 4.0));
}

#[test]
fn hands_past_the_end_of_a_ledge_cannot_rest_on_its_height_alone() {
    let scene = ledge();
    let stage = Stage::new(&scene);
    let mut moment = stage.at(2.0);
    for palm in &mut moment.people[0].hands {
        palm.x += 4.0;
    }
    let support = stage.support(&moment, 2.0);
    close(support[0].unsupported, support[0].weight);
    close(support[0].edge, 0.0);
}

#[test]
fn a_missed_grip_leaves_the_load_on_the_rim() {
    let mut scene = ledge();
    scene.cast[1].at = [-4.0, 1.4];
    let support = balance(&Stage::new(&scene), 3.5);
    close(support[0].edge, support[0].weight);
    assert_eq!(support[1].loads, []);
}

#[test]
fn letting_go_before_the_climber_can_brace_leaves_them_unsupported() {
    let mut scene = ledge();
    for actor in &mut scene.cast {
        for action in &mut actor.actions {
            if let Action::Reach { end, .. } = action {
                *end = 4.0;
            }
        }
    }
    // Keep both hands busy. A shoulder touch cannot take the load of a wrist grip.
    for (hand, start) in [(Hand::Left, 3.0), (Hand::Right, 4.0)] {
        scene.cast[0].actions.push(Action::Reach {
            at: "blue".into(),
            spot: Spot::Shoulder,
            hand,
            start,
            end: 5.0,
            how: None,
        });
    }
    let stage = Stage::new(&scene);
    let held = balance(&stage, 3.5);
    close(held[0].carried, held[0].weight);
    let released = balance(&stage, 4.0);
    close(released[0].unsupported, held[0].weight);
    assert_eq!(released[1].loads, []);
}

#[test]
fn standing_follows_a_moving_base_and_changing_gravity() {
    let scene = from_json(
        br#"{
        "version":1,"id":"deck","fps":24,
        "props":[{"id":"floor","at":[0,0],"size":[0.02,0.02,0.01],
                  "moves":[{"time":0,"at":[0,0],"lift":0},{"time":4,"at":[5,1],"lift":3}]}],
        "cast":[{"id":"one","height":1.75,"at":[0,0],"facing":0,"on":"floor"}],
        "causes":[{"id":"space","at":3,"does":"The pull fades","gravity":{"down":[0,0,0],"over":1}}],
        "shots":[{"id":"s","from":0,"seconds":5,"of":"one","size":"wide","lens":35}]
    }"#,
    )
    .unwrap();
    let stage = Stage::new(&scene);
    let start = balance(&stage, 0.0)[0].weight;
    assert!(start > 600.0);
    for i in 0..=24_u8 {
        let time = f32::from(i) / 8.0;
        let support = balance(&stage, time);
        close(support[0].feet.iter().sum(), start);
        close(support[0].mass, 70.0);
    }
    close(balance(&stage, 3.5)[0].ground, start * 0.5);
    close(balance(&stage, 4.0)[0].weight, 0.0);
}

#[test]
fn a_seat_can_unload_both_feet() {
    let scene = from_json(
        br#"{
        "version":1,"id":"sit","fps":24,
        "props":[{"id":"chair","at":[0,-0.42],"size":[0.45,0.45,0.45]}],
        "cast":[{"id":"one","height":1.75,"at":[0,0],"facing":0,
                 "actions":[{"kind":"pose","pose":"sit","on":"chair","start":1,"end":3}]}],
        "shots":[{"id":"s","from":0,"seconds":5,"of":"one","size":"wide","lens":35}]
    }"#,
    )
    .unwrap();
    let stage = Stage::new(&scene);
    let seated = balance(&stage, 2.0);
    close(seated[0].ground, seated[0].weight);
    close(seated[0].feet.iter().sum(), 0.0);
    close(balance(&stage, 4.0)[0].feet.iter().sum(), seated[0].weight);
}

const fn air() -> Rest {
    Rest {
        base: Base { place: Vec3::ZERO, turn: Quat::IDENTITY },
        down: Vec3::NEG_Z,
        centre: Vec3::ZERO,
        sole: [Vec2::NEG_X, Vec2::X],
        contact: [0.0; 2],
        body: 0.0,
        edge: 0.0,
        hang: 1.0,
    }
}

const fn grip(from: usize, to: usize) -> Link {
    Link { ends: [(from, Hand::Left), (to, Hand::Right)], point: Vec3::X, strength: 1.0 }
}

#[test]
fn two_people_in_free_fall_cannot_hold_each_other_up() {
    let mut support = vec![Support { weight: 700.0, ..Support::default() }; 2];
    route(&mut support, &[air(), air()], &[grip(0, 1), grip(1, 0)]);
    for person in support {
        assert_eq!(person.loads, []);
        close(person.unsupported, person.weight);
    }
}

#[test]
fn a_chain_ends_in_the_helpers_stance_and_moves_weight_to_the_loaded_side() {
    let mut support = vec![Support { weight: 700.0, ..Support::default() }; 3];
    let rests = [air(), air(), Rest { contact: [1.0; 2], ..air() }];
    route(&mut support, &rests, &[grip(0, 1), grip(1, 2)]);
    close(support[0].carried, 700.0);
    close(support[1].carried, 1400.0);
    close(support[2].ground, 2100.0);
    let [left, right] = rests[2].feet(&support[2]);
    close(left, 350.0);
    close(right, 1750.0);
}
