//! What holds somebody who does not stand: an edge that they hang from, or the floor under their front.

use block_in_schema::{Action, Hand, Pose};
use glam::{Quat, Vec2, Vec3};

use crate::Stage;
use crate::act::{CLIMB, Contact, Goal};
use crate::body::{Cue, Frame, trunk};
use crate::joint::{bearing_of, forward};
use crate::limbs::Torso;
use crate::plant::swing;
use crate::solid::Solid;
use crate::time::{lerp, smooth};

/// How far from the edge ahead of them somebody can stand who goes down on the front with the chest at it, as a share of
/// their height.
const NEAR: f32 = 1.2;
/// How far the hips lie from that edge.
const BACK: f32 = 0.17;
/// The hips and the ankles of somebody who hangs, below the edge.
const HIPS: f32 = 0.6;
const ANKLES: f32 = 1.07;

/// The top edge of a prop, where somebody is at it. Seen from what carries them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Edge {
    pub place: Vec3,
    /// Level, and away from the prop.
    pub out: Vec3,
    /// Whether there is a wall under it for the feet.
    pub wall: bool,
}

impl Edge {
    fn right(&self) -> Vec3 {
        Vec3::Z.cross(self.out)
    }

    /// Where one palm lies on it. `side` is -1 for the left hand and 1 for the right.
    pub(crate) fn grasp(&self, side: f32, tall: f32) -> Vec3 {
        self.place + (self.right() * (side * 0.12) - self.out * 0.012 + Vec3::Z * 0.008) * tall
    }

    /// The bearing of somebody who faces the wall.
    pub(crate) fn facing(&self) -> f32 {
        bearing_of(-self.out.truncate())
    }

    /// The hips of somebody who hangs here. `sway` goes to the hand that holds alone, from -1 to 1.
    fn hips(&self, sway: f32, tall: f32) -> Vec3 {
        let low = Vec3::NEG_Z * 0.025_f32.mul_add(sway.abs(), HIPS);
        self.place + (self.out * 0.13 + low + self.right() * (0.06 * sway)) * tall
    }

    /// The ankle and the ball of one foot of somebody who hangs here: against the wall, or loose.
    fn foot(&self, side: f32, hips: Vec3, tall: f32) -> (Vec3, Vec3) {
        if self.wall {
            // The weight pulls the legs long. Nobody has both feet at one height.
            let high = 0.025_f32.mul_add(side, -ANKLES);
            let ankle = (self.out * 0.095 + Vec3::Z * high + self.right() * (side * 0.06)) * tall;
            let ankle = ankle + self.place + (hips - self.place).project_onto(self.right());
            return (ankle, ankle + (Vec3::Z * 0.03 - self.out * 0.055) * tall);
        }
        let ankle = hips + (self.right() * (side * 0.07) + Vec3::NEG_Z * 0.02_f32.mul_add(side, 0.46)) * tall;
        (ankle, ankle + (Vec3::NEG_Z * 0.065 - self.out * 0.025) * tall)
    }
}

/// Bends the body of somebody who is on the front or hangs, and puts the feet where they then are.
pub(crate) fn hold(
    cue: &Cue,
    frame: &Frame,
    floor: Vec3,
    tall: f32,
    torso: &mut Torso,
    feet: (&mut [Vec3; 2], &mut [Vec3; 2]),
) {
    let posture = &cue.posture;
    let (ankles, toes) = feet;
    if posture.prone > 0.0 {
        let share = posture.prone;
        let bed = cue.seat.map_or(0.0, |seat| seat.z);
        let hips = cue.brink.map_or_else(
            || floor + frame.ahead * (0.47 * tall) + Vec3::Z * bed,
            |brink| brink.place - brink.out * (BACK * tall),
        );
        let hips = hips + Vec3::Z * (0.078 * tall);
        torso.hips = torso.hips.lerp(hips, share);
        let turn = posture.legs_back();
        let arc = swing(turn) * tall;
        for (side, sign) in [(0_usize, -1.0_f32), (1, 1.0)] {
            // The legs lie long, and one is bent a little.
            let far = if side == 0 { 0.485 } else { 0.465 };
            let ankle = hips - (frame.ahead * far + Vec3::Z * 0.017) * tall + frame.right * (sign * 0.08 * tall);
            // Sweep the foot out around the ankle instead of through the floor.
            let back = -(frame.ahead * 0.055 + Vec3::Z * 0.043) * tall;
            let foot = (toes[side] - ankles[side]).lerp(back, turn);
            // Keep the same lateral motion as the hips even when they turn away from the edge.
            let tuck = frame.ahead * (far * tall * (share - turn) * posture.brace);
            ankles[side] = ankles[side].lerp(ankle, share) + Vec3::Z * (0.01 * arc) + tuck;
            toes[side] = ankles[side] + foot + frame.right * (sign * 0.065 * arc);
        }
        torso.pitch = lerp(torso.pitch, 1.5, share);
        torso.curl = share * curl(cue, frame, hips, tall);
    }
    if let Some(edge) = cue.edge {
        let held = cue.touches.map(|touch| touch.map_or(0.0, |touch| touch.holds));
        let sway = held[1] - held[0];
        let hips = edge.hips(sway, tall);
        let go = |from: Vec3, to: Vec3| from.lerp(to, posture.over).with_z(lerp(from.z, to.z, posture.hang));
        torso.hips = go(torso.hips, hips);
        for (side, sign) in [(0_usize, -1.0_f32), (1, 1.0)] {
            let (ankle, toe) = edge.foot(sign, hips, tall);
            (ankles[side], toes[side]) = (go(ankles[side], ankle), go(toes[side], toe));
            // While rolling over the rim the hips rise first. Keep the legs trailing
            // instead of drawing both heels up together under the body.
            let below = ankles[side] - torso.hips;
            let reach = (0.46 * tall - below.length()).max(0.0);
            let across = smooth(3.0 * posture.prone * posture.over);
            let trail = below * (reach * across / below.length().max(0.12 * tall));
            ankles[side] += trail;
            let arc = posture.prone * swing(posture.over);
            toes[side] += trail + edge.right() * (sign * 0.055 * tall * arc);
        }
        // Rise clear of the rim before folding over it. Otherwise a shoulder can go
        // straight through its planted palm and flip the elbow as the body comes up.
        let planted = held[0].max(held[1]) * posture.over;
        torso.pitch = lerp(torso.pitch, 0.04, posture.hang.max(planted));
        torso.curl *= 1.0 - posture.hang;
        // The shoulder over the hand that holds alone is the higher one.
        torso.roll = -0.16 * sway * posture.hang;
    }
}

/// How far the back of somebody on the front bends down from the waist, in radians: up to look ahead, or down over the
/// edge until a hand is long enough. Whoever has a hand on somebody keeps the chest down.
fn curl(cue: &Cue, frame: &Frame, hips: Vec3, tall: f32) -> f32 {
    const UP: f32 = -0.4;
    const FLAT: f32 = 0.08;
    const STEPS: u8 = 30;
    /// The waist is this far from the hips, the shoulders this far from the waist, and an arm this long.
    const SPINE: [f32; 2] = [0.09, 0.19];
    const LONG: f32 = 0.35;
    let touches = cue.touches.iter().flatten().filter(|touch| touch.share > 0.0);
    let Some(touch) = touches.max_by(|a, b| a.share.total_cmp(&b.share)) else { return UP };
    let short = |curl: f32| {
        let (sin, cos) = libm::sincosf(curl);
        let shoulder = hips + frame.ahead * ((SPINE[1] * cos + SPINE[0]) * tall) - Vec3::Z * (SPINE[1] * sin * tall);
        shoulder.distance(touch.place) - LONG * tall
    };
    // Without an edge the floor is in the way.
    let most = if cue.brink.is_some() { 1.15 } else { FLAT };
    let step = |step: u8| lerp(FLAT, most, f32::from(step) / f32::from(STEPS));
    let mut best = (short(FLAT), FLAT);
    for next in 1..=STEPS {
        if best.0 <= 0.0 {
            break;
        }
        let left = short(step(next));
        if left <= 0.0 {
            // Between two steps, so that the back does not go in jerks.
            best = (0.0, lerp(best.1, step(next), best.0 / (best.0 - left)));
        } else if left < best.0 {
            best = (left, step(next));
        }
    }
    // Nobody bends down to what is beside them or behind.
    let ahead = smooth(((touch.place - hips).dot(frame.ahead) / tall - SPINE[0]) / 0.12);
    lerp(UP, lerp(FLAT, best.1, ahead), touch.share)
}

impl Torso {
    /// Where a place on the upper body goes, which was at `away` from the hips while they stood.
    pub(crate) fn out(&self, away: Vec3, waist: Vec3) -> Vec3 {
        if self.curl == 0.0 {
            return self.hips + self.turn * away;
        }
        self.hips + self.turn * waist + self.chest * (away - waist)
    }

    /// Sets the ways of the body once its lean is known.
    pub(crate) fn turned(mut self, frame: &Frame, twist: Quat) -> Self {
        let lean = |angle: f32| Quat::from_axis_angle(frame.right, -angle);
        self.turn = lean(self.pitch) * twist;
        if self.roll != 0.0 {
            self.turn = Quat::from_axis_angle(frame.ahead, self.roll) * self.turn;
        }
        self.chest = if self.curl == 0.0 { self.turn } else { lean(self.curl) * self.turn };
        (self.up, self.ahead) = (self.chest * Vec3::Z, self.chest * frame.ahead);
        self
    }
}

/// How somebody hangs from an edge at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hung<'a> {
    pub on: &'a str,
    /// Whether the left hand and the right hand are on the edge.
    pub hands: [bool; 2],
    /// Whether there is a wall for the feet.
    pub wall: bool,
}

impl<'a> Stage<'a> {
    /// What somebody hangs from, while they do.
    pub fn hung(&self, name: &str, time: f32) -> Option<Hung<'a>> {
        let index = self.scene.cast.iter().position(|person| person.id == name)?;
        let on = self.scene.cast[index].actions.iter().find_map(|action| {
            let Action::Pose { pose: Pose::Hang, on: Some(on), start, end, .. } = action else { return None };
            (*start..*end).contains(&time).then_some(on)
        })?;
        let edge = self.edge(index, time, Pose::Hang)?;
        let clings = self.clings(index, time);
        let hands = [Hand::Left, Hand::Right].map(|hand| {
            let busy =
                |one: &Contact<'_>| one.hand == hand && !matches!(one.goal, Goal::Edge(_)) && one.share(time).0 > 0.5;
            clings[usize::from(hand == Hand::Right)].is_some() && !self.contacts[index].iter().any(busy)
        });
        Some(Hung { on, hands, wall: edge.wall })
    }

    /// Whether somebody who is on the front has the chest at an edge.
    pub fn at_edge(&self, name: &str, time: f32) -> bool {
        let index = self.scene.cast.iter().position(|person| person.id == name);
        index.is_some_and(|index| self.edge(index, time, Pose::Prone).is_some())
    }

    /// The edge that somebody hangs from, or that is ahead of somebody who goes down on the front.
    pub(crate) fn edge(&self, index: usize, time: f32, wanted: Pose) -> Option<Edge> {
        let person = &self.scene.cast[index];
        let (on, start, end) = person.actions.iter().find_map(|action| {
            let Action::Pose { pose, on: Some(on), start, end, .. } = action else { return None };
            let now = *pose == wanted && (*start - 0.1..end + CLIMB + 0.1).contains(&time);
            now.then_some((on, *start, *end))
        })?;
        let prop = self.scene.props.iter().find(|prop| prop.id == *on)?;
        let solid = self.solid(prop, time, &[]);
        let raft = self.raft(index, time);
        let track = &self.tracks[index];
        // They come up where they hung, wherever they go after it.
        let ground = track.place(time.clamp(start, end)).extend(0.0);
        let place = solid.local(raft.map_or(ground, |raft| raft.out(ground))).truncate();
        let half = solid.size.truncate() / 2.0;
        let tall = trunk(person);
        let (at, out) = if wanted == Pose::Hang {
            nearest(place, half, 0.16 * tall)
        } else {
            let ahead = forward(track.heading(start));
            let ahead = raft.map_or(ahead, |raft| raft.turn * ahead);
            let ahead = Vec2::new(ahead.dot(solid.axes[0]), ahead.dot(solid.axes[1]));
            beyond(place, ahead, half).filter(|(at, _)| at.distance(place) < NEAR * tall)?
        };
        let place = solid.centre + solid.axes[0] * at.x + solid.axes[1] * at.y + solid.axes[2] * (solid.size.z / 2.0);
        let out = solid.axes[0] * out.x + solid.axes[1] * out.y;
        let into =
            |place: Vec3, out: Vec3| raft.map_or((place, out), |raft| (raft.into(place), raft.turn.inverse() * out));
        let (place, out) = into(place, out);
        let mut edge = Edge { place, out: out.with_z(0.0).normalize_or(Vec3::Y), wall: false };
        if wanted == Pose::Hang {
            let foot = edge.place - edge.out * 0.08 - Vec3::Z * (ANKLES * tall);
            let foot = raft.map_or(foot, |raft| raft.out(foot));
            let inside = |solid: &Solid| solid.local(foot).abs().cmple(solid.size / 2.0).all();
            edge.wall = inside(&solid)
                || self.scene.props.iter().any(|prop| {
                    // What somebody wears or holds is no wall.
                    prop.guide.is_none()
                        && !self.scene.cast.iter().any(|one| Some(&one.id) == prop.on.as_ref())
                        && inside(&self.solid(prop, time, &[]))
                });
        }
        Some(edge)
    }

    /// Where the eyes of somebody are who is on the front or hangs, and how far they are there. Seen from what carries them.
    pub(crate) fn low_eyes(&self, index: usize, time: f32, (prone, hang): (f32, f32)) -> Option<(Vec3, f32)> {
        let tall = trunk(&self.scene.cast[index]);
        if hang > 0.0
            && let Some(edge) = self.edge(index, time, Pose::Hang)
        {
            return Some((edge.place + (edge.out * 0.1 - Vec3::Z * 0.23) * tall, hang));
        }
        if prone <= 0.0 {
            return None;
        }
        let track = &self.tracks[index];
        let ahead = forward(track.heading(time));
        let hips = self.edge(index, time, Pose::Prone).map_or_else(
            || track.place(time).extend(0.0) + ahead * (0.47 * tall),
            |brink| brink.place - brink.out * (BACK * tall),
        );
        Some((hips + (ahead * 0.33 + Vec3::Z * 0.2) * tall, prone))
    }
}

/// The nearest place on the rim of a top, at least `clear` from its corners, and the way out from there.
fn nearest(place: Vec2, half: Vec2, clear: f32) -> (Vec2, Vec2) {
    let away = place.abs() - half;
    let room = (half - Vec2::splat(clear)).max(Vec2::ZERO);
    if away.x > away.y {
        (Vec2::new(half.x.copysign(place.x), place.y.clamp(-room.y, room.y)), Vec2::new(1.0_f32.copysign(place.x), 0.0))
    } else {
        (Vec2::new(place.x.clamp(-room.x, room.x), half.y.copysign(place.y)), Vec2::new(0.0, 1.0_f32.copysign(place.y)))
    }
}

/// Where the way ahead of somebody who is on a top leaves it, and the way out from there.
fn beyond(place: Vec2, ahead: Vec2, half: Vec2) -> Option<(Vec2, Vec2)> {
    if place.abs().cmpgt(half).any() {
        return None;
    }
    let far = |ahead: f32, place: f32, half: f32| {
        if ahead.abs() < 1e-3 { f32::INFINITY } else { (half.copysign(ahead) - place) / ahead }
    };
    let (x, y) = (far(ahead.x, place.x, half.x), far(ahead.y, place.y, half.y));
    let out = if x < y { Vec2::new(1.0_f32.copysign(ahead.x), 0.0) } else { Vec2::new(0.0, 1.0_f32.copysign(ahead.y)) };
    Some((place + ahead * x.min(y), out))
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Scene, from_json};
    use glam::Vec3;

    use crate::{Figure, Part, Stage};

    /// Red drops beside a ledge whose top is at 8 metres and whose wall is at 0, and Blue hauls them up from 5 seconds on.
    fn scene() -> Scene {
        from_json(&std::fs::read("../../../../../examples/ledge.scene.json").unwrap()).unwrap()
    }

    fn wrists(figure: &Figure) -> Vec<Vec3> {
        figure.bones.iter().filter(|bone| bone.part == Part::Forearm).map(|bone| bone.to).collect()
    }

    #[test]
    fn whoever_hangs_has_both_hands_on_the_edge_and_the_feet_on_the_wall() {
        let scene = scene();
        let red = Stage::new(&scene).at(2.3).people.remove(0);
        for hand in red.hands {
            assert!((hand.z - 8.0).abs() < 0.05 && hand.y.abs() < 0.06, "{hand}");
        }
        assert!(red.marks.crown.z < 8.0 && red.marks.feet.z < 6.6, "{:?}", red.marks);
        for bone in red.bones.iter().filter(|bone| bone.part == Part::Foot) {
            assert!((-0.12..0.0).contains(&(bone.to.y + bone.to_radius)), "{bone:?}");
        }
        // The body is close to the wall and not in it.
        assert!((-0.35..-0.12).contains(&red.marks.waist.y), "{:?}", red.marks);
        assert!(crate::turn_between(red.facing, 0.0).abs() < 1.0);
    }

    #[test]
    fn whoever_hauls_keeps_the_hips_on_the_floor_and_the_wrist_in_the_hand() {
        let scene = scene();
        let stage = Stage::new(&scene);
        for step in 0_u8..=26 {
            let time = f32::from(step).mul_add(0.1, 3.0);
            let people = stage.at(time).people;
            let hips = people[1].bones[0].from;
            assert!((8.05..8.25).contains(&hips.z), "{time}: {hips}");
            let gap = wrists(&people[0])[1].distance(people[1].hands[0]);
            assert!(gap < 0.12, "{time}: the hand is {gap} m from the wrist");
        }
        // The other hand of whoever hangs stays where it was.
        assert_eq!(stage.hung("red", 4.0).map(|hung| (hung.hands, hung.wall)), Some(([true, false], true)));
    }

    #[test]
    fn nobody_jumps_from_one_pose_to_the_next() {
        let scene = scene();
        let stage = Stage::new(&scene);
        let mut last = stage.at(0.0).people;
        for frame in 1_u16..=192 {
            let people = stage.at(f32::from(frame) / 24.0).people;
            for (now, before) in people.iter().zip(&last) {
                for (one, other) in now.bones.iter().zip(&before.bones) {
                    let speed = one.to.distance(other.to) * 24.0;
                    assert!(speed < 9.0, "{} {frame}: {:?} goes at {speed} m/s", now.id, one.part);
                }
            }
            last = people;
        }
    }

    #[test]
    fn without_a_wall_the_legs_are_loose() {
        let mut scene = scene();
        scene.props.retain(|prop| prop.id != "cliff");
        assert_eq!(Stage::new(&scene).hung("red", 2.3).map(|hung| hung.wall), Some(false));
    }
}
