//! Film-clock diagnostics. A moving platform is the coordinate frame, never a source of foot slip.
use std::collections::BTreeMap;

use block_in_motion::{ContactGap, Stage};
use block_in_schema::{Prop, Scene};
use serde_json::{Value, json};

use crate::{Fault, film};
mod bodies;
mod support;

#[derive(Debug, Clone, Copy, Ord, PartialOrd, Eq, PartialEq)]
pub(crate) enum Check {
    Contact,
    Plant,
    Slip,
    Paw,
    Skid,
    Dig,
    Sink,
    Flight,
    Snap,
    Pole,
    Drive,
    Floor,
    Roll,
}

impl Check {
    pub(crate) const fn limit(self) -> f32 {
        match self {
            Self::Contact => ContactGap::LIMIT * 100.0,
            Self::Plant | Self::Paw | Self::Dig | Self::Sink => 3.0,
            Self::Slip | Self::Skid => 0.55,
            Self::Flight => 0.30,
            Self::Snap => 2.5,
            Self::Pole => 0.95,
            Self::Drive => 38.0,
            Self::Floor => 20.0,
            Self::Roll => 40.0,
        }
    }

    const fn labels(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Contact => ("Grasp gap", "Distance between the palm and the scripted hand, wrist or edge.", "cm"),
            Self::Plant => ("Foot clearance", "Absolute gap or penetration at the ball during recorded stance.", "cm"),
            Self::Slip => ("Foot slide", "Speed along the supporting surface within one recorded step.", "m/s"),
            Self::Paw => ("Paw clearance", "Absolute gap at a supporting paw on its scheduled stance.", "cm"),
            Self::Skid => ("Paw slide", "Speed along the carrier within a single paw plant.", "m/s"),
            Self::Dig => ("Paw penetration", "Deepest paw below the support, including swings.", "cm"),
            Self::Sink => ("Foot penetration", "Deepest ball of either foot below the support during travel.", "cm"),
            Self::Flight => ("Unsupported run", "Continuous travel with neither foot within 5 cm of the support.", "s"),
            Self::Snap => (
                "Pose change",
                "Root mean square velocity change across limb, head and torso endpoints relative to the moving root, in body heights per second.",
                "h/s",
            ),
            Self::Pole => (
                "End-on floor",
                "Absolute alignment of the moving floor normal with the viewing direction. Roll loses meaning near one.",
                "cos",
            ),
            Self::Drive => (
                "Chase acceleration",
                "Planar acceleration of a self-propelled body in its parent's coordinates.",
                "m/s²",
            ),
            Self::Floor => {
                ("Support acceleration", "Acceleration of the keyed floor height in its parent's coordinates.", "m/s²")
            }
            Self::Roll => ("Apparent tilt", "Projected floor normal relative to the top of the frame.", "°"),
        }
    }
}

#[derive(Debug, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub(crate) struct Test {
    pub shot: usize,
    pub who: String,
    pub check: Check,
}

#[derive(Clone, Default)]
pub(crate) struct Trace(pub(crate) BTreeMap<usize, f32>);

impl Trace {
    pub(crate) fn peak(&self) -> (usize, f32) {
        self.0.iter().fold((0, -1.0), |prev, (&i, &v)| if v > prev.1 { (i, v) } else { prev })
    }

    pub(crate) fn flags(&self, limit: f32) -> usize {
        self.0.values().filter(|v| **v > limit).count()
    }

    fn excess(&self, limit: f32) -> f32 {
        self.0.values().map(|v| (v - limit).max(0.0)).sum()
    }

    fn describe(&self, limit: f32) -> Value {
        let (frame, peak) = self.peak();
        json!({"frame":frame,"peak":peak,"samples":self.0.len(),"flags":self.flags(limit),
            "flagged":self.0.iter().filter_map(|(&i,&v)|(v>limit).then_some(i)).collect::<Vec<_>>(),
            "values":self.0})
    }
}

#[derive(Clone, Default)]
pub(crate) struct Evidence(pub(crate) BTreeMap<Test, Trace>, pub(crate) Vec<block_in_motion::Impact>, support::Report);

impl Evidence {
    /// A load can be the point of the scene. It must never count as a fault to minimise.
    pub(crate) fn support(&self, scene: &Scene, after: &Self) -> Value {
        json!({
            "basis":"Estimated support from posed contacts and body proportions. For review only. Shares include any load borne by the person.",
            "before":self.2.describe(scene), "after":after.2.describe(scene)
        })
    }

    pub(crate) fn interactions(&self) -> Vec<Value> {
        self.1.iter().map(crate::impacts::record).collect()
    }

    /// A slide is an interval. Hold it throughout and give the other body time to separate.
    pub(crate) fn contacts(&self, id: &str) -> impl Iterator<Item = (f32, f32)> {
        self.1.iter().filter(move |hit| hit.what == id || hit.with == id).map(|hit| (hit.start, hit.end))
    }

    pub(crate) fn sample(&mut self, shot: usize, who: &str, check: Check, frame: usize, value: f32) {
        let trace = self.0.entry(Test { shot, who: who.to_owned(), check }).or_default();
        let worst = trace.0.entry(frame).or_default();
        if !value.is_finite() || !worst.is_finite() {
            *worst = f32::INFINITY;
        } else {
            *worst = worst.max(value);
        }
    }

    pub(crate) fn concerns(&self) -> impl Iterator<Item = &Test> {
        self.0.iter().filter(|(key, trace)| trace.peak().1 > key.check.limit()).map(|(k, _)| k)
    }

    /// Never profit from dropping measurements. Compare each subject and each shot separately.
    pub(crate) fn improves(&self, old: &Self) -> Result<(), String> {
        if self.1 != old.1 {
            return Err("the simulated contacts of the cast or a self-propelled body changed".into());
        }
        let mut better = false;
        if self.0.len() != old.0.len() {
            return Err("the set of measurements changed".into());
        }
        for (key, prior) in &old.0 {
            let Some(next) = self.0.get(key) else { return Err(format!("lost a check for {}", key.who)) };
            let limit = key.check.limit();
            if !prior.0.keys().eq(next.0.keys()) {
                return Err(format!("the sampled frames changed for {}", key.who));
            }
            let (a, b) = (prior.flags(limit), next.flags(limit));
            let (from, to) = (prior.peak().1, next.peak().1);
            if b > a || to > from.max(limit) + 0.001 || next.excess(limit) > prior.excess(limit) + 0.001 {
                return Err(format!(
                    "{} {:?} would worsen, {a} to {b} flagged frames, peak {from:.3} to {to:.3}",
                    key.who, key.check
                ));
            }
            better |= b < a || (from > limit && to < from * 0.95);
        }
        if better { Ok(()) } else { Err("no material reduction".into()) }
    }

    pub(crate) fn report(&self, scene: &Scene, after: &Self) -> Vec<Value> {
        let keys = self.0.keys().chain(after.0.keys()).collect::<std::collections::BTreeSet<_>>();
        keys.into_iter()
            .map(|key| {
                let describe = |e: &Self| e.0.get(key).cloned().unwrap_or_default().describe(key.check.limit());
                let (name, explanation, unit) = key.check.labels();
                let shot = &scene.shots[key.shot].id;
                let limit = key.check.limit();
                json!({"who":key.who,"name":name,"shot":shot,"detail":format!("{shot} · {explanation}"),"unit":unit,
                "threshold":limit,"before":describe(self),"after":describe(after)})
            })
            .collect()
    }
}

/// Only authored locomotion and carrier tracks. Keep ballistic and impact-driven objects out.
pub(crate) fn channel(scene: &Scene, prop: &Prop) -> Option<Check> {
    if prop.body.is_some() || prop.moves.len() < 5 {
        return None;
    }
    if prop.moved_by.as_deref() == Some("its own legs") && prop.moves.iter().all(|k| k.at.is_some()) {
        Some(Check::Drive)
    } else if scene.cast.iter().any(|p| p.on.as_ref() == Some(&prop.id))
        && prop.moves.iter().all(|k| k.lift.is_some() && k.at.is_none())
    {
        Some(Check::Floor)
    } else {
        None
    }
}

pub(crate) fn inspect(scene: &Scene) -> Result<Evidence, Fault> {
    let stage = Stage::new(scene);
    measure(&stage, false)
}

pub(crate) fn measure(stage: &Stage<'_>, full: bool) -> Result<Evidence, Fault> {
    let scene = stage.scene();
    let participant = |id: &str| {
        scene.cast.iter().any(|p| p.id == id)
            || scene.props.iter().any(|p| p.id == id && p.moved_by.as_deref() == Some("its own legs"))
    };
    let interactions =
        stage.impacts().into_iter().filter(|hit| participant(&hit.with) || participant(&hit.what)).collect();
    let mut findings = Evidence(BTreeMap::new(), interactions, support::Report::new(scene));
    let paths = scene.props.iter().filter_map(|prop| Some((prop, channel(scene, prop)?))).collect::<Vec<_>>();
    let mut frame = 0;
    for (shot_index, shot) in scene.shots.iter().enumerate() {
        let mut bodies = bodies::Bodies::default();
        let mut previous: BTreeMap<_, (usize, usize, [f32; 2])> = BTreeMap::new();
        let mut history: BTreeMap<_, Vec<[f32; 2]>> = BTreeMap::new();
        let fps = f32::from(scene.fps);
        for time in film::times(scene, shot).map(|t| shot.from + t) {
            let moment = stage.filmed(shot, time);
            let camera = film::camera(stage, shot, time)?;
            findings.2.sample(stage, &moment, shot_index, frame, time);
            if full {
                bodies.sample(&mut findings, stage, &moment, (shot_index, frame), time);
            }
            let prop_at = |id: &str| moment.props.iter().find(|p| p.id == id);
            for foot in stage.footfalls(&moment, time) {
                let key = (foot.who.clone(), foot.side);
                findings.sample(shot_index, &foot.who, Check::Plant, frame, foot.gap.abs() * 100.0);
                if let Some((last, step, at)) = previous.insert(key, (frame, foot.step, foot.at))
                    && last + 1 == frame
                    && step == foot.step
                {
                    let speed = (at[0] - foot.at[0]).hypot(at[1] - foot.at[1]) * fps;
                    findings.sample(shot_index, &foot.who, Check::Slip, frame, speed);
                }
            }
            for gap in stage.hand_contacts(&moment, time) {
                let name = format!("{} · {:?} → {} {}", gap.who, gap.hand, gap.what, gap.kind);
                findings.sample(shot_index, &name, Check::Contact, frame, gap.gap * 100.0);
            }
            for actor in &scene.cast {
                let Some(surface) = actor.on.as_deref().and_then(prop_at) else { continue };
                let up = surface.axes[2];
                if full && up.z < 0.9999 {
                    findings.sample(shot_index, &actor.id, Check::Pole, frame, up.dot(camera.ahead).abs());
                }
                if up.z < 0.9999 && up.dot(camera.ahead).abs() < 0.95 {
                    let degrees = up.dot(camera.right).abs().atan2(up.dot(camera.up)).to_degrees();
                    findings.sample(shot_index, &actor.id, Check::Roll, frame, degrees);
                }
            }
            for &(prop, check) in &paths {
                let Some(body) = prop_at(&prop.id) else { continue };
                let foot = body.centre - body.axes[2] * (body.size.z * 0.5);
                let at = prop.on.as_deref().and_then(prop_at).map_or(foot, |parent| {
                    let local = parent.local(foot);
                    local.with_z(local.z + parent.size.z * 0.5)
                });
                let path = history.entry(&prop.id).or_default();
                path.push(if check == Check::Floor { [at.z, 0.0] } else { [at.x, at.y] });
                if let [.., a, b, c] = path.as_slice() {
                    let [x, y] = [0, 1].map(|i| (c[i] - b[i]) - (b[i] - a[i]));
                    findings.sample(shot_index, &prop.id, check, frame - 1, x.hypot(y) * fps * fps);
                }
            }
            frame += 1;
        }
    }
    if findings.0.values().flat_map(|t| t.0.values()).any(|v| !v.is_finite()) {
        return Err("non-finite movement".into());
    }
    Ok(findings)
}

#[cfg(test)]
mod tests {
    use block_in_motion::{Impact, Kind};
    use block_in_schema::Material;

    use super::{Check, Evidence};

    #[test]
    fn a_smoother_run_cannot_buy_an_extra_slide_or_lose_a_contact() {
        let mut original = Evidence::default();
        original.sample(0, "runner", Check::Drive, 38, 61.0);
        let mut smoother = Evidence::default();
        smoother.sample(0, "runner", Check::Drive, 38, 34.0);
        smoother.improves(&original).unwrap();
        let slide = Impact {
            kind: Kind::Slide,
            start: 1.53,
            end: 1.78,
            what: "door".into(),
            with: "runner".into(),
            material: Material::Wood,
            on: None,
            at: [0.0, 0.0, 1.0].into(),
            speed: 2.0,
            mass: 24.0,
            impulse: 0.0,
            cause: Some("burst".into()),
            speeds: vec![],
        };
        smoother.1.push(slide.clone());
        smoother.improves(&original).unwrap_err();
        original.1.push(slide);
        smoother.improves(&original).unwrap();
        smoother.1[0].end += 0.2;
        smoother.improves(&original).unwrap_err();
        smoother.1.clear();
        smoother.improves(&original).unwrap_err();
    }
}
