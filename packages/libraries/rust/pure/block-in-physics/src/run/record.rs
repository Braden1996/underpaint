//! Writes down what touches what.

use glam::Vec3;

use super::touching::Contact;
use super::{AGAIN, HARD, Past, Run};
use crate::log::{Kind, Touch};
use crate::world::STEP;
use crate::{Link, World};

impl<W: World> Run<'_, W> {
    pub(super) fn hit(&mut self, index: usize, (time, change): (f32, Vec3), contact: &Contact, past: &mut Past) {
        let blow = change.length();
        let (one, state) = (&self.loose[index], &mut self.states[index]);
        let again = past.touches.iter().rev().take_while(|touch| time - touch.start < AGAIN);
        if again.into_iter().any(|touch| touch.what == index && matches!(touch.kind, Kind::Hit | Kind::Break)) {
            return;
        }
        if blow > HARD {
            state.hit = time;
        }
        let touch = Touch {
            kind: Kind::Hit,
            start: time,
            end: time,
            what: index,
            with: self.built.owners[contact.owner].name.clone(),
            at: contact.at,
            speed: blow,
            mass: one.mass,
            impulse: one.mass * blow,
            reaction: -change * one.mass,
            cause: state.cause.clone(),
            speeds: Vec::new(),
        };
        let breaks = one.breaks.is_some_and(|least| blow >= least) && past.broken[index].is_none();
        if breaks {
            past.broken[index] = Some(time);
        }
        let kind = if breaks { Kind::Break } else { Kind::Hit };
        past.touches.push(Touch { kind, ..touch });
    }

    /// A hook gives way when it is pulled too hard.
    pub(super) fn tear(&mut self, index: usize, time: f32, past: &mut Past) {
        let (one, state) = (&self.loose[index], &mut self.states[index]);
        let Some(Link::Hang { holds: Some(holds), hook }) = one.link else { return };
        let Some(joint) = self.built.loose[index].1.filter(|_| !state.torn && time > 0.1) else { return };
        let pull =
            self.built.world.impulse_joints.get(joint).map_or(0.0, |joint| {
                Vec3::new(joint.impulses[0], joint.impulses[1], joint.impulses[2]).length() / STEP
            });
        if pull > one.mass * 9.81 * holds {
            state.torn = true;
            self.built.world.remove_impulse_joint(joint);
            past.touches.push(Touch {
                kind: Kind::Tear,
                start: time,
                end: time,
                what: index,
                with: "hook".to_owned(),
                at: hook,
                speed: 0.0,
                mass: one.mass,
                impulse: pull * STEP,
                reaction: Vec3::ZERO,
                cause: state.cause.clone().or_else(|| self.scene.gravity(time).cause),
                speeds: Vec::new(),
            });
        }
    }

    /// Follows what slides or rolls over something.
    pub(super) fn go_on(&mut self, index: usize, time: f32, contact: Option<&Contact>, past: &mut Past) {
        /// Metres in a second from which on it can be heard, seconds that it may leave the ground, and the least it lasts.
        const HEARD: f32 = 0.4;
        const HOP: f32 = 0.1;
        const LASTS: f32 = 0.2;
        let (one, state) = (&self.loose[index], &mut self.states[index]);
        let over = contact.filter(|contact| contact.along > HEARD && past.broken[index].is_none());
        if let Some(contact) = over {
            let with = &self.built.owners[contact.owner].name;
            let (touch, turns) = state.going.get_or_insert_with(|| {
                let start = Touch {
                    kind: Kind::Slide,
                    start: time,
                    end: time,
                    what: index,
                    with: with.clone(),
                    at: contact.at,
                    speed: 0.0,
                    mass: one.mass,
                    impulse: 0.0,
                    reaction: Vec3::ZERO,
                    cause: state.cause.clone(),
                    speeds: Vec::new(),
                };
                (start, 0.0)
            });
            (touch.end, touch.speed) = (time, touch.speed.max(contact.along));
            if touch.speeds.last().is_none_or(|[last, _]| time - last > 0.09) {
                touch.speeds.push([time, contact.along]);
            }
            let size = one.pieces.first().map_or(0.1, |piece| piece.size.min_element() / 2.0);
            *turns += if contact.spin * size > 0.4 * contact.along { 1.0 } else { -1.0 };
        }
        if state.going.as_ref().is_some_and(|(touch, _)| time - touch.end > HOP)
            && let Some((touch, turns)) = state.going.take()
            && touch.end - touch.start >= LASTS
        {
            past.touches.push(Touch { kind: if turns > 0.0 { Kind::Roll } else { Kind::Slide }, ..touch });
        }
    }

    pub(super) fn finish(self, past: &mut Past) {
        for (touch, turns) in self.states.into_iter().filter_map(|state| state.going) {
            if touch.end - touch.start >= 0.2 {
                past.touches.push(Touch { kind: if turns > 0.0 { Kind::Roll } else { Kind::Slide }, ..touch });
            }
        }
        past.touches.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.what.cmp(&b.what)));
    }
}
