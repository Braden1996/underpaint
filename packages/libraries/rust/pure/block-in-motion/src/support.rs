//! Support along gravity at the posed contacts. All forces are in newtons.

use block_in_schema::{Action, Hand, Performer, Pose};
use glam::{Quat, Vec2, Vec3};

use crate::act::{CLIMB, Goal, posture};
use crate::ride::Base;
use crate::solid::Solid;
use crate::{ContactGap, Figure, Moment, Part, Stage, smooth};

#[cfg(test)]
mod tests;

/// One share of another person's weight borne by a helper.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Load {
    /// Index of the person being lifted in the cast.
    pub actor: usize,
    /// Hand on the helper.
    pub hand: Hand,
    /// Contact on the stage, in metres.
    pub point: Vec3,
    pub force: f32,
}

/// Estimated support in a single posed frame. Weight plus carrying equals
/// ground plus edge plus carried plus unsupported.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Support {
    /// Estimated mass in kilograms.
    pub mass: f32,
    pub weight: f32,
    /// Total on the floor or seat, including both feet.
    pub ground: f32,
    /// Left then right. The balance of ground rests on the body.
    pub feet: [f32; 2],
    pub edge: f32,
    /// Weight another person takes off this actor.
    pub carried: f32,
    /// Weight this actor takes off other people.
    pub carrying: f32,
    pub unsupported: f32,
    pub loads: Vec<Load>,
}

impl Support {
    /// Ignore negligible residuals at the transition between two contacts.
    pub fn missing(&self) -> bool {
        self.unsupported > 0.01 * (self.weight + self.carrying)
    }
}

/// Scale a 70 kg stand-in by its volume as the body gets taller or broader.
pub(crate) fn mass(person: &Performer) -> f32 {
    let height = person.height / 1.75;
    let width = person.build.unwrap_or_default().wide;
    70.0 * height * height * height * width * width
}

impl Stage<'_> {
    /// One balance for each person in cast order, measured against the supplied moment.
    pub fn support(&self, moment: &Moment, time: f32) -> Vec<Support> {
        self.loads(&moment.people, time)
    }

    pub(crate) fn loads(&self, people: &[Figure], time: f32) -> Vec<Support> {
        let gravity = self.pull(time);
        let down = gravity.normalize_or_zero();
        let mut balance: Vec<_> = self
            .scene
            .cast
            .iter()
            .map(|person| {
                let mass = mass(person);
                let weight = mass * gravity.length();
                Support { mass, weight, unsupported: weight, ..Support::default() }
            })
            .collect();
        if people.len() != balance.len() || gravity == Vec3::ZERO {
            return balance;
        }
        let rests: Vec<_> = people.iter().enumerate().map(|(i, p)| self.rest(i, p, time, down)).collect();
        let links = self.links(people, time);
        route(&mut balance, &rests, &links);
        for (support, rest) in balance.iter_mut().zip(rests) {
            support.feet = rest.feet(support);
        }
        balance
    }

    /// Grant a grip only to a closed wrist, never to a gesture or an intended assist.
    fn links(&self, people: &[Figure], time: f32) -> Vec<Link> {
        let mut links: Vec<Link> = Vec::new();
        if !self.contacts.iter().flatten().any(|c| c.wrist.is_some() && (c.start..c.end).contains(&time)) {
            return links;
        }
        for grip in self.contacts_at(people, time) {
            let Some(wrist) = grip.wrist.filter(|_| grip.gap <= ContactGap::LIMIT) else { continue };
            let index = |name: &str| people.iter().position(|p| p.id == name);
            let (Some(a), Some(b)) = (index(&grip.who), index(&grip.what)) else { continue };
            let Some(contact) = self.contacts[a].iter().find(|c| {
                c.wrist.is_some()
                    && c.hand == grip.hand
                    && (c.start..c.end).contains(&time)
                    && matches!(c.goal, Goal::Body(name, _) if name == grip.what)
            }) else {
                continue;
            };
            // A returned wrist hold is one connection, even when both hands reach.
            let mut ends = [(a, grip.hand), (b, wrist)];
            if b < a {
                ends.swap(0, 1);
            }
            let point = grip.target.midpoint(people[a].hands[usize::from(grip.hand == Hand::Right)]);
            let strength = smooth((time - contact.start) / 0.2) * closed(grip.gap);
            if let Some(link) = links.iter_mut().find(|link| link.ends == ends) {
                link.strength = link.strength.max(strength);
                link.point = link.point.midpoint(point);
            } else {
                links.push(Link { ends, point, strength });
            }
        }
        links
    }

    fn rest(&self, index: usize, figure: &Figure, time: f32, down: Vec3) -> Rest {
        let base = self.raft(index, time).unwrap_or(Base { place: Vec3::ZERO, turn: Quat::IDENTITY });
        let person = &self.scene.cast[index];
        let pose = posture(person, time);
        let on = person.actions.iter().find_map(|a| {
            let Action::Pose { pose: kind, on: Some(on), start, end, .. } = a else { return None };
            let hangs = *kind == Pose::Hang;
            let after = if hangs { CLIMB } else { 1.0 };
            (hangs == (pose.over > 0.0) && (*start..*end + after).contains(&time)).then_some(on)
        });
        let surface = on.and_then(|id| self.scene.props.iter().find(|p| p.id == *id)).map(|p| self.solid(p, time, &[]));
        let rim = surface.as_ref().filter(|_| pose.over > 0.0);
        let edge = rim.map_or(0.0, |rim| {
            // A palm may slide along the lip. Check clearance from the actual top,
            // and take this support away as the hand reaches elsewhere.
            let hands = [Hand::Left, Hand::Right].into_iter().zip(figure.hands);
            self.clings(index, time)
                .into_iter()
                .zip(hands)
                .filter_map(|(touch, (hand, palm))| {
                    let touch = touch?;
                    let busy = self.contacts[index]
                        .iter()
                        .filter(|c| c.hand == hand && !matches!(c.goal, Goal::Edge(_)))
                        .map(|c| c.share(time).0)
                        .fold(0.0, f32::max);
                    let mut at = above(rim, palm);
                    let target = above(rim, base.out(touch.place));
                    at.z -= at.z.clamp(0.0, target.z.max(0.0));
                    let gap = at.length();
                    Some(touch.holds * (1.0 - busy) * closed(gap))
                })
                .sum()
        });
        let down = base.turn.inverse() * down;
        let mut rest = Rest {
            base,
            down,
            edge,
            hang: pose.hang,
            centre: base.into(figure.marks.waist),
            sole: [Vec2::ZERO; 2],
            contact: [0.0; 2],
            body: 0.0,
        };
        if down.z >= -0.001 {
            return rest;
        }
        let tall = figure.trunk;
        // Feet are posed on the local base plane, even when the actor rides a moving carrier.
        let mut feet = figure.bones.iter().filter(|b| b.part == Part::Foot);
        for side in 0..2 {
            let mut total = 0.0;
            for bone in feet.by_ref().take(2) {
                for (point, radius) in [(bone.from, bone.from_radius), (bone.to, bone.to_radius)] {
                    let place = base.into(point);
                    let height = if let Some(rim) = rim {
                        let at = above(rim, point);
                        if at.truncate() != Vec2::ZERO {
                            continue;
                        }
                        at.z
                    } else {
                        place.z
                    };
                    let confidence = touches(height - radius, tall);
                    rest.contact[side] = rest.contact[side].max(confidence);
                    rest.sole[side] += place.truncate() * confidence;
                    total += confidence;
                }
            }
            if total > 0.0 {
                rest.sole[side] /= total;
            }
        }
        if let Some(rim) = rim {
            rest.body = across(figure, rim);
        } else {
            for bone in figure.bones.iter().filter(|b| matches!(b.part, Part::Trunk | Part::Shin)) {
                let gap = base.into(bone.from).z - bone.from_radius;
                rest.body = rest.body.max(touches(gap, tall));
                if let Some(seat) = &surface {
                    let at = above(seat, bone.from);
                    if at.truncate() == Vec2::ZERO {
                        rest.body = rest.body.max(touches(at.z - bone.from_radius, tall));
                    }
                }
            }
        }
        rest
    }
}

fn touches(gap: f32, height: f32) -> f32 {
    smooth((0.05 * height - gap.abs()) / (0.035 * height))
}

fn closed(gap: f32) -> f32 {
    smooth((ContactGap::LIMIT - gap) / (0.25 * ContactGap::LIMIT))
}

/// Horizontal overhang past a solid's bounds and signed height above its top.
fn above(surface: &Solid, place: Vec3) -> Vec3 {
    let local = surface.local(place);
    let half = surface.size * 0.5;
    (local.abs() - half).max(Vec3::ZERO).with_z(local.z - half.z)
}

/// The body takes over as the chest rolls onto the solid side of the rim.
fn across(figure: &Figure, rim: &Solid) -> f32 {
    let chest = above(rim, figure.marks.chest);
    let radius = 0.085 * figure.trunk;
    let over = smooth(1.0 - chest.truncate().length() / radius);
    if chest.z < 0.0 || over <= 0.0 {
        return 0.0;
    }
    let near = figure.bones.iter().filter(|b| b.part == Part::Trunk).take(2).any(|b| {
        let delta = above(rim, b.from.midpoint(b.to));
        let gap = delta.length() - f32::midpoint(b.from_radius, b.to_radius);
        gap < 0.05 * figure.trunk
    });
    if near { over } else { 0.0 }
}

struct Rest {
    base: Base,
    down: Vec3,
    centre: Vec3,
    sole: [Vec2; 2],
    contact: [f32; 2],
    body: f32,
    edge: f32,
    hang: f32,
}

impl Rest {
    /// Balance the moment of the body and the additional loads about the stance line.
    fn feet(&self, support: &Support) -> [f32; 2] {
        let [left, right] = self.contact;
        if left.max(right) <= 0.0 || support.ground <= 0.0 {
            return [0.0; 2];
        }
        let moment = support
            .loads
            .iter()
            .fold(self.centre * support.weight, |sum, load| sum + self.base.into(load.point) * load.force);
        let at = moment / (support.weight + support.carrying);
        let line = self.sole[1] - self.sole[0];
        let projected = (at - self.down * (at.z / self.down.z)).truncate();
        let fraction = if line.length_squared() > 1e-6 {
            ((projected - self.sole[0]).dot(line) / line.length_squared()).clamp(0.0, 1.0)
        } else {
            0.5
        };
        let both = support.ground * (1.0 - self.body);
        let share = ((fraction * left.min(right) + (right - left).max(0.0)) / left.max(right)).clamp(0.0, 1.0);
        [both * (1.0 - share), both * share]
    }

    const fn floor(&self) -> f32 {
        self.body.max(self.contact[0]).max(self.contact[1])
    }
}

struct Link {
    ends: [(usize, Hand); 2],
    point: Vec3,
    strength: f32,
}

impl Link {
    const fn helper(&self, who: usize) -> Option<(usize, Hand)> {
        let [a, b] = self.ends;
        if a.0 == who {
            Some(b)
        } else if b.0 == who {
            Some(a)
        } else {
            None
        }
    }
}

/// Route toward an actual support. Two people gripping each other in midair
/// cannot hold each other up, and one grip never carries the same load twice.
fn route(balance: &mut [Support], rests: &[Rest], links: &[Link]) {
    let mut depth: Vec<_> = rests
        .iter()
        .map(|r| {
            if r.floor() >= 1.0 || (r.floor() > 0.0 && r.hang <= 0.0) {
                0
            } else if r.floor() > 0.0 || r.edge > 0.0 {
                1
            } else {
                usize::MAX
            }
        })
        .collect();
    for _ in 0..links.len() {
        let mut changed = false;
        for link in links.iter().filter(|link| link.strength > 0.0) {
            let [(a, _), (b, _)] = link.ends;
            for (from, to) in [(a, b), (b, a)] {
                let next = depth[from].saturating_add(1);
                if next < depth[to] {
                    depth[to] = next;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut order: Vec<_> = (0..balance.len()).collect();
    order.sort_by_key(|i| std::cmp::Reverse(depth[*i]));
    for i in order {
        let rest = &rests[i];
        let total = balance[i].weight + balance[i].carrying;
        let helpers = links.iter().filter_map(|link| {
            let (other, hand) = link.helper(i)?;
            (depth[other] < depth[i] && link.strength > 0.0).then_some((other, hand, link))
        });
        // On the way up the edge arms unload and the helper takes more of the pull.
        let edge = rest.edge * (0.25 + 0.75 * rest.hang * rest.hang);
        let grip = helpers.clone().map(|(_, _, link)| link.strength).sum::<f32>();
        let strength = edge + grip;
        let floor = if strength <= 0.0 && rest.floor() > 0.0 { 1.0 } else { rest.floor() };
        balance[i].ground = total * floor;
        let free = total - balance[i].ground;
        balance[i].unsupported = free;
        if strength <= 0.0 || free <= 0.0 {
            continue;
        }
        // With no lip or floor under them, even a lone grip has to close first.
        let taken = if edge <= 0.0 && floor <= 0.0 { free * grip.min(1.0) } else { free };
        balance[i].unsupported = free - taken;
        balance[i].edge = taken * (edge / strength);
        for (other, hand, link) in helpers {
            let force = taken * (link.strength / strength);
            balance[i].carried += force;
            balance[other].carrying += force;
            balance[other].loads.push(Load { actor: i, hand, point: link.point, force });
        }
    }
}
