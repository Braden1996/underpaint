//! What is left of something that broke. The guide shows a low heap where the pieces lie, and the words say what they are.

use glam::{Mat3, Quat, Vec3};

use super::placed;
use crate::solid::Solid;

/// Seconds in which it goes to pieces.
pub(super) const FALLS: f32 = 0.18;
/// How wide, how deep and how high the heap is, for each metre of the longest side of the thing.
const HEAP: Vec3 = Vec3::new(1.25, 1.05, 0.16);

/// The thing on its way to a heap on what it fell on.
pub(super) fn heap(mut solid: Solid, pull: Vec3, share: f32) -> Solid {
    let down = pull.normalize_or(Vec3::NEG_Z);
    let size = HEAP * solid.size.max_element();
    // The heap lies where the lowest place of the thing was.
    let low: f32 =
        solid.axes.iter().zip(solid.size.to_array()).map(|(axis, long)| axis.dot(down).abs() * long / 2.0).sum();
    let centre = solid.centre + down * (low - size.z / 2.0);
    let ahead = solid.axes[1].reject_from_normalized(down).normalize_or(down.any_orthonormal_vector());
    let right = ahead.cross(-down);
    let flat = Quat::from_mat3(&Mat3::from_cols(right, ahead, -down));
    let own = placed(&solid).turn;
    let near = if own.dot(flat) < 0.0 { -flat } else { flat };
    let turn = Quat::from_vec4(glam::Vec4::from(own).lerp(glam::Vec4::from(near), share)).normalize();
    solid.axes = [turn * Vec3::X, turn * Vec3::Y, turn * Vec3::Z];
    solid.centre = solid.centre.lerp(centre, share);
    solid.size = solid.size.lerp(size, share);
    solid
}
