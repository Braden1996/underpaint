//! Whole runs of small worlds.

use glam::{Quat, Vec3};

use crate::{Driven, Form, Gravity, Kind, Link, Loose, Past, Piece, Place, Still, World, run};

#[derive(Default)]
struct Room {
    loose: Vec<Loose>,
    /// Somebody who runs along the ground at this speed, from 2 metres in front of the middle.
    runner: Option<f32>,
}

impl World for Room {
    fn still(&self) -> Vec<Still> {
        Vec::new()
    }
    fn driven(&self) -> Vec<Driven> {
        let size = Vec3::new(0.4, 0.4, 1.7);
        self.runner.iter().map(|_| Driven { name: "runner".to_owned(), size, form: Form::Capsule }).collect()
    }
    fn loose(&self) -> Vec<Loose> {
        self.loose.clone()
    }
    fn places(&self, time: f32) -> Vec<(Place, f32)> {
        let place =
            |speed: &f32| Place { centre: Vec3::new(0.0, speed.mul_add(time, -2.0), 0.85), turn: Quat::IDENTITY };
        self.runner.iter().map(|speed| (place(speed), 1.7)).collect()
    }
    fn carried(&self, _: usize, _: f32) -> Option<Place> {
        None
    }
    fn gravity(&self, _: f32) -> Gravity {
        Gravity { pull: Vec3::NEG_Z * 9.81, cause: None }
    }
    fn ground(&self) -> Option<f32> {
        Some(0.0)
    }
}

/// A block of 40 centimetres whose base is this high.
fn block(name: &str, high: f32) -> Loose {
    let place = Place { centre: Vec3::Z * (high + 0.2), turn: Quat::IDENTITY };
    Loose {
        name: name.to_owned(),
        pieces: vec![Piece { place, size: Vec3::splat(0.4), form: Form::Block }],
        mass: 20.0,
        bounce: 0.05,
        grip: 0.5,
        link: None,
        freed: Some((1.0, "cut".to_owned())),
        pushes: Vec::new(),
        breaks: None,
        carried: Vec::new(),
    }
}

fn high(past: &Past, time: f32) -> f32 {
    past.at(0, time).unwrap().place.centre.z
}

#[test]
fn a_block_waits_for_its_cause_falls_in_one_go_and_stays_down() {
    let past = run(&Room { loose: vec![block("a", 2.0)], ..Room::default() }, 4.0);
    assert!((high(&past, 0.98) - 2.2).abs() < 1e-3);
    // Two metres take 0.64 seconds.
    assert!((high(&past, 1.4) - (2.2 - 4.905 * 0.16)).abs() < 0.04, "{}", high(&past, 1.4));
    let hit = past.touches.iter().find(|touch| touch.kind == Kind::Hit).unwrap();
    assert!((hit.start - 1.63).abs() < 0.05 && hit.cause.as_deref() == Some("cut"), "{hit:?}");
    // It never comes back up far: what happens after the first blow is for the video model.
    assert!((0..50).all(|look| high(&past, 1.75 + f32::from(u8::try_from(look).unwrap()) / 25.0) < 0.36));
}

#[test]
fn a_door_in_its_grooves_does_not_tip() {
    let door = Loose { link: Some(Link::Rail { along: Vec3::Z }), ..block("door", 1.5) };
    let past = run(&Room { loose: vec![door], ..Room::default() }, 3.0);
    let end = past.at(0, 2.9).unwrap().place;
    assert!((end.centre.z - 0.2).abs() < 0.03 && end.turn.dot(Quat::IDENTITY).abs() > 0.9999, "{end:?}");
}

#[test]
fn what_breaks_breaks_once_and_is_one_record() {
    let past = run(&Room { loose: vec![Loose { breaks: Some(3.0), ..block("vase", 2.0) }], ..Room::default() }, 3.0);
    let loud: Vec<Kind> = past.touches.iter().filter(|touch| touch.speed > 3.0).map(|touch| touch.kind).collect();
    assert_eq!(loud, [Kind::Break]);
    assert!(past.broken[0].is_some());
}

#[test]
fn two_equal_things_do_not_fall_in_step_and_the_same_world_gives_the_same_run() {
    let one = |name: &str| run(&Room { loose: vec![block(name, 2.0)], ..Room::default() }, 3.0);
    assert_eq!(one("a"), one("a"));
    let turned = |past: &Past| past.at(0, 1.5).unwrap().place.turn;
    assert!(turned(&one("a")).dot(turned(&one("b"))).abs() < 0.9999);
}

#[test]
fn what_somebody_runs_into_goes_aside_and_does_not_fly() {
    let chair = Loose { freed: None, ..block("chair", 0.0) };
    let past = run(&Room { loose: vec![chair], runner: Some(8.0) }, 2.0);
    let looks = (0..100).map(|look| past.at(0, f32::from(u8::try_from(look).unwrap()) / 50.0).unwrap());
    let (high, fast) =
        looks.fold((0.0_f32, 0.0_f32), |(high, fast), one| (high.max(one.place.centre.z), fast.max(one.speed)));
    assert!(fast > 1.0 && fast < 6.5 && high < 0.6, "{fast} m/s, {high} m high");
}
