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

pub(super) fn strongest(built: &Built, handle: RigidBodyHandle) -> Option<Contact> {
    let world = &built.world;
    let body = world.bodies.get(handle)?;
    let mut most: Option<(f32, ColliderHandle, Vec3, Vec3)> = None;
    for own in body.colliders() {
        for pair in world.narrow_phase.contact_pairs_with(*own) {
            let push = pair.total_impulse_magnitude();
            if push <= 0.0 || most.is_some_and(|(most, ..)| most >= push) {
                continue;
            }
            let other = if pair.collider1 == *own { pair.collider2 } else { pair.collider1 };
            let first = world.colliders.get(pair.collider1)?;
            let deepest = pair.find_deepest_contact();
            let at = deepest.map_or_else(|| body.translation(), |(_, point)| *first.position() * point.local_p1);
            let normal = pair.manifolds().first().map_or(Vec3::ZERO, |manifold| out(manifold.data.normal));
            most = Some((push, other, out(at), normal));
        }
    }
    let (_, other, at, normal) = most?;
    let other = world.colliders.get(other)?;
    let theirs = other
        .parent()
        .and_then(|parent| world.bodies.get(parent))
        .filter(|body| !body.is_fixed())
        .map_or(Vec3::ZERO, |body| out(body.linvel()));
    let owner = usize::try_from(other.user_data).ok().filter(|owner| *owner < built.owners.len())?;
    Some(Contact {
        owner,
        at,
        along: (out(body.linvel()) - theirs).reject_from(normal.try_normalize().unwrap_or(Vec3::Z)).length(),
        spin: out(body.angvel()).length(),
    })
}
