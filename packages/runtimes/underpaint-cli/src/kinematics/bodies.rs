//! Read the final pose independently of the solvers. Never measure drift in world space.
use std::collections::BTreeMap;

use block_in_motion::{Moment, Part, Stage};
use glam::Vec3;

use super::{Check, Evidence};

#[derive(Default)]
struct History {
    air: f32,
    prior: Vec<Vec3>,
    last: Vec<Vec3>,
}

#[derive(Default)]
pub(super) struct Bodies {
    actors: BTreeMap<usize, History>,
    paws: BTreeMap<(String, usize), (usize, i32, [f32; 2])>,
}

impl Bodies {
    pub(super) fn sample(
        &mut self,
        findings: &mut Evidence,
        stage: &Stage<'_>,
        moment: &Moment,
        (shot, frame): (usize, usize),
        time: f32,
    ) {
        let fps = f32::from(stage.scene().fps);
        for paw in stage.paw_contacts(moment, time) {
            findings.sample(shot, &paw.who, Check::Dig, frame, -paw.gap * 100.0);
            if paw.planted {
                findings.sample(shot, &paw.who, Check::Paw, frame, paw.gap.abs() * 100.0);
                let key = (paw.who.clone(), paw.leg);
                if let Some((last, step, at)) = self.paws.insert(key, (frame, paw.step, paw.at))
                    && last + 1 == frame
                    && step == paw.step
                {
                    findings.sample(
                        shot,
                        &paw.who,
                        Check::Skid,
                        frame,
                        (at[0] - paw.at[0]).hypot(at[1] - paw.at[1]) * fps,
                    );
                }
            }
        }
        for (i, actor) in moment.people.iter().enumerate() {
            if !stage.walking(i, time) {
                self.actors.remove(&i);
                continue;
            }
            let history = self.actors.entry(i).or_default();
            let floor = stage.scene().cast[i].on.as_ref().and_then(|id| moment.props.iter().find(|p| p.id == *id));
            let local = |p: Vec3| floor.map_or(p, |support| support.local(p) + Vec3::Z * support.size.z * 0.5);
            let gap = actor
                .bones
                .iter()
                .filter(|b| b.part == Part::Foot)
                .step_by(2)
                .map(|b| local(b.to).z - b.to_radius)
                .reduce(f32::min);
            if let Some(clearance) = gap {
                history.air = if clearance > 0.05 { history.air + 1.0 / fps } else { 0.0 };
                findings.sample(shot, &actor.id, Check::Flight, frame, history.air);
                findings.sample(shot, &actor.id, Check::Sink, frame, -clearance * 100.0);
            }
            let root = local(actor.place);
            let pose: Vec<_> = actor
                .bones
                .iter()
                .filter(|b| {
                    matches!(
                        b.part,
                        Part::Foot
                            | Part::Shin
                            | Part::Thigh
                            | Part::UpperArm
                            | Part::Forearm
                            | Part::Hand
                            | Part::Head
                            | Part::Trunk
                    )
                })
                .map(|b| (local(b.to) - root) / actor.height.max(0.1))
                .collect();
            // A single foot can reverse very quickly on a sprint. Look for a discontinuity
            // across the whole pose rather than confusing the fastest limb with the body.
            let mut count = 0.0;
            let mut energy = 0.0;
            for ((a, b), c) in history.prior.iter().zip(&history.last).zip(&pose) {
                energy += ((*c - *b) - (*b - *a)).length_squared();
                count += 1.0;
            }
            if count > 0.0 {
                findings.sample(shot, &actor.id, Check::Snap, frame - 1, (energy / count).sqrt() * fps);
            }
            history.prior = std::mem::replace(&mut history.last, pose);
        }
    }
}
