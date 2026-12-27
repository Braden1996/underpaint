//! Measure contacts against the posed bones. The proxy between two actors still steers their lean.

use block_in_schema::{Hand, Spot};
use glam::{Quat, Vec3};

use crate::act::{Contact, Goal};
use crate::{Figure, Moment, Part, Stage};

/// One requested grasp at the sampled time. Distances are measured in world metres after any platform motion.
#[derive(Clone, Debug, PartialEq)]
pub struct ContactGap {
    pub who: String,
    pub what: String,
    pub hand: Hand,
    pub kind: &'static str,
    /// Distance from the palm centre to the intended wrist, hand or ledge grip point.
    pub gap: f32,
}

impl ContactGap {
    /// A diagnostic tolerance. The rig does not simulate finger pressure.
    pub const LIMIT: f32 = 0.04;
}

#[derive(Clone, Copy)]
enum Target {
    Edge(Vec3),
    Hand(usize, usize),
    Wrist(usize, usize),
}

impl Target {
    fn position(self, people: &[Figure]) -> Option<Vec3> {
        match self {
            Self::Edge(place) => Some(place),
            Self::Hand(who, side) => Some(people.get(who)?.hands[side]),
            Self::Wrist(who, side) => {
                // Same grasp point as solid::on_body, a little above the wrist joint.
                let arm = people.get(who)?.bones.iter().filter(|bone| bone.part == Part::Forearm).nth(side)?;
                Some(arm.to.lerp(arm.from, 0.12))
            }
        }
    }
}

struct Grasp<'a> {
    actor: usize,
    hand: Hand,
    name: &'a str,
    target: Target,
    share: f32,
    active: bool,
}

impl Grasp<'_> {
    fn side(&self) -> usize {
        usize::from(self.hand == Hand::Right)
    }

    fn gap(&self, people: &[Figure]) -> Option<f32> {
        Some(people.get(self.actor)?.hands[self.side()].distance(self.target.position(people)?))
    }
}

impl<'a> Stage<'a> {
    fn grasp(&self, actor: usize, hand: Hand, people: &[Figure], time: f32) -> Option<Grasp<'a>> {
        let busy = self
            .keeps
            .iter()
            .any(|keep| keep.person == actor && keep.hand == hand && (keep.start..keep.end).contains(&time));
        if busy {
            return None;
        }
        let contacts = || self.contacts[actor].iter().filter(|c| c.hand == hand);
        let weight = |c: &Contact<'_>| {
            let (share, back) = c.share(time);
            share + back
        };
        let other = contacts()
            .filter(|c| !matches!(c.goal, Goal::Edge(_)))
            .max_by(|a, b| weight(a).total_cmp(&weight(b)))
            .filter(|c| weight(c) > 0.0);
        if let Some(contact) = other {
            let Goal::Body(name, spot @ (Spot::Hand | Spot::Wrist)) = contact.goal else { return None };
            if contact.blow {
                return None;
            }
            let me = people.get(actor)?;
            let who = people.iter().position(|person| person.id == name)?;
            if who == actor {
                return None;
            }
            // A reciprocal grip has a known partner. For a single reach, use the closest feature to this palm.
            let returns = self
                .contacts
                .get(who)?
                .iter()
                .filter(|back| {
                    !back.blow
                        && matches!(back.goal, Goal::Body(id, Spot::Wrist | Spot::Hand) if id == me.id)
                        && back.share(time).0 > 0.0
                })
                .max_by(|a, b| weight(a).total_cmp(&weight(b)));
            let arm = |side| if spot == Spot::Wrist { Target::Wrist(who, side) } else { Target::Hand(who, side) };
            let target = if let Some(back) = returns {
                arm(usize::from(back.hand == Hand::Right))
            } else {
                let palm = me.hands[usize::from(hand == Hand::Right)];
                let distance = |side| arm(side).position(people).map(|at| at.distance_squared(palm));
                arm(usize::from(distance(1)? < distance(0)?))
            };
            let active = (contact.start..contact.end).contains(&time);
            return Some(Grasp { actor, hand, name, target, share: weight(contact), active });
        }
        let edge = contacts().find(|c| matches!(c.goal, Goal::Edge(_)) && weight(c) > 0.0)?;
        let Goal::Edge(name) = edge.goal else { return None };
        let target = Target::Edge(self.goal(edge, actor, time, people, &[])?);
        // Catching and climbing have a deliberate release. Only the fully loaded part is a promise.
        let share = weight(edge);
        let active = share >= 0.999 && time < edge.end;
        Some(Grasp { actor, hand, name, target, share, active })
    }

    fn grasps(&self, people: &[Figure], time: f32) -> Vec<Grasp<'a>> {
        self.contacts
            .iter()
            .enumerate()
            .filter(|(_, contacts)| !contacts.is_empty())
            .flat_map(|(actor, _)| {
                [Hand::Left, Hand::Right].into_iter().filter_map(move |hand| self.grasp(actor, hand, people, time))
            })
            .collect()
    }

    /// Check hanging palms and scripted hand and wrist reaches for this entire instant, in either motion mode.
    pub fn hand_contacts(&self, moment: &Moment, time: f32) -> Vec<ContactGap> {
        let people = &moment.people;
        self.grasps(people, time)
            .into_iter()
            .filter(|g| g.active)
            .filter_map(|g| {
                let kind = match g.target {
                    Target::Edge(_) => "edge",
                    Target::Hand(..) => "hand",
                    Target::Wrist(..) => "wrist",
                };
                Some(ContactGap {
                    who: people.get(g.actor)?.id.clone(),
                    what: g.name.to_owned(),
                    hand: g.hand,
                    kind,
                    gap: g.gap(people)?,
                })
            })
            .collect()
    }

    /// Solve both halves of a clasp against the same pose, then check the actual moved targets together.
    pub(crate) fn settle_hands(&self, time: f32, people: &mut [Figure]) {
        let tasks = self.grasps(people, time);
        if tasks.is_empty() {
            return;
        }
        let mut trial = people.to_vec();
        let mut error = f32::INFINITY;
        let mut best = None;
        for step in 0..=12_u8 {
            let relaxation = f32::from(step) / 12.0;
            trial.clone_from_slice(people);
            for task in &tasks {
                if let Some(goal) = task.target.position(people) {
                    let palm = people[task.actor].hands[task.side()];
                    place(&mut trial[task.actor], task.side(), palm.lerp(goal, relaxation), task.share.powi(8));
                }
            }
            for task in &tasks {
                if matches!(task.target, Target::Wrist(..))
                    && let Some(goal) = task.target.position(&trial)
                {
                    flex(&mut trial[task.actor], &people[task.actor], task.side(), goal, task.share.powi(8));
                }
            }
            let mut better = false;
            let safe = tasks.iter().all(|task| {
                let (Some(old), Some(new)) = (task.gap(people), task.gap(&trial)) else { return false };
                better |= new + 0.0001 < old;
                new <= old + 0.00001
            });
            if safe && better {
                let left = tasks.iter().filter_map(|task| task.gap(&trial)).map(|gap| gap * gap).sum();
                if left < error {
                    error = left;
                    best = Some(trial.clone());
                }
            }
        }
        if let Some(best) = best {
            people.clone_from_slice(&best);
        }
    }
}

/// A closing hand can flex at the wrist. This leaves the point the other palm grips undisturbed.
fn flex(person: &mut Figure, base: &Figure, side: usize, target: Vec3, weight: f32) {
    let Some((index, arm)) = person.bones.iter().enumerate().filter(|(_, b)| b.part == Part::Forearm).nth(side) else {
        return;
    };
    let (wrist, palm) = (arm.to, person.hands[side]);
    let (Some(was), Some(want)) = ((palm - wrist).try_normalize(), (target - wrist).try_normalize()) else { return };
    let Some(axis) = was.cross(want).try_normalize() else { return };
    let amount = was.angle_between(want).min(0.8) * weight;
    let start = index + 1;
    let within = |p: Vec3, old: Vec3| p.distance(old) <= 0.1 * weight + 0.00001;
    for scale in [1.0, 0.875, 0.75, 0.625, 0.5, 0.375, 0.25, 0.125] {
        let turn = Quat::from_axis_angle(axis, amount * scale);
        let shift = |p| wrist + turn * (p - wrist);
        let mut fingers =
            person.bones[start..].iter().zip(&base.bones[start..]).take_while(|(b, _)| b.part == Part::Hand);
        if !within(shift(palm), base.hands[side])
            || fingers.any(|(b, old)| !within(shift(b.from), old.from) || !within(shift(b.to), old.to))
        {
            continue;
        }
        for bone in person.bones[start..].iter_mut().take_while(|b| b.part == Part::Hand) {
            bone.from = shift(bone.from);
            bone.to = shift(bone.to);
        }
        person.hands[side] = shift(palm);
        person.points[side] = turn * person.points[side];
        return;
    }
}

/// The elbow bends, the palm continues the forearm. Move all finger segments rigidly with the wrist.
fn place(person: &mut Figure, side: usize, target: Vec3, weight: f32) {
    let segment = |part| person.bones.iter().enumerate().filter(|(_, b)| b.part == part).nth(side).map(|(i, _)| i);
    let (Some(upper), Some(lower)) = (segment(Part::UpperArm), segment(Part::Forearm)) else { return };
    let (arm, forearm) = (person.bones[upper], person.bones[lower]);
    let (shoulder, elbow, wrist, palm) = (arm.from, arm.to, forearm.to, person.hands[side]);
    if weight < 0.001 || palm.distance(target) < 0.001 {
        return;
    }
    let a = shoulder.distance(elbow);
    let b = elbow.distance(palm);
    let (Some(from), Some(original), Some(fore)) =
        ((palm - shoulder).try_normalize(), (elbow - shoulder).try_normalize(), (palm - elbow).try_normalize())
    else {
        return;
    };
    if a.min(b) <= 0.001 {
        return;
    }
    let Some(pole) = from.cross(original).cross(from).try_normalize() else { return };
    // Keep the bend on the original side. Shrink the move when a nearly straight arm amplifies a small change.
    let limit = 0.10 * weight;
    let shift = (target - palm).clamp_length_max(0.1) * weight;
    for scale in [1.0, 0.5, 0.25, 0.125, 0.0625] {
        let next = palm + shift * scale - shoulder;
        let Some(axis) = next.try_normalize() else { continue };
        let length = next.length().clamp((a - b).abs() + 0.001, a + b - 0.001);
        let distance = (a * a - b * b + length * length) / (2.0 * length);
        let height = (a * a - distance * distance).max(0.0).sqrt();
        let pole = Quat::from_rotation_arc(from, axis) * pole;
        let Some(along) = axis.cross(pole).cross(axis).try_normalize() else { continue };
        let joint = shoulder + axis * distance + along * height;
        let end = shoulder + axis * length;
        let Some(out) = (end - joint).try_normalize() else { continue };
        let turn = Quat::from_rotation_arc(fore, out);
        let new = joint + turn * (wrist - elbow);
        if joint.distance(elbow).max(new.distance(wrist)).max(end.distance(palm)) > limit + 0.00001
            || end.distance(target) >= palm.distance(target)
        {
            continue;
        }
        let shift_point = |point| new + turn * (point - wrist);
        let fingers = person.bones[lower + 1..].iter().take_while(|b| b.part == Part::Hand);
        if fingers.flat_map(|b| [b.from, b.to]).any(|p| p.distance(shift_point(p)) > limit + 0.00001) {
            continue;
        }
        person.bones[upper].to = joint;
        person.bones[lower].from = joint;
        person.bones[lower].to = new;
        for bone in person.bones[lower + 1..].iter_mut().take_while(|b| b.part == Part::Hand) {
            bone.from = shift_point(bone.from);
            bone.to = shift_point(bone.to);
        }
        person.hands[side] = end;
        person.points[side] = turn * person.points[side];
        return;
    }
}

#[cfg(test)]
mod tests {
    use crate::{ContactGap, Part, Stage};
    use block_in_schema::{Scene, from_json};

    fn ledge() -> Scene {
        from_json(include_bytes!("../../../../../../examples/ledge.scene.json")).unwrap()
    }

    #[test]
    fn a_mutual_wrist_catch_closes_without_stretching_either_arm() {
        let scene = ledge();
        let mut fixed = scene.clone();
        fixed.motion.hands = true;
        let before = Stage::new(&scene);
        let after = Stage::new(&fixed);
        let mut flags = [0, 0];
        let mut worst = [0.0_f32, 0.0];
        let mut total = [0.0_f32, 0.0];
        let mut contacts = 0;
        let mut previous = after.at(0.0);
        let mut speed = 0.0_f32;
        for frame in 0_u8..192 {
            let time = f32::from(frame) / 24.0;
            let original = before.at(time);
            let result = after.at(time);
            for (a, b) in result.people.iter().zip(&previous.people) {
                for (old, new) in a.bones.iter().zip(&b.bones).filter(|(o, _)| o.part == Part::Hand) {
                    speed = speed.max(old.to.distance(new.to) * 24.0);
                }
            }
            previous = result.clone();
            let base = before.hand_contacts(&original, time);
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
            for (a, b) in original.people.iter().zip(&result.people) {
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
}
