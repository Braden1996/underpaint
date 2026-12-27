//! A damped motor follows the directed pose. Sample contact loads on the recording clock,
//! integrate between changes analytically and keep the result for random access.
use std::ops::Range;
use std::sync::Arc;

use block_in_bank::RATE;
use block_in_physics::{Kind, Motor};
use block_in_schema::{Action, Performer, Pose, Scene, Spot};
use glam::Vec3;

use crate::Stage;
use crate::act::CLIMB;
use crate::body::{Cue, Frame};
use crate::choose::whole;
use crate::course::beats;
use crate::limbs::Torso;
use crate::support::mass;

/// Natural frequency in radians per second. A change of load settles in about half a second.
const OMEGA: f32 = 13.0;

/// Intervals in scene time when hands can take weight, including the push over a rim.
pub fn load_windows(scene: &Scene) -> impl Iterator<Item = Range<f32>> + '_ {
    scene.cast.iter().flat_map(|p| &p.actions).filter_map(|a| {
        if let Action::Pose { pose: Pose::Hang, start, end, .. } = a {
            Some(*start..end + CLIMB)
        } else if let Action::Reach { spot: Spot::Wrist, start, end, .. } = a {
            Some(*start..*end)
        } else {
            None
        }
    })
}

/// Allow the initial drop into a hang and any deliberate stunt.
pub fn needs_support(person: &Performer, time: f32) -> bool {
    person.actions.iter().any(|a| {
        matches!(a, Action::Pose { pose: Pose::Hang, start, end, .. }
        if (start + 0.6..*end).contains(&time))
    }) && !person.actions.iter().any(|a| {
        matches!(a, Action::Stunt { start, end, .. }
            if (*start..*end).contains(&time))
    })
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Motion(Arc<[Vec<Key>]>);

#[derive(Clone, Copy, Debug, Default)]
struct Key {
    time: f32,
    motor: Motor,
    acceleration: Vec3,
}

impl Key {
    fn at(self, time: f32) -> Motor {
        self.motor.advance(time - self.time, OMEGA, self.acceleration)
    }
}

impl Motion {
    /// Solve from the intended contacts first. The final pose then refits limbs to those
    /// targets and reports the contacts it actually made. No frame ever calls itself.
    pub(crate) fn of(stage: &Stage<'_>) -> Self {
        let spans = load_windows(stage.scene);
        let mut times = Vec::new();
        let end = stage.end();
        for span in spans {
            let (from, until) = (span.start.max(0.0), span.end.min(end));
            if from >= until {
                continue;
            }
            // Keep even sub-frame catches and releases at their exact time.
            times.extend([from, until]);
            if until - from < 1.0 / RATE {
                // At acquisition the load is still zero and at release the hand is free.
                times.push(f32::midpoint(from, until));
            }
            times.extend((beats(from)..=beats(until)).map(|i| whole(i) / RATE).filter(|t| from < *t && *t < until));
        }
        if times.is_empty() && stage.falls.is_none() {
            return Self::default();
        }
        times.sort_by(f32::total_cmp);
        times.dedup();
        let mut paths = vec![Vec::new(); stage.scene.cast.len()];
        for time in times {
            for (path, force) in paths.iter_mut().zip(stage.forces(time)) {
                change(path, time, force, Vec3::ZERO);
            }
        }
        // Insert each impact at its actual time, including between recording beats.
        if let Some(falls) = &stage.falls {
            for hit in &falls.past.touches {
                if !matches!(hit.kind, Kind::Hit | Kind::Break) || hit.impulse <= 0.0 {
                    continue;
                }
                let Some(actor) = stage.scene.cast.iter().position(|p| p.id == hit.with) else { continue };
                let impulse = stage.local(actor, hit.start, hit.reaction);
                let speed = impulse / mass(&stage.scene.cast[actor]).max(0.1);
                change(&mut paths[actor], hit.start, Vec3::ZERO, speed.clamp_length_max(2.0));
            }
        }
        for path in &mut paths {
            path.sort_by(|a, b| a.time.total_cmp(&b.time));
            let mut last = Key::default();
            for key in path {
                let mut motor = last.at(key.time);
                if key.motor.velocity != Vec3::ZERO {
                    motor.velocity += key.motor.velocity;
                    key.acceleration = last.acceleration;
                }
                key.motor = motor;
                last = *key;
            }
        }
        Self(paths.into())
    }
}

fn change(path: &mut Vec<Key>, time: f32, acceleration: Vec3, velocity: Vec3) {
    if velocity == Vec3::ZERO && path.last().map_or(Vec3::ZERO, |k| k.acceleration) == acceleration {
        return;
    }
    path.push(Key { time, acceleration, motor: Motor { velocity, ..Motor::default() } });
}

impl Stage<'_> {
    fn local(&self, actor: usize, time: f32, force: Vec3) -> Vec3 {
        self.raft(actor, time).map_or(force, |base| base.turn.inverse() * force)
    }

    /// Equal and opposite hand loads act on the two bodies. A pull off the centre
    /// line also supplies a moment, resisted by shifting the hips under the hand.
    fn forces(&self, time: f32) -> Vec<Vec3> {
        let people = self.people(time);
        let loads = self.loads(&people, time);
        let down = self.pull(time).normalize_or(Vec3::NEG_Z);
        let mut net = vec![Vec3::ZERO; people.len()];
        for (actor, support) in loads.iter().enumerate() {
            for load in &support.loads {
                let person = &people[actor];
                let arm = (load.point - person.marks.waist) / person.trunk.max(0.1);
                let lever = arm.reject_from_normalized(down);
                let pull = (down + lever) * load.force;
                net[actor] += pull;
                net[load.actor] -= pull;
            }
            if needs_support(&self.scene.cast[actor], time) {
                net[actor] += down * support.unsupported;
            }
        }
        net.into_iter().enumerate().map(|(i, force)| self.local(i, time, force) / loads[i].mass.max(0.1)).collect()
    }

    /// Motor excursion in metres in the actor's support frame, before the pose limits travel.
    pub fn response(&self, index: usize, time: f32) -> Vec3 {
        let Some(path) = self.active.0.get(index) else { return Vec3::ZERO };
        let Some(i) = path.partition_point(|k| k.time <= time).checked_sub(1) else { return Vec3::ZERO };
        let key = path[i];
        if key.acceleration == Vec3::ZERO && time - key.time > 1.5 {
            return Vec3::ZERO;
        }
        key.at(time).offset.clamp_length_max(0.03 * self.scene.cast[index].height)
    }
}

/// Let the knees yield and the torso turn into the pull. The floor, seat and rim
/// constrain travel. Fit the arms and legs only after moving the body.
pub(crate) fn drive(torso: &mut Torso, frame: &Frame, cue: &Cue, tall: f32) {
    let shift = cue.response;
    if shift == Vec3::ZERO {
        return;
    }
    let p = cue.posture;
    let flat = p.prone.max(p.lie).max(p.sit).max(p.kneel);
    let free = 1.0 - 0.85 * flat.max(p.hang);
    let low = shift.z.min(shift.z * p.over);
    torso.hips += shift.with_z(low) * free;
    torso.pitch += (shift.dot(frame.ahead) - low * 0.4) * free / tall;
    torso.roll += shift.dot(frame.right) * (1.0 - p.lie) / tall;
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use block_in_schema::{Action, from_json};
    use glam::Vec3;

    use crate::Stage;

    #[test]
    fn a_brief_catch_between_beats_loads_once_and_replays_in_a_new_camera() {
        let mut scene = from_json(include_bytes!("../../../../../../examples/ledge.scene.json")).unwrap();
        for actor in &mut scene.cast {
            for action in &mut actor.actions {
                if let Action::Reach { start, end, .. } = action {
                    *start = 3.005;
                    *end = 3.045;
                }
            }
        }
        let stage = Stage::new(&scene);
        let mut coverage = scene.clone();
        coverage.shots[0].path[0].eye[0] += 0.5;
        let other = stage.refilm(&coverage);
        assert!(Arc::ptr_eq(&stage.active.0, &other.active.0));
        assert_eq!(stage.response(1, 3.0), Vec3::ZERO);
        assert!(stage.response(1, 3.1).z < 0.0);
        assert_eq!(stage.response(1, 3.1), other.response(1, 3.1));
        assert!(stage.response(1, 4.0).length() < 0.0001);
        assert_eq!(stage.response(1, 3.0), Vec3::ZERO);
    }

    #[test]
    fn an_ordinary_performance_needs_no_motor_history() {
        let scene = from_json(include_bytes!("../../../../../../examples/letter.scene.json")).unwrap();
        let stage = Stage::new(&scene);
        assert_eq!(stage.active.0.len(), 0);
        assert_eq!(stage.response(0, 0.5), Vec3::ZERO);
    }
}
