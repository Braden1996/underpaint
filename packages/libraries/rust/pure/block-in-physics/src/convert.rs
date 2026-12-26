//! Between the numbers of this workspace and those of the solver, which has a glam of its own.

use glam::{Quat, Vec3};
use rapier3d::glamx;
use rapier3d::math::Pose;

use crate::Place;

pub(crate) const fn into(at: Vec3) -> glamx::Vec3 {
    glamx::Vec3::new(at.x, at.y, at.z)
}

pub(crate) const fn out(at: glamx::Vec3) -> Vec3 {
    Vec3::new(at.x, at.y, at.z)
}

pub(crate) fn turned(turn: Quat) -> glamx::Quat {
    glamx::Quat::from_xyzw(turn.x, turn.y, turn.z, turn.w)
}

pub(crate) fn pose(place: Place) -> Pose {
    Pose::from_parts(into(place.centre), turned(place.turn))
}

pub(crate) const fn place(pose: &Pose) -> Place {
    let turn = pose.rotation;
    Place { centre: out(pose.translation), turn: Quat::from_xyzw(turn.x, turn.y, turn.z, turn.w) }
}
