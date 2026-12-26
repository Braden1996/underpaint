//! Things with a weight of their own: what the solver is told about a scene, and where they are because of it.

mod heap;
mod set;
mod soft;

use std::collections::BTreeMap;
use std::sync::Arc;

use block_in_physics::{Past, Place, run};
use block_in_schema::{Prop, Scene};
use glam::{Quat, Vec3};

use crate::joint::bearing_of;
use crate::solid::{Solid, resting};
use crate::stage::Stage;
use crate::time::smooth;

pub(crate) use set::pull;

/// Everything that physics has to say about one scene.
#[derive(Debug, Clone, Default)]
pub(crate) struct Falls {
    /// The place of each thing in what follows.
    index: BTreeMap<String, usize>,
    pub past: Past,
    /// How soft each of them is, at every moment that is written down.
    soft: Vec<Vec<f32>>,
}

impl Falls {
    /// Runs the scene, if anything in it has a weight.
    pub(crate) fn of(stage: &Stage<'_>) -> Option<Arc<Self>> {
        let props: Vec<&Prop> = stage.scene.props.iter().filter(|prop| falls(stage.scene, prop)).collect();
        if props.is_empty() {
            return None;
        }
        let index = props.iter().enumerate().map(|(index, prop)| (prop.id.clone(), index)).collect();
        let past = run(&set::Set::new(stage, &props), stage.end());
        let soft = props.iter().enumerate().map(|(index, prop)| soft::softness(&past, index, prop)).collect();
        Some(Arc::new(Self { index, past, soft }))
    }

    pub(crate) fn name(&self, index: usize) -> Option<&str> {
        self.index.iter().find(|(_, one)| **one == index).map(|(name, _)| name.as_str())
    }

    pub(crate) fn number(&self, name: &str) -> Option<usize> {
        self.index.get(name).copied()
    }

    /// How soft a thing is in the guide film, from 0 to 1.
    pub(crate) fn soft(&self, name: &str, time: f32) -> f32 {
        self.number(name).and_then(|index| self.soft.get(index)).map_or(0.0, |all| soft::at(all, time))
    }

    /// How far a thing has gone to pieces, from 0 to 1.
    pub(crate) fn broken(&self, name: &str, time: f32) -> f32 {
        let since = self.number(name).and_then(|index| *self.past.broken.get(index)?);
        since.map_or(0.0, |since| smooth((time - since) / heap::FALLS))
    }

    /// Where a thing is.
    pub(crate) fn solid(&self, scene: &Scene, prop: &Prop, time: f32) -> Option<Solid> {
        let Place { centre, turn } = self.past.at(self.number(&prop.id)?, time)?.place;
        let axes = [turn * Vec3::X, turn * Vec3::Y, turn * Vec3::Z];
        let flat = axes[1].truncate();
        let facing = if flat.length() > 0.1 { bearing_of(flat) } else { prop.facing };
        let solid = Solid { centre, facing, axes, ..resting(prop) };
        let broken = self.broken(&prop.id, time);
        Some(if broken > 0.0 { heap::heap(solid, pull(scene, time).0, broken) } else { solid })
    }
}

/// Whether physics moves this prop. What somebody wears goes with them.
pub(crate) fn falls(scene: &Scene, prop: &Prop) -> bool {
    prop.body.is_some() && !scene.cast.iter().any(|person| Some(&person.id) == prop.on.as_ref())
}

/// The prop with a weight that this one is a part of.
pub fn whole<'a>(scene: &'a Scene, prop: &'a Prop) -> Option<&'a Prop> {
    let on = |prop: &Prop| scene.props.iter().find(|one| Some(&one.id) == prop.on.as_ref());
    let mut below = std::iter::successors(Some(prop), |one| on(one)).take(scene.props.len());
    below.find(|one| falls(scene, one))
}

pub(crate) fn placed(solid: &Solid) -> Place {
    let turn = Quat::from_mat3(&glam::Mat3::from_cols(solid.axes[0], solid.axes[1], solid.axes[2]));
    Place { centre: solid.centre, turn }
}

#[cfg(test)]
mod tests;
