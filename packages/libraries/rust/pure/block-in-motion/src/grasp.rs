//! Measure contacts against the posed bones. The proxy between two actors still steers their lean.

use block_in_schema::{Hand, Spot};
use glam::{Quat, Vec3};

use crate::act::{Contact, Goal};
use crate::joint::Chain;
use crate::{Figure, Moment, Part, Stage};

/// One requested grasp at the sampled time. Distances are measured in world metres after any platform motion.
#[derive(Clone, Debug, PartialEq)]
pub struct ContactGap {
    pub who: String,
    pub what: String,
    pub hand: Hand,
    /// For a wrist grip, which arm of the other performer the hand closes round.
    pub wrist: Option<Hand>,
    pub kind: &'static str,
    /// The actual posed wrist, hand or ledge point used to measure this gap.
    pub target: Vec3,
    /// Distance from the palm centre to the intended wrist, hand or ledge grip point.
    pub gap: f32,
}

impl ContactGap {
    /// A diagnostic tolerance. The rig does not simulate finger pressure.
    pub const LIMIT: f32 = 0.04;
}

#[derive(Clone, Copy, PartialEq)]
enum Target {
    Edge(Vec3),
    Hand(usize, usize),
    Wrist(usize, Hand),
}

impl Target {
    fn position(self, people: &[Figure]) -> Option<Vec3> {
        match self {
            Self::Edge(place) => Some(place),
            Self::Hand(who, side) => Some(people.get(who)?.hands[side]),
            Self::Wrist(who, hand) => people.get(who)?.wrist(hand),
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

    /// Start and release a two-way clasp together even when only one hand has arrived.
    fn paired(&self, tasks: &[Grasp<'_>]) -> f32 {
        let Target::Wrist(other, hand) = self.target else { return 0.0 };
        let back = Target::Wrist(self.actor, self.hand);
        tasks
            .iter()
            .find(|g| g.actor == other && g.hand == hand && g.target == back)
            .map_or(0.0, |g| self.share.min(g.share))
    }
}

impl<'a> Stage<'a> {
    /// A mutual wrist hold needs the two palms solved together, including the approach
    /// and release. Unrelated hands and one-sided reaches keep their original poses.
    pub(crate) fn mutual(&self, time: f32) -> bool {
        self.contacts.iter().enumerate().any(|(actor, contacts)| {
            contacts.iter().any(|contact| {
                let Goal::Body(name, Spot::Wrist) = contact.goal else { return false };
                if contact.blow || contact.share(time).0 <= 0.0 {
                    return false;
                }
                let Some(other) = self.scene.cast.iter().position(|p| p.id == name) else { return false };
                actor != other && self.returning(actor, contact.hand, other, Spot::Wrist, time).is_some()
            })
        })
    }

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
            // A reciprocal grip has a known partner. A one-sided grip keeps the wrist chosen at the catch.
            let returns = self.returning(actor, hand, who, spot, time);
            let target = if spot == Spot::Wrist {
                Target::Wrist(who, returns.or(contact.wrist)?)
            } else if let Some(back) = returns {
                Target::Hand(who, usize::from(back == Hand::Right))
            } else {
                let palm = me.hands[usize::from(hand == Hand::Right)];
                let [left, right] = people[who].hands;
                Target::Hand(who, usize::from(right.distance_squared(palm) < left.distance_squared(palm)))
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
        self.contacts_at(&moment.people, time)
    }

    pub(crate) fn contacts_at(&self, people: &[Figure], time: f32) -> Vec<ContactGap> {
        self.grasps(people, time)
            .into_iter()
            .filter(|g| g.active)
            .filter_map(|g| {
                let (kind, wrist) = match g.target {
                    Target::Edge(_) => ("edge", None),
                    Target::Hand(..) => ("hand", None),
                    Target::Wrist(_, hand) => ("wrist", Some(hand)),
                };
                Some(ContactGap {
                    who: people.get(g.actor)?.id.clone(),
                    what: g.name.to_owned(),
                    hand: g.hand,
                    wrist,
                    kind,
                    target: g.target.position(people)?,
                    gap: g.gap(people)?,
                })
            })
            .collect()
    }

    /// Solve both halves of a clasp against the same pose, then check the actual moved targets together.
    pub(crate) fn settle_hands(&self, time: f32, people: &mut [Figure]) {
        let tasks = self.grasps(people, time);
        let weights: Vec<_> = tasks
            .iter()
            .map(|task| {
                let share = if self.scene.motion.hands { task.share } else { task.paired(&tasks) };
                share.powi(8)
            })
            .collect();
        if weights.iter().all(|w| *w <= 0.0) {
            return;
        }
        // Only actors whose hands move need restoring between trials. Leave bystanders alone.
        let mut moving: Vec<_> = tasks.iter().zip(&weights).filter(|(_, w)| **w > 0.0).map(|(t, _)| t.actor).collect();
        moving.dedup();
        let mut trial = people.to_vec();
        let mut error = f32::INFINITY;
        let mut best = Vec::new();
        for step in 0..=12_u8 {
            let relaxation = f32::from(step) / 12.0;
            for &actor in &moving {
                trial[actor].clone_from(&people[actor]);
            }
            for (task, &weight) in tasks.iter().zip(&weights) {
                if weight > 0.0
                    && let Some(goal) = task.target.position(people)
                {
                    let palm = people[task.actor].hands[task.side()];
                    place(&mut trial[task.actor], task.side(), palm.lerp(goal, relaxation), weight);
                }
            }
            for (task, &weight) in tasks.iter().zip(&weights) {
                if weight > 0.0
                    && matches!(task.target, Target::Wrist(..))
                    && let Some(goal) = task.target.position(&trial)
                {
                    flex(&mut trial[task.actor], &people[task.actor], task.side(), goal, weight);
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
                    best.clear();
                    best.extend(moving.iter().map(|&actor| trial[actor].clone()));
                }
            }
        }
        for (actor, pose) in moving.into_iter().zip(best) {
            people[actor] = pose;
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
    let Some(out) = (shoulder - person.marks.shoulders).reject_from_normalized(person.chest).try_normalize() else {
        return;
    };
    let chain = Chain::arm(person.trunk, person.chest, out);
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
        if !chain.permits(shoulder, joint, new)
            || joint.distance(elbow).max(new.distance(wrist)).max(end.distance(palm)) > limit + 0.00001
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
mod tests;
