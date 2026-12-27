//! One run, step by step.

mod record;
mod touching;

use glam::{Quat, Vec3};
use rapier3d::prelude::RigidBodyType;

use crate::convert::{into, out, place, pose};
use crate::form::shape;
use crate::log::Touch;
use crate::own::unlike;
use crate::world::{Built, SPIN, STEP, built, hold};
use crate::{Loose, Place, World};

/// Places written down in each second.
pub const RATE: f32 = 60.0;
/// Steps between two of them.
const EACH: u32 = 4;
/// Metres in a second that a blow changes before it counts, and seconds before the same thing can be hit again.
const BLOW: f32 = 0.9;
const AGAIN: f32 = 0.12;
/// From this blow on it settles instead of dancing about. What happens after the first blow is for the video model.
const HARD: f32 = 1.5;
const CALM: f32 = 0.8;
const DULL: f32 = 5.0;
/// Radians in a second that a thing turns when it is let go. No two things let go of a wall alike.
const STIR: f32 = 0.35;
/// The fastest that something goes up after a touch, in metres in a second, and the seconds in which a push counts more.
const LOW: f32 = 0.8;
/// The fastest that something goes after a touch if it was slower before, in metres in a second.
const FAST: f32 = 6.0;
const THROWN: f32 = 0.6;
/// Seconds in which what somebody lets go of falls past them.
const PAST: f32 = 0.4;
/// Metres in a second from which on something is moving.
const MOVES: f32 = 0.3;

/// Where a loose thing is at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub place: Place,
    /// Metres in a second, and turns as radians in a second.
    pub speed: f32,
    pub spin: f32,
}

/// Everything that happened.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Past {
    /// For each loose thing its places, [`RATE`] in each second from second 0 on.
    pub tracks: Vec<Vec<Sample>>,
    pub touches: Vec<Touch>,
    /// The second at which each loose thing broke.
    pub broken: Vec<Option<f32>>,
    /// The first second at which each loose thing moved though nothing had made it.
    pub uncaused: Vec<Option<f32>>,
}

/// What a run remembers about one loose thing.
#[derive(Debug, Clone, Default)]
struct State {
    cause: Option<String>,
    freed: bool,
    held: bool,
    /// Where it is in the hand now, and a sixtieth of a second later.
    hand: Option<[Option<Place>; 2]>,
    /// Metres in a second and radians in a second that the hand gives it.
    swing: (Vec3, Vec3),
    hit: f32,
    let_go: Option<f32>,
    torn: bool,
    pushed: usize,
    /// The slide or the roll that goes on, and how much of it was a roll.
    going: Option<(Touch, f32)>,
}

/// Runs a world from second 0 on for some seconds.
pub fn run(scene: &impl World, seconds: f32) -> Past {
    let loose = scene.loose();
    let count = loose.len();
    let mut past = Past {
        tracks: vec![Vec::new(); count],
        touches: Vec::new(),
        broken: vec![None; count],
        uncaused: vec![None; count],
    };
    if loose.is_empty() {
        return past;
    }
    let states = loose.iter().map(|one| State { freed: one.freed.is_none(), hit: -1.0, ..State::default() }).collect();
    let mut run = Run { built: built(scene, &loose), scene, loose, states };
    let steps = (0_u32..).take_while(|step| second(*step) <= seconds + 1.0 / RATE);
    // Where people and carts are is asked for as often as places are written down. Between that they go evenly.
    let mut places = scene.places(0.0);
    let mut next = places.clone();
    for step in steps {
        let time = second(step);
        if step.is_multiple_of(EACH) {
            run.write(&mut past);
            run.hands(second(step));
            places = next;
            next = scene.places(second(step + EACH));
        }
        let share = f32::from(u8::try_from(step % EACH).unwrap_or(0) + 1) * RATE * STEP;
        run.drive(&places, &next, share);
        run.free(time);
        run.carry(time, share);
        run.step(time, step, &mut past);
    }
    run.finish(&mut past);
    past
}

fn second(step: u32) -> f32 {
    // Whole seconds and the rest apart, so that a long run stays exact.
    let part = |number: u32| f32::from(u16::try_from(number).unwrap_or(u16::MAX));
    part(step / 240) + part(step % 240) * STEP
}

struct Run<'a, W> {
    built: Built,
    scene: &'a W,
    loose: Vec<Loose>,
    states: Vec<State>,
}

impl<W: World> Run<'_, W> {
    fn write(&self, past: &mut Past) {
        for ((handle, _), track) in self.built.loose.iter().zip(&mut past.tracks) {
            let Some(body) = self.built.world.bodies.get(*handle) else { continue };
            let still = !body.is_dynamic();
            let (speed, spin) =
                if still { (0.0, 0.0) } else { (out(body.linvel()).length(), out(body.angvel()).length()) };
            track.push(Sample { place: place(body.position()), speed, spin });
        }
    }

    /// Takes people and carts to where they are at the end of this step.
    fn drive(&mut self, from: &[(Place, f32)], to: &[(Place, f32)], share: f32) {
        for (rider, (from, to)) in self.built.riders.iter_mut().zip(from.iter().zip(to)) {
            let Some(body) = self.built.world.bodies.get_mut(rider.handle) else { continue };
            let there = between(from.0, to.0, share);
            body.set_next_kinematic_position(pose(there));
            if (to.1 - rider.tall).abs() < 0.03 {
                continue;
            }
            rider.tall = to.1;
            let new = shape(rider.what.form, rider.what.size.with_z(to.1)).build();
            for collider in body.colliders() {
                if let Some(collider) = self.built.world.colliders.get_mut(*collider) {
                    collider.set_shape(new.shared_shape().clone());
                }
            }
        }
    }

    /// Sets free what has waited for its cause, and gives the pushes.
    fn free(&mut self, time: f32) {
        for ((one, state), (handle, _)) in self.loose.iter().zip(&mut self.states).zip(&self.built.loose) {
            let Some(body) = self.built.world.bodies.get_mut(*handle) else { continue };
            if let Some((_, cause)) = one.freed.as_ref().filter(|(at, _)| !state.freed && *at <= time) {
                state.freed = true;
                state.cause = Some(cause.clone());
                body.set_body_type(RigidBodyType::Dynamic, true);
                if one.link.is_none() {
                    body.set_angvel(into(unlike(&one.name) * STIR), true);
                }
            }
            while let Some(push) = one.pushes.get(state.pushed).filter(|push| push.time <= time) {
                state.pushed += 1;
                state.freed = true;
                state.cause = Some(push.cause.clone());
                body.set_body_type(RigidBodyType::Dynamic, true);
                body.set_linvel(body.linvel() + into(push.speed), true);
            }
        }
    }

    /// Asks where the hands are now and when places are written down again.
    fn hands(&mut self, time: f32) {
        for (index, (one, state)) in self.loose.iter().zip(&mut self.states).enumerate() {
            let near = one.carried.iter().any(|(from, to, _)| from - 2.0 / RATE < time && time < *to);
            state.hand = near.then(|| [0.0, 1.0 / RATE].map(|later| self.scene.carried(index, time + later)));
        }
    }

    /// What somebody has in the hand goes with the hand, and leaves it with the speed of the hand.
    fn carry(&mut self, time: f32, share: f32) {
        let world = &mut self.built.world;
        for (index, (one, state)) in self.loose.iter().zip(&mut self.states).enumerate() {
            let Some(body) = self.built.loose.get(index).and_then(|(handle, _)| world.bodies.get_mut(*handle)) else {
                continue;
            };
            let holder = one.carried.iter().find(|(from, to, _)| (*from..*to).contains(&(time + STEP)));
            // At its first and its last moment only one end of the way is in the hand.
            let there = state.hand.and_then(|hand| match hand {
                [Some(now), Some(next)] => Some(between(now, next, share)),
                [one, other] => one.or(other),
            });
            if holder.is_some() {
                if !state.held {
                    state.held = true;
                    body.set_body_type(RigidBodyType::KinematicPositionBased, true);
                    hold(body, false, &mut world.colliders);
                    if let Some(there) = there {
                        body.set_position(pose(there), true);
                    }
                }
                if let Some(there) = there {
                    body.set_next_kinematic_position(pose(there));
                }
                // The hand has moved evenly for some steps, so this is its speed and not the jump into it.
                if let Some([Some(now), Some(next)]) = state.hand {
                    let turn = next.turn * now.turn.inverse();
                    let turn = if turn.w < 0.0 { -turn } else { turn };
                    state.swing = ((next.centre - now.centre) * RATE, turn.xyz() * 2.0 * RATE);
                }
            } else if state.held {
                (state.held, state.freed, state.let_go) = (false, true, Some(time));
                let last = one.carried.iter().rev().find(|(_, to, _)| *to <= time + STEP);
                state.cause = last.map(|(_, _, who)| who.clone());
                let (speed, spin) = (into(state.swing.0), into(state.swing.1));
                body.set_body_type(RigidBodyType::Dynamic, true);
                body.set_linvel(speed, true);
                body.set_angvel(spin, true);
            } else if state.let_go.is_some_and(|since| time > since + PAST) {
                state.let_go = None;
                hold(body, true, &mut world.colliders);
            }
        }
    }

    fn step(&mut self, time: f32, step: u32, past: &mut Past) {
        let gravity = self.scene.gravity(time);
        self.built.world.gravity = into(gravity.pull);
        let speeds: Vec<Vec3> = self.built.loose.iter().map(|(handle, _)| self.speed(*handle)).collect();
        self.built.world.step();
        let causes: Vec<Option<String>> = self.states.iter().map(|state| state.cause.clone()).collect();
        for (index, before) in speeds.into_iter().enumerate() {
            let Some((handle, _)) = self.built.loose.get(index).copied() else { continue };
            let moving = self.built.world.bodies.get(handle).is_some_and(rapier3d::prelude::RigidBody::is_dynamic);
            if !moving {
                continue;
            }
            self.tear(index, time, past);
            let contact = touching::strongest(&self.built, handle);
            if contact.is_some() {
                self.tame(index, time, gravity.pull, before.length());
            }
            let now = self.speed(handle);
            let change = now - before - gravity.pull * STEP;
            let blow = change.length();
            let state = &mut self.states[index];
            if state.cause.is_none() && now.length().max(blow) > MOVES {
                let by = contact.as_ref().and_then(|contact| {
                    let owner = &self.built.owners[contact.owner];
                    owner.loose.map_or_else(
                        || owner.driven.map(|_| owner.name.clone()),
                        |other| causes.get(other).cloned().flatten(),
                    )
                });
                state.cause = by.or_else(|| gravity.cause.clone());
                if state.cause.is_none() && past.uncaused[index].is_none() {
                    past.uncaused[index] = Some(time);
                }
            }
            if step.is_multiple_of(EACH) {
                self.go_on(index, time, contact.as_ref(), past);
            }
            if let Some(contact) = contact.filter(|_| blow > BLOW) {
                self.hit(index, (time, change), &contact, past);
            }
            let state = &self.states[index];
            let calm = time - state.hit < CALM && state.hit >= 0.0 || past.broken[index].is_some();
            if let Some(body) = self.built.world.bodies.get_mut(handle) {
                body.set_angular_damping(if calm { DULL } else { SPIN });
            }
        }
    }

    /// Somebody who runs into a table pushes it with more than they weigh, because nothing pushes them. So what is touched
    /// goes aside and not up, and no faster than a runner: a table that flies is an answer that no video model would give.
    fn tame(&mut self, index: usize, time: f32, pull: Vec3, before: f32) {
        let (one, (handle, _)) = (&self.loose[index], self.built.loose[index]);
        let pushed = one.pushes.iter().any(|push| (0.0..THROWN).contains(&(time - push.time)));
        let Some(body) = self.built.world.bodies.get_mut(handle).filter(|_| !pushed && one.link.is_none()) else {
            return;
        };
        let (speed, up) = (out(body.linvel()), (-pull).normalize_or_zero());
        let low = speed - up * (speed.dot(up) - LOW).max(0.0);
        let calm = low.clamp_length_max(before.max(FAST));
        if calm != speed {
            body.set_linvel(into(calm), true);
        }
    }

    fn speed(&self, handle: rapier3d::prelude::RigidBodyHandle) -> Vec3 {
        self.built.world.bodies.get(handle).map_or(Vec3::ZERO, |body| out(body.linvel()))
    }
}

/// A place on the way from one to another.
pub(crate) fn between(from: Place, to: Place, share: f32) -> Place {
    let near = if from.turn.dot(to.turn) < 0.0 { -to.turn } else { to.turn };
    let turn = Quat::from_vec4(glam::Vec4::from(from.turn).lerp(glam::Vec4::from(near), share)).normalize();
    Place { centre: from.centre.lerp(to.centre, share), turn }
}

impl Past {
    /// Where a loose thing is at any second: at its first place before the run, and at its last one after it.
    pub fn at(&self, loose: usize, time: f32) -> Option<Sample> {
        let track = self.tracks.get(loose)?;
        let last = track.len().checked_sub(1)?;
        let step = (time.max(0.0) * RATE).min(65_000.0);
        let index = (0..=last).nth(whole(step)).unwrap_or(last);
        let (from, to) = (track.get(index)?, track.get((index + 1).min(last))?);
        let share = (step - libm::floorf(step)).clamp(0.0, 1.0);
        let mix = |a: f32, b: f32| (b - a) * share + a;
        Some(Sample {
            place: between(from.place, to.place, share),
            speed: mix(from.speed, to.speed),
            spin: mix(from.spin, to.spin),
        })
    }
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a small number that is not below 0")]
const fn whole(step: f32) -> usize {
    step as usize
}
