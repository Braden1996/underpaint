//! Where each hand goes at one moment.

use block_in_schema::{Grip, Hand, Pose, Spot};
use glam::Vec3;

use crate::Stage;
use crate::act::{Contact, Goal, Keep, Touch, posture};
use crate::body::{Figure, trunk};
use crate::joint::right_of;
use crate::solid::{Solid, on_body};

fn shoulder(figure: &Figure, hand: Hand) -> Vec3 {
    let side = if hand == Hand::Right { 1.0 } else { -1.0 };
    figure.marks.shoulders + right_of(figure.facing) * (side * 0.106 * figure.trunk)
}

impl Stage<'_> {
    /// The hands of everybody who hangs, as if they reached for nothing else.
    pub(crate) fn clings(&self, index: usize, time: f32) -> [Option<Touch>; 2] {
        [Hand::Left, Hand::Right].map(|hand| self.cling(index, time, hand))
    }

    fn cling(&self, index: usize, time: f32, hand: Hand) -> Option<Touch> {
        let edges = self.contacts[index].iter().filter(|one| one.hand == hand && matches!(one.goal, Goal::Edge(_)));
        let share = edges.map(|one| one.share(time).0).fold(0.0, f32::max);
        let full =
            |keep: &&Keep<'_>| keep.person == index && keep.hand == hand && (keep.start..keep.end).contains(&time);
        if share <= 0.0 || self.keeps.iter().any(|keep| full(&keep)) {
            return None;
        }
        let side = if hand == Hand::Right { 1.0 } else { -1.0 };
        let place = self.edge(index, time, Pose::Hang)?.grasp(side, trunk(&self.scene.cast[index]));
        Some(Touch { place, share, back: 0.0, fist: false, shut: false, holds: share })
    }

    pub(crate) fn touches(&self, index: usize, time: f32, people: &[Figure], props: &[Solid]) -> [Option<Touch>; 2] {
        [Hand::Left, Hand::Right].map(|hand| {
            let cling = self.cling(index, time, hand);
            // The contact that is nearest in time wins, so that one goes over into the next.
            let reaches = |one: &&Contact<'_>| one.hand == hand && !matches!(one.goal, Goal::Edge(_));
            let shares = self.contacts[index].iter().filter(reaches).map(|contact| {
                let (share, back) = contact.share(time);
                (contact, share, back)
            });
            let nearest = shares.max_by(|a, b| (a.1 + a.2).total_cmp(&(b.1 + b.2)));
            let Some((contact, share, back)) = nearest.filter(|(_, share, back)| share + back > 0.0) else {
                return cling;
            };
            let Some(place) = self.goal(contact, index, time, people, props) else { return cling };
            let place = self.short(contact, index, &people[index], place);
            let place = self.raft(index, time).map_or(place, |raft| raft.into(place));
            let shut = matches!(contact.goal, Goal::Body(_, Spot::Wrist));
            let touch = Touch { place, share, back, fist: contact.blow, shut, holds: 0.0 };
            // A hand that lets go of an edge goes straight from there to the other place.
            Some(cling.map_or(touch, |cling| Touch {
                place: cling.place.lerp(place, share),
                share: cling.share.max(share),
                holds: cling.share * (1.0 - share),
                ..touch
            }))
        })
    }

    /// Where two people hold each other by the wrist: between their shoulders, on a line from one to the other.
    fn clasp(&self, contact: &Contact<'_>, index: usize, time: f32, people: &[Figure]) -> Option<Vec3> {
        let Goal::Body(name, Spot::Wrist) = contact.goal else { return None };
        let who = people.iter().position(|person| person.id == name)?;
        let back = self.contacts[who].iter().find(|one| {
            matches!(one.goal, Goal::Body(name, Spot::Wrist) if name == people[index].id) && one.share(time).0 > 0.0
        })?;
        let (mine, other) = (shoulder(&people[index], contact.hand), shoulder(&people[who], back.hand));
        let way = (other - mine).normalize_or(Vec3::Z);
        Some(mine.midpoint(other) + way * (0.04 * people[who].trunk))
    }

    /// Where a hand has to be, so that what it holds lands on the place.
    pub(crate) fn short(&self, contact: &Contact<'_>, index: usize, person: &Figure, place: Vec3) -> Vec3 {
        let held = self.keeps.iter().find(|keep| {
            keep.person == index
                && keep.hand == contact.hand
                && keep.grip == Grip::Point
                && (keep.start..keep.end).contains(&contact.start)
        });
        let prop =
            held.filter(|_| contact.blow).and_then(|keep| self.scene.props.iter().find(|prop| prop.id == keep.prop));
        prop.map_or(place, |prop| {
            let shoulder = person.marks.shoulders - Vec3::Z * (0.03 * person.trunk);
            place - (place - shoulder).normalize_or(Vec3::Y) * (prop.size[2] * 0.8)
        })
    }

    pub(crate) fn goal(
        &self,
        contact: &Contact<'_>,
        index: usize,
        time: f32,
        people: &[Figure],
        props: &[Solid],
    ) -> Option<Vec3> {
        if let Some(place) = self.clasp(contact, index, time, people) {
            return Some(place);
        }
        let me = &people[index];
        let shoulder = shoulder(me, contact.hand);
        match contact.goal {
            Goal::Body(name, spot) => {
                if let Some(who) = people.iter().position(|person| person.id == name) {
                    // A blow goes to where it lands. The hand does not follow somebody who falls.
                    let landed = contact.blow && time > contact.start;
                    let hit = landed.then(|| self.figure(who, contact.start, [None; 2]));
                    return Some(on_body(hit.as_ref().unwrap_or(&people[who]), spot, shoulder));
                }
                let prop = props.iter().find(|prop| prop.id == name)?;
                // A wall is touched at the height of the chest, not at that of the shoulder.
                Some(prop.nearest(shoulder - Vec3::Z * (0.12 * me.trunk)))
            }
            Goal::Handle(name, hinge) => {
                let prop = props.iter().find(|prop| prop.id == name)?;
                let edge = if hinge == Hand::Left { 0.42 } else { -0.42 };
                let front = if prop.local(shoulder).y >= 0.0 { 0.5 } else { -0.5 };
                let place = prop.centre + prop.axes[0] * (edge * prop.size.x) + prop.axes[1] * (front * prop.size.y);
                let base = prop.centre.z - prop.size.z / 2.0;
                Some(place.with_z((0.58 * me.height).clamp(base, base + prop.size.z)))
            }
            Goal::Between(name) => {
                let other = people.iter().find(|person| person.id == name)?;
                // From where they stand, because their chests move when they lean to each other.
                let high = [index, self.scene.cast.iter().position(|person| person.id == name)?].map(|who| {
                    let person = &self.scene.cast[who];
                    let posture = posture(person, contact.start);
                    let low = posture.sit.max(posture.kneel).max(posture.crouch);
                    trunk(person) * 0.24_f32.mul_add(-low, 0.64)
                });
                Some(me.place.midpoint(other.place) + Vec3::Z * high[0].min(high[1]))
            }
            Goal::Lying(name) => {
                let prop = self.scene.props.iter().find(|prop| prop.id == name)?;
                // What hangs on somebody is drawn from there.
                let solid = if prop.on.is_some() {
                    self.unheld(prop, contact.start.min(time), people)
                } else {
                    self.lying(prop, contact.start.min(time))
                };
                Some(solid.centre + Vec3::Z * solid.size.z.mul_add(0.5, 0.02))
            }
            Goal::Edge(_) => {
                let side = if contact.hand == Hand::Right { 1.0 } else { -1.0 };
                let place = self.edge(index, time, Pose::Hang)?.grasp(side, me.trunk);
                Some(self.raft(index, time).map_or(place, |raft| raft.out(place)))
            }
        }
    }
}
