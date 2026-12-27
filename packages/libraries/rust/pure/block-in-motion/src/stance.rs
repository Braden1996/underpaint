//! Keep a recorded stance attached to its own floor, even as the floor moves through the world.
use block_in_bank::RATE;
use glam::Vec2;

use crate::act::posture;
use crate::choose::whole;
use crate::joint::{Chain, forward, right_of};
use crate::plant::Feet;
use crate::{Figure, Moment, Part, Stage, smooth};

/// The recording supplies the interval, independently of any correction to the posed foot.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Plant {
    first: usize,
    last: usize,
    ball: Vec2,
    strength: f32,
}

/// One ball of a foot during a recorded stance, in the carrier's coordinate system.
#[derive(Clone, Debug)]
pub struct Footfall {
    pub who: String,
    pub side: usize,
    /// The beat of touchdown. Never compare two different steps.
    pub step: usize,
    pub at: [f32; 2],
    /// Signed clearance from the bottom of the ball's rig capsule, in metres.
    pub gap: f32,
}

pub(crate) fn anchors(feet: &[Feet], down: &[[[bool; 2]; 2]]) -> Vec<[Option<Plant>; 2]> {
    let mut result = vec![[None; 2]; feet.len()];
    for side in 0..2 {
        let mut index = 0;
        while index < down.len() {
            let first = index;
            while index < down.len() && down[index][side][1] {
                index += 1;
            }
            if index == first {
                index += 1;
                continue;
            }
            // One isolated beat gives no evidence for a plant. The heel may lift at push-off.
            if index - first >= 2 {
                let ball =
                    feet[first..index].iter().map(|f| f.balls[side].truncate()).sum::<Vec2>() / whole(index - first);
                let plant = Plant { first, last: index - 1, ball, strength: 0.0 };
                for beat in &mut result[first..index] {
                    beat[side] = Some(plant);
                }
            }
        }
    }
    result
}

impl Stage<'_> {
    /// Is the actor walking or running on the support, outside any stunt or seated posture?
    pub fn walking(&self, actor: usize, time: f32) -> bool {
        let Some(track) = self.tracks.get(actor) else { return false };
        if track.tumble(time).is_some() || !track.walk(time).is_some_and(|walk| time < walk.end) {
            return false;
        }
        let p = posture(&self.scene.cast[actor], time);
        [p.sit, p.lie, p.ride, p.kneel, p.hang, p.prone, p.over].iter().all(|v| *v <= 0.0)
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a bounded nonnegative beat")]
    fn stance(&self, actor: usize, side: usize, time: f32) -> Option<(Plant, f32)> {
        let beat = (time * RATE).max(0.0);
        let plants = &self.takes[actor].plants;
        let at = |i| plants.get(i).and_then(|pair: &[Option<Plant>; 2]| pair[side]);
        let index = beat.floor() as usize;
        let plant = at(index).or_else(|| at(index.checked_add(1)?))?;
        let edge = (beat - whole(plant.first)).min(whole(plant.last) - beat);
        Some((plant, smooth(1.0 + edge)))
    }

    /// Re-sample the finished rig, including both tilt and translation of what carries it.
    pub fn footfalls(&self, moment: &Moment, time: f32) -> Vec<Footfall> {
        let mut samples = Vec::new();
        for (actor, person) in moment.people.iter().enumerate() {
            if !self.walking(actor, time) {
                continue;
            }
            let base = self.raft(actor, time);
            for side in 0..2 {
                let Some((plant, share)) = self.stance(actor, side, time) else { continue };
                if share < 0.5 {
                    continue;
                }
                let Some(foot) = person.bones.iter().filter(|b| b.part == Part::Foot).nth(2 * side) else { continue };
                let ball = base.map_or(foot.to, |floor| floor.into(foot.to));
                samples.push(Footfall {
                    who: person.id.clone(),
                    side,
                    step: plant.first,
                    at: ball.truncate().to_array(),
                    gap: ball.z - foot.to_radius,
                });
            }
        }
        samples
    }

    /// Called before carrying the figure. A wall becomes the local XY plane just like a level floor.
    pub(crate) fn plant_feet(&self, actor: usize, time: f32, figure: &mut Figure) {
        if self.walking(actor, time) {
            for side in 0..2 {
                if let Some((plant, weight)) = self.stance(actor, side, time)
                    && plant.strength > 0.0
                {
                    settle(figure, side, plant.ball, smooth(weight * 2.0) * plant.strength);
                }
            }
        }
    }
}

// Choose one strength for the whole step. An unreachable touchdown should never yank the foot
// sideways at push-off. Test each interval on the same clock as the film, including fractional starts.
impl Stage<'_> {
    pub(crate) fn fit_steps(&mut self, actor: usize) {
        use std::collections::BTreeMap;
        const LEVELS: [f32; 5] = [1.0, 0.75, 0.5, 0.25, 0.0];
        let mut fits = BTreeMap::<(usize, usize), [f32; 5]>::new();
        let fps = f32::from(self.scene.fps.max(1));
        for shot in &self.scene.shots {
            let mut last = [None; 2];
            for frame in 0..u16::MAX {
                let local = f32::from(frame) / fps;
                if local + 0.5 / fps >= shot.seconds {
                    break;
                }
                let at = shot.from + local;
                if !self.walking(actor, at) {
                    continue;
                }
                for (side, prev) in last.iter_mut().enumerate() {
                    let Some((plant, share)) = self.stance(actor, side, at) else { continue };
                    if share < 0.5 {
                        continue;
                    }
                    let raw = self.uncarried(actor, at, [None; 2]);
                    let samples = LEVELS.map(|strength| {
                        let mut trial = raw.clone();
                        if strength > 0.0 {
                            settle(&mut trial, side, plant.ball, strength);
                        }
                        trial
                            .bones
                            .iter()
                            .filter(|b| b.part == Part::Foot)
                            .nth(side * 2)
                            .map_or(Vec2::ZERO, |b| b.to.truncate())
                    });
                    let score = fits.entry((plant.first, side)).or_default();
                    if let Some((before, step, from)) = prev.replace((frame, plant.first, samples))
                        && step == plant.first
                        && before + 1 == frame
                    {
                        let speed = std::array::from_fn::<_, 5, _>(|i| samples[i].distance(from[i]) * fps);
                        for (cost, v) in score.iter_mut().zip(speed) {
                            // Tiny changes under 5 cm/s can come from ankle roll. Preserve every faster delta.
                            *cost += if v > speed[4].max(0.05) + 0.0001 { f32::INFINITY } else { v * v };
                        }
                    }
                }
            }
        }
        for ((first, side), score) in fits {
            let best = (0..LEVELS.len()).min_by(|&i, &j| score[i].total_cmp(&score[j])).unwrap_or(4);
            for beat in &mut self.takes[actor].plants[first..] {
                let Some(plant) = beat[side].as_mut().filter(|p| p.first == first) else { break };
                plant.strength = LEVELS[best];
            }
        }
    }
}

fn settle(person: &mut Figure, side: usize, anchor: Vec2, share: f32) {
    let parts = |part| person.bones.iter().enumerate().filter(move |(_, b)| b.part == part).map(|(i, _)| i);
    let mut foot = parts(Part::Foot).skip(2 * side);
    let (Some(thigh), Some(shin), Some(heel), Some(toe)) =
        (parts(Part::Thigh).nth(side), parts(Part::Shin).nth(side), foot.next(), foot.next())
    else {
        return;
    };
    let [leg, calf, sole, tip] = [thigh, shin, heel, toe].map(|i| person.bones[i]);
    let (hip, knee, ankle) = (leg.from, leg.to, calf.to);
    let (upper, lower) = (hip.distance(knee), knee.distance(ankle));
    // Preserve floor clearance first. A horizontal lock outside the leg's reach must yield, not lift the foot.
    let ball = sole.to_radius - sole.to.z;
    let raise = ball.max(sole.from_radius - sole.from.z).max(tip.to_radius - tip.to.z).min(ball.max(0.0));
    let delta = (anchor - sole.to.truncate())
        .clamp_length_max(0.075 * person.trunk)
        .extend(raise.clamp(-0.035 * person.trunk, 0.035 * person.trunk))
        * share;
    if delta.length_squared() < 1e-10 {
        return;
    }
    let far = upper + lower - 0.0001;
    let proposed = ankle + delta - hip;
    let z = proposed.z.clamp(-far, far);
    let radius = (far * far - z * z).max(0.0).sqrt();
    let reachable = proposed.truncate().clamp_length_max(radius).extend(z);
    if reachable.length() < (upper - lower).abs() + 0.001 {
        return;
    }
    let shift = (hip + reachable - ankle).clamp_length_max(0.09 * person.trunk);
    let goal = ankle + shift;
    let out = right_of(person.facing) * if side == 0 { -1.0 } else { 1.0 };
    let ahead = forward(person.facing);
    let chain = Chain::leg(person.trunk, ahead, out, ahead);
    let (joint, end) = chain.solve(hip, goal, knee - hip);
    if end.distance_squared(goal) > 1e-10 {
        return;
    }
    person.bones[thigh].to = joint;
    person.bones[shin].from = joint;
    person.bones[shin].to = goal;
    for part in [heel, toe] {
        person.bones[part].from += shift;
        person.bones[part].to += shift;
    }
}

#[cfg(test)]
mod tests {
    use crate::Stage;
    use block_in_schema::{Scene, from_json};

    fn chase() -> Scene {
        from_json(
            br#"{"version":1,"id":"race","fps":24,
          "props":[{"id":"deck","at":[0,0],"size":[0.02,0.02,0.01],
            "moves":[{"time":0,"tilt":[0,0],"at":[0,0]},{"time":4,"tilt":[0,90],"at":[12,7]}]}],
          "cast":[{"id":"one","height":1.7,"at":[0,0],"facing":0,
            "actions":[{"kind":"walk","to":[0,26],"pace":"sprint","start":0,"end":4}]}],
          "shots":[{"id":"go","of":"one","from":0,"seconds":4,"size":"full","lens":24}]}"#,
        )
        .unwrap()
    }

    #[test]
    fn a_turning_floor_does_not_add_slip_and_repairs_preserve_leg_lengths() {
        let base = chase();
        let mut carried = base.clone();
        carried.cast[0].on = Some("deck".into());
        let mut fixed = carried.clone();
        fixed.motion.feet.push("one".into());
        let [flat, turn, repair] = [&base, &carried, &fixed].map(Stage::new);
        let mut count = 0;
        let mut changed = 0;
        for i in 0_u16..96 {
            let t = f32::from(i) / 24.0;
            let (a, b, c) = (flat.at(t), turn.at(t), repair.at(t));
            let on_floor = flat.footfalls(&a, t);
            let on_wall = turn.footfalls(&b, t);
            assert_eq!(on_floor.len(), on_wall.len());
            for (before, after) in on_floor.iter().zip(on_wall) {
                count += 1;
                assert_eq!((before.step, before.side), (after.step, after.side));
                assert!((before.gap - after.gap).abs() < 0.0001);
                for d in 0..2 {
                    assert!((before.at[d] - after.at[d]).abs() < 0.0001);
                }
            }
            assert_eq!(b.people[0].place, c.people[0].place);
            assert_eq!(b.people[0].hands, c.people[0].hands);
            for (before, after) in b.people[0].bones.iter().zip(&c.people[0].bones) {
                changed += usize::from(before != after);
                assert!((before.from.distance(before.to) - after.from.distance(after.to)).abs() < 0.0001);
            }
        }
        assert!(count > 10 && changed > 5);
        let later = repair.at(2.75);
        let _ = repair.at(0.1);
        assert_eq!(later, repair.at(2.75));
    }
}
