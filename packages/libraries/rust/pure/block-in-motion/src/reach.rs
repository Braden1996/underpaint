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
    /// Pick a side once from the pose at acquisition. Keep ledge holds in that pose,
    /// before either actor leans towards a reach. Sampling order never enters the choice.
    pub(crate) fn bind_wrists(&mut self) {
        for actor in 0..self.contacts.len() {
            for index in 0..self.contacts[actor].len() {
                let contact = self.contacts[actor][index];
                let Goal::Body(name, Spot::Wrist) = contact.goal else { continue };
                if contact.blow {
                    continue;
                }
                let Some(other) = self.scene.cast.iter().position(|person| person.id == name) else { continue };
                let partner = self.returning(actor, contact.hand, other, Spot::Wrist, contact.start);
                self.contacts[actor][index].wrist = partner.or_else(|| {
                    let pose = |who| self.figure(who, contact.start, self.clings(who, contact.start));
                    pose(other).nearer_wrist(shoulder(&pose(actor), contact.hand))
                });
            }
        }
    }

    /// Solve the cast together, without drawing or depending on a particular shot.
    pub(crate) fn people(&self, time: f32) -> Vec<Figure> {
        let mut people = self.unsettled(time);
        if self.scene.motion.hands || self.mutual(time) {
            self.settle_hands(time, &mut people);
        }
        people
    }

    pub(crate) fn unsettled(&self, time: f32) -> Vec<Figure> {
        let mut people: Vec<Figure> =
            (0..self.tracks.len()).map(|index| self.figure(index, time, self.clings(index, time))).collect();
        let reaching =
            |contact: &&Contact<'_>| !matches!(contact.goal, Goal::Edge(_)) && contact.share(time) != (0.0, 0.0);
        let reaches: Vec<&Contact<'_>> = self.contacts.iter().flatten().filter(reaching).collect();
        // Two people who hold each other bend to each other. Only build props here when a hand needs one.
        let coupled = reaches.len() > 1 && reaches.iter().any(|c| matches!(c.goal, Goal::Body(_, Spot::Wrist)));
        let props_needed = reaches.iter().any(|contact| match contact.goal {
            Goal::Body(name, _) => !people.iter().any(|person| person.id == name),
            Goal::Handle(..) => true,
            Goal::Between(_) | Goal::Lying(_) | Goal::Edge(_) => false,
        });
        for _ in 0..if coupled { 4 } else { usize::from(!reaches.is_empty()) } {
            let props = if props_needed { self.solids(time, &people) } else { Vec::new() };
            let settled = people.iter().enumerate().map(|(index, person)| {
                if !self.contacts[index].iter().any(|c| reaching(&c)) {
                    return person.clone();
                }
                let touches = self.touches(index, time, &people, &props);
                if touches == [None; 2] { person.clone() } else { self.figure(index, time, touches) }
            });
            people = settled.collect();
        }
        people
    }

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

    /// Use the same returning hand to aim a clasp, measure the gap and describe the shot.
    pub(crate) fn returning(&self, actor: usize, hand: Hand, who: usize, spot: Spot, time: f32) -> Option<Hand> {
        let me = &self.scene.cast[actor].id;
        self.contacts[who]
            .iter()
            .filter_map(|back| {
                let Goal::Body(name, place) = back.goal else { return None };
                let matches = place == Spot::Wrist || (spot == Spot::Hand && place == Spot::Hand);
                let share = back.share(time).0;
                (!back.blow && name == me && matches && share > 0.0).then_some((back.hand, share))
            })
            // If both hands meet at once, pair opposite sides for a face-to-face clasp.
            // Sorting equal shares by action order would send both hands to the same wrist.
            .max_by(|a, b| a.1.total_cmp(&b.1).then_with(|| (a.0 != hand).cmp(&(b.0 != hand))))
            .map(|(hand, _)| hand)
    }

    /// Where two people hold each other by the wrist: between their shoulders, on a line from one to the other.
    fn clasp(&self, contact: &Contact<'_>, index: usize, time: f32, people: &[Figure]) -> Option<Vec3> {
        let Goal::Body(name, Spot::Wrist) = contact.goal else { return None };
        if contact.blow {
            return None;
        }
        let who = people.iter().position(|person| person.id == name)?;
        let back = self.returning(index, contact.hand, who, Spot::Wrist, time)?;
        let (mine, other) = (shoulder(&people[index], contact.hand), shoulder(&people[who], back));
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
                    if let Some(hand) = contact.wrist {
                        return people[who].wrist(hand);
                    }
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
                let half = prop.size.z * 0.5;
                let height = (prop.local(me.place).z + 0.58 * me.height).clamp(-half, half);
                Some(place + prop.axes[2] * height)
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

#[cfg(test)]
mod tests {
    use block_in_schema::{Action, Hand, Spot, from_json};

    use crate::Stage;

    #[test]
    fn two_hands_meeting_at_once_catch_distinct_wrists_in_either_order() {
        let mut scene = from_json(include_bytes!("../../../../../../examples/ledge.scene.json")).unwrap();
        for person in &mut scene.cast {
            let other = if person.id == "red" { "blue" } else { "red" };
            let hand = if person.id == "red" { Hand::Left } else { Hand::Right };
            person.actions.push(Action::Reach {
                at: other.into(),
                spot: Spot::Wrist,
                hand,
                start: 3.0,
                end: 5.7,
                how: None,
            });
        }
        for _ in 0..2 {
            let stage = Stage::new(&scene);
            let grips = stage.hand_contacts(&stage.at(3.5), 3.5);
            assert_eq!(grips.len(), 4);
            for grip in grips {
                let opposite = if grip.hand == Hand::Right { Hand::Left } else { Hand::Right };
                assert_eq!(grip.wrist, Some(opposite));
            }
            for person in &mut scene.cast {
                person.actions.reverse();
            }
        }
    }

    #[test]
    fn crossing_arms_keeps_the_caught_wrist_until_a_new_reach() {
        let mut scene = from_json(
            br#"{"version":1,"id":"cross","fps":24,
            "cast":[
                {"id":"still","height":1.8,"at":[0,0],"facing":0,"actions":[]},
                {"id":"helper","height":1.8,"at":[-0.65,0.45],"facing":180,"actions":[
                    {"kind":"reach","hand":"left","spot":"wrist","at":"still","start":1,"end":4},
                    {"kind":"walk","pace":"walk","to":[0.65,0.45],"start":1.5,"end":3},
                    {"kind":"reach","hand":"left","spot":"wrist","at":"still","start":5,"end":6}
                ]}],
            "shots":[{"id":"cross","from":0,"seconds":6,"of":"still","size":"wide","lens":28}]}"#,
        )
        .unwrap();
        for hands in [false, true] {
            scene.motion.hands = hands;
            let stage = Stage::new(&scene);
            for (time, hand) in [(5.5, Hand::Right), (3.9, Hand::Left), (1.0, Hand::Left), (5.0, Hand::Right)] {
                let moment = stage.at(time);
                let grip = stage.hand_contacts(&moment, time).pop().unwrap();
                assert_eq!(grip.wrist, Some(hand), "{time}: {grip:?}");
                assert_eq!(grip.target, moment.people[0].wrist(hand).unwrap());
            }
        }
    }
}
