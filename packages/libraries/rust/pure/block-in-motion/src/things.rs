//! Where each thing is: in a hand, on what carries it, swung open, or fallen.

use block_in_schema::{Action, Hand, Key, Prop};
use glam::{Vec2, Vec3};

use crate::body::Figure;
use crate::falls::whole;
use crate::ride::{Base, formed, stood};
use crate::solid::{Guise, Solid, in_hand};
use crate::stage::Stage;
use crate::time::{glide, smooth};

/// One measured departure, shared by the prop, the guide and anyone looking at it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Flight<'a> {
    prop: &'a str,
    start: f32,
    first: f32,
    until: f32,
    from: Base,
    facing: f32,
}

/// Only a position after release overrides the ordinary drop.
fn destination(prop: &Prop, after: f32) -> Option<f32> {
    prop.moves.iter().find(|k| k.time > after && (k.at.is_some() || k.lift.is_some())).map(|k| k.time)
}

/// Horizontal and vertical keys independently place the base of the prop.
fn position(solid: &mut Solid, prop: &Prop, time: f32, keys: impl Iterator<Item = Key> + Clone) {
    let at = glide(keys.clone().filter_map(|k| Some((k.time, k.at?))), time).unwrap_or(prop.at);
    let [lift] = glide(keys.filter_map(|k| Some((k.time, [k.lift?]))), time).unwrap_or([prop.lift]);
    solid.centre = Vec2::from(at).extend(lift) + solid.axes[2] * (solid.size.z * 0.5);
}

impl Stage<'_> {
    /// Sample releases in order once the final poses are available. A gift remains
    /// attached to the receiving palm. Keys beyond a later pickup belong to that hold.
    pub(crate) fn launch(&mut self) {
        let mut releases: Vec<_> = self
            .keeps
            .iter()
            .filter_map(|keep| {
                let prop = self.scene.props.iter().find(|p| p.id == keep.prop)?;
                if prop.body.is_some() || prop.on.is_some() || prop.moves.is_empty() || keep.start >= keep.end {
                    return None;
                }
                let release = keep.end;
                let first = destination(prop, release)?;
                let until = self
                    .keeps
                    .iter()
                    .filter(|k| k.prop == keep.prop && k.start >= release)
                    .map(|k| k.start)
                    .fold(f32::INFINITY, f32::min);
                (first <= until).then_some((keep, prop, first, until))
            })
            .collect();
        releases.sort_by(|a, b| a.0.end.total_cmp(&b.0.end));
        for group in releases.chunk_by(|a, b| a.0.end.total_cmp(&b.0.end).is_eq()) {
            let before = group[0].0.end.next_down();
            let people = self.people(before);
            for &(keep, prop, first, until) in group {
                let hand = in_hand(prop, keep, &people[keep.person], keep.turn(&self.scene.cast, before));
                self.flights.push(Flight {
                    prop: keep.prop,
                    start: keep.end,
                    first,
                    until,
                    from: Base::of(&hand),
                    facing: hand.facing,
                });
            }
        }
    }

    /// The hand supplies the first world key, even when a rough start was specified.
    /// Keep the ordinary interpolation of sparse horizontal and vertical channels.
    fn flight(&self, prop: &Prop, time: f32) -> Option<Solid> {
        if prop.moves.is_empty() {
            return None;
        }
        let flight = self.flights.iter().find(|f| f.prop == prop.id && (f.start..=f.until).contains(&time))?;
        let keys = prop.moves.iter().filter(|k| k.time > flight.start && k.time <= flight.until);
        let origin = flight.from.place;
        let start =
            Key { time: flight.start, at: Some(origin.truncate().into()), lift: Some(origin.z), ..Key::default() };
        let mut solid = stood(prop, time, None);
        // Ease out of the hand's orientation by the first move in space.
        if time < flight.first {
            let share = smooth((time - flight.start) / (flight.first - flight.start));
            let turn = flight.from.turn.lerp(Base::of(&solid).turn, share);
            solid.axes = [turn * Vec3::X, turn * Vec3::Y, turn * Vec3::Z];
            solid.facing = flight.facing + crate::turn_between(flight.facing, solid.facing) * share;
            solid.size = Vec3::from(prop.size).lerp(solid.size, share);
        }
        position(&mut solid, prop, time, std::iter::once(start).chain(keys.copied()));
        Some(solid)
    }

    /// A hand depends on where we look. Use the carrier until release, then
    /// follow the free path without asking for another pose.
    pub(crate) fn prop_target(&self, prop: &Prop, time: f32) -> Vec3 {
        let before = self.keeps.iter().filter(|keep| keep.prop == prop.id && keep.start <= time);
        let Some(keep) = before.max_by(|a, b| a.start.total_cmp(&b.start)) else {
            return self.lying(prop, time).centre;
        };
        if time >= keep.end
            && let Some(flying) = self.flight(prop, time)
        {
            return flying.centre;
        }
        let when = time.min(keep.end);
        let holder = self.tracks[keep.person].place(when);
        let high = if time < keep.end { self.scene.cast[keep.person].height * 0.55 } else { prop.size[2] / 2.0 };
        let place = holder.extend(high);
        self.raft(keep.person, when).map_or(place, |base| base.out(place))
    }

    pub(crate) fn solids(&self, time: f32, people: &[Figure]) -> Vec<Solid> {
        let props = self.scene.props.iter();
        props
            .map(|prop| {
                let solid = self.solid(prop, time, people);
                Solid { guise: self.guise(prop, &solid), ..solid }
            })
            .collect()
    }

    /// What the plain guide shows in the place of a prop.
    fn guise(&self, prop: &Prop, solid: &Solid) -> Guise {
        let on = |prop: &Prop| self.scene.props.iter().find(|one| Some(&one.id) == prop.on.as_ref());
        // The lint finds props that carry each other. Here the walk only has to end.
        let mut below = std::iter::successors(on(prop), |one| on(one)).take(self.scene.props.len());
        if below.any(|one| one.guide.is_some()) {
            return Guise::Covered;
        }
        let Some(forms) = &prop.guide else { return Guise::Itself };
        Guise::Forms(forms.iter().map(|form| formed(form, solid)).collect())
    }

    pub(crate) fn solid(&self, prop: &Prop, time: f32, people: &[Figure]) -> Solid {
        let kept = self.keeps.iter().find(|keep| keep.prop == prop.id && (keep.start..keep.end).contains(&time));
        let holder = kept.and_then(|keep| Some((keep, people.get(keep.person)?)));
        if let Some((keep, person)) = holder {
            return in_hand(prop, keep, person, keep.turn(&self.scene.cast, time));
        }
        self.unheld(prop, time, people)
    }

    /// A prop that no hand has: on its carrier, or where it lies.
    pub(crate) fn unheld(&self, prop: &Prop, time: f32, people: &[Figure]) -> Solid {
        if let Some(solid) = self.fallen(prop, time) {
            return solid;
        }
        let Some(name) = &prop.on else { return self.lying(prop, time) };
        if let Some(person) = people.iter().find(|person| person.id == *name) {
            return stood(prop, time, Some((name, Base::body(person, prop.spot.unwrap_or_default()))));
        }
        let carrier = self.scene.props.iter().find(|one| one.id == *name && one.on.as_ref() != Some(&prop.id));
        let carrier = carrier.map(|carrier| self.solid(carrier, time, people));
        let root = carrier.as_ref().map(|carrier| (carrier.root.as_deref().unwrap_or(name), Base::of(carrier)));
        let mut solid = stood(prop, time, root);
        // The parts of something that broke are in its heap.
        let whole = self.falls.as_ref().and_then(|falls| Some(falls.broken(&whole(self.scene, prop)?.id, time)));
        solid.size *= (1.0 - whole.unwrap_or(0.0)).max(0.001);
        solid
    }

    /// Where physics has taken it.
    fn fallen(&self, prop: &Prop, time: f32) -> Option<Solid> {
        self.falls.as_ref()?.solid(self.scene, prop, time)
    }

    /// A prop that nobody holds: where it was put, where it fell, or how far it has swung open.
    pub(crate) fn lying(&self, prop: &Prop, time: f32) -> Solid {
        if let Some(solid) = self.fallen(prop, time) {
            return solid;
        }
        if let Some(solid) = self.flight(prop, time) {
            return solid;
        }
        let solid = self.swung(prop, time);
        let last = self.keeps.iter().filter(|keep| keep.prop == prop.id && keep.end <= time);
        let Some(keep) = last.max_by(|a, b| a.end.total_cmp(&b.end)) else { return solid };
        // Early gaze sampling during motion matching can follow a child of a held prop.
        if self.takes.is_empty() {
            return solid;
        }
        let holder = self.figure(keep.person, keep.end - 0.001, [None; 2]);
        let turn = keep.turn(&self.scene.cast, keep.end);
        let from = in_hand(prop, keep, &holder, turn);
        let since = time - keep.end;
        // It falls on the highest thing below it.
        let below = self.scene.props.iter().filter(|other| other.id != prop.id && other.on.is_none());
        let below = below.map(|other| stood(other, time, None));
        let tops = below.filter(|other| {
            let local = other.local(from.centre).abs();
            local.x < other.size.x / 2.0 && local.y < other.size.y / 2.0 && other.centre.z < from.centre.z
        });
        let floor = tops.map(|other| other.size.z.mul_add(0.5, other.centre.z)).fold(0.0, f32::max);
        let high = 4.9_f32.mul_add(-since * since, from.centre.z).max(floor + prop.size[2] / 2.0);
        Solid { centre: from.centre.with_z(high), ..solid.turned(from.facing + turn) }
    }

    fn swung(&self, prop: &Prop, time: f32) -> Solid {
        let mut solid = stood(prop, time, None);
        // A future flight must not move the pickup target to its first airborne key.
        if prop.body.is_none()
            && !prop.moves.is_empty()
            && let Some(pickup) =
                self.keeps.iter().filter(|k| k.prop == prop.id).min_by(|a, b| a.start.total_cmp(&b.start))
            && time <= pickup.start
            && destination(prop, pickup.end).is_some()
        {
            let early = prop.moves.iter().filter(|k| k.time <= pickup.start);
            position(&mut solid, prop, time, early.copied());
        }
        for action in self.scene.cast.iter().flat_map(|person| &person.actions) {
            if let Action::Open { prop: name, hinge, degrees, start, end, .. } = action
                && *name == prop.id
                && time > *start
            {
                let turn = degrees * smooth((time - start) / (end - start).max(0.05));
                let edge = if *hinge == Hand::Left { -0.5 } else { 0.5 } * solid.size.x;
                let pivot = solid.centre + solid.axes[0] * edge;
                let facing = solid.facing + turn;
                solid = solid.turned(facing);
                solid.centre = pivot - solid.axes[0] * edge;
            }
        }
        solid
    }
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Action, Hand, Key, Scene, from_json};
    use glam::Vec3;

    use super::Stage;

    fn scene() -> Scene {
        from_json(
            br#"{
            "version":1,"id":"flight","fps":24,
            "props":[
                {"id":"bird","at":[9,9],"size":[0.4,0.5,0.8],"movedBy":"its wings",
                 "guide":[{"at":[0,0],"size":[0.4,0.5,0.8]}],
                 "moves":[{"time":2,"at":[9,9],"lift":6},{"time":2.5,"lift":5},
                          {"time":3,"at":[3,7]},{"time":4,"lift":2,"at":[5,8]}]},
                {"id":"bell","at":[0,0],"size":[0.1,0.1,0.1],"on":"bird"},
                {"id":"deck","at":[0,0],"size":[3,3,0.01],"lift":2,
                 "moves":[{"time":0,"at":[0,0]},{"time":4,"at":[4,0]}]}
            ],
            "cast":[{"id":"one","height":1.8,"at":[0,0],"facing":60,"on":"deck",
                     "actions":[{"kind":"hold","prop":"bird","hand":"left","grip":"middle","start":0,"end":2},
                                {"kind":"look","at":"bird","start":2.1}]}],
            "shots":[{"id":"s","from":0,"seconds":4,"of":"bird","size":"wide","lens":35}]
        }"#,
        )
        .unwrap()
    }

    #[test]
    fn the_real_palm_on_a_moving_deck_becomes_the_start_of_authored_flight() {
        let scene = scene();
        let stage = Stage::new(&scene);
        let held = stage.at(2.0_f32.next_down());
        let released = stage.at(2.0);
        assert!(stage.state("bird", 2.0).held.is_none());
        assert!(held.props[0].centre.z > 2.5);
        for (a, b) in held.props.iter().zip(&released.props).take(2) {
            assert!(a.centre.distance(b.centre) < 1e-5);
            assert!(a.axes[1].distance(b.axes[1]) < 1e-5);
        }
        let half = stage.at(2.5).props[0].centre;
        assert!((half.z - 5.4).abs() < 1e-5);
        assert!(half.y > held.props[0].centre.y && half.y < 7.0);
        assert_eq!(stage.at(3.0).props[0].centre.truncate().to_array(), [3.0, 7.0]);
        let end = stage.at(4.0).props[0].centre;
        assert!(end.distance(Vec3::new(5.0, 8.0, 2.4)) < 1e-5);
        for time in [3.8, 2.1, 3.0, 2.5] {
            assert_eq!(stage.prop_target(&scene.props[0], time), stage.at(time).props[0].centre);
        }
    }

    #[test]
    fn a_take_beginning_after_release_uses_the_same_departure() {
        let mut scene = scene();
        scene.props[0].moves.remove(0);
        let stage = Stage::new(&scene);
        let mut take = scene.clone();
        take.shots[0].lens = 52.0;
        let same = stage.refilm(&take);
        let mut cut = take.clone();
        cut.shots[0].from = 2.25;
        cut.shots[0].seconds = 1.75;
        let sliced = stage.refilm(&cut);
        for time in [3.2, 2.25, 3.9, 2.6] {
            let expected = stage.at(time).props;
            assert_eq!(sliced.at(time).props, expected);
            assert_eq!(same.at(time).props, expected);
        }
    }

    #[test]
    fn later_flight_keys_do_not_move_a_pickup() {
        let mut scene = scene();
        scene.props[0].at = [1.0, 0.3];
        scene.props[0].lift = 2.0;
        if let Action::Hold { start, .. } = &mut scene.cast[0].actions[0] {
            *start = 1.0;
        }
        let stage = Stage::new(&scene);
        let before = stage.at(0.5).props[0].centre;
        assert!(before.distance(Vec3::new(1.0, 0.3, 2.4)) < 1e-5);
        assert_eq!(stage.lying(&scene.props[0], 1.0).centre, before);
        assert_eq!(stage.flights.len(), 1);
    }

    #[test]
    fn a_gift_leaves_the_last_hand_only() {
        let mut scene = scene();
        let mut other = scene.cast[0].clone();
        "two".clone_into(&mut other.id);
        other.at = [0.6, 0.5];
        other.facing = 240.0;
        other.actions.clear();
        scene.cast.push(other);
        scene.cast[0].actions.insert(
            1,
            Action::Give { prop: "bird".into(), to: "two".into(), hand: Hand::Right, start: 1.0, how: None },
        );
        let stage = Stage::new(&scene);
        assert_eq!(stage.flights.len(), 1);
        assert_eq!(stage.state("bird", 1.5).held.map(|h| h.0), Some("two"));
        let before = stage.at(2.0_f32.next_down()).props[0].centre;
        assert!(stage.at(2.0).props[0].centre.distance(before) < 1e-5);
    }

    #[test]
    fn a_glow_or_earlier_move_does_not_suspend_a_drop_and_an_attachment_stays_local() {
        let mut scene = scene();
        scene.props[0].moves = vec![
            Key { time: 2.0, at: Some([0.0, 0.0]), ..Key::default() },
            Key { time: 3.0, shine: Some(0.5), ..Key::default() },
        ];
        let stage = Stage::new(&scene);
        assert_eq!(stage.flights.len(), 0);
        assert!(stage.at(3.0).props[0].centre.z < stage.at(2.0).props[0].centre.z - 0.3);
        scene.props[0].on = Some("deck".into());
        scene.props[0].moves[1].at = Some([0.0, 0.0]);
        let parented = Stage::new(&scene);
        assert_eq!(parented.flights.len(), 0);
        let moment = parented.at(3.0);
        assert_eq!(moment.props[0].centre.truncate(), moment.props[2].centre.truncate());
    }
}
