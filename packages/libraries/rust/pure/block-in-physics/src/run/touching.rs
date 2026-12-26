//! What a loose thing touches now.

use glam::Vec3;
use rapier3d::prelude::{ColliderHandle, RigidBodyHandle};

use crate::convert::out;
use crate::world::Built;

/// The strongest of the contacts of one thing.
#[derive(Debug, Clone, Copy)]
pub(super) struct Contact {
    /// The place of the other one in the list of owners.
    pub owner: usize,
    pub at: Vec3,
    /// Metres in a second that it goes along the other one, and how fast it turns.
    pub along: f32,
    pub spin: f32,
}

/// Metres in a second that something driven can go past a thing before that counts as a jump.
const JOLT: f32 = 4.0;

pub(super) fn strongest(built: &Built, handle: RigidBodyHandle) -> Option<Contact> {
    let world = &built.world;
    let own = world.bodies.get(handle)?;
    let mut most: Option<(f32, ColliderHandle, Vec3, Vec3)> = None;
    for part in own.colliders() {
        for pair in world.narrow_phase.contact_pairs_with(*part) {
            let push = pair.total_impulse_magnitude();
            if push <= 0.0 || most.is_some_and(|(most, ..)| most >= push) {
                continue;
            }
            let other = if pair.collider1 == *part { pair.collider2 } else { pair.collider1 };
            let first = world.colliders.get(pair.collider1)?;
            let deepest = pair.find_deepest_contact();
            let at = deepest.map_or_else(|| own.translation(), |(_, point)| *first.position() * point.local_p1);
            let normal = pair.manifolds().first().map_or(Vec3::ZERO, |manifold| out(manifold.data.normal));
            most = Some((push, other, out(at), normal));
        }
    }
    let (_, other, at, normal) = most?;
    let other = world.colliders.get(other)?;
    let theirs = other.parent().and_then(|parent| world.bodies.get(parent)).filter(|body| !body.is_fixed()).map_or(
        Vec3::ZERO,
        |body| {
            // What the scene drives may change its pose from one step to the next. That is no speed at which anything
            // slides along it.
            let speed = out(body.linvel());
            if body.is_kinematic() { speed.clamp_length_max(out(own.linvel()).length() + JOLT) } else { speed }
        },
    );
    let owner = usize::try_from(other.user_data).ok().filter(|owner| *owner < built.owners.len())?;
    Some(Contact {
        owner,
        at,
        along: (out(own.linvel()) - theirs).reject_from(normal.try_normalize().unwrap_or(Vec3::Z)).length(),
        spin: out(own.angvel()).length(),
    })
}
