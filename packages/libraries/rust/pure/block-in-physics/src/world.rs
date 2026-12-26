//! The solver's world, as the caller describes it.

use glam::Vec3;
use rapier3d::prelude::{
    ColliderBuilder, Group, ImpulseJointHandle, InteractionGroups, InteractionTestMode, PhysicsWorld,
    PrismaticJointBuilder, RevoluteJointBuilder, RigidBody, RigidBodyBuilder, RigidBodyHandle, RigidBodyType,
    SphericalJointBuilder,
};

use crate::convert::{into, pose};
use crate::form::shape;
use crate::own::unlike;
use crate::{Driven, Link, Loose, Place, World};

/// Seconds of one step.
/// The share by which two equal things differ in how well they hold on.
const UNLIKE: f32 = 0.3;
pub(crate) const STEP: f32 = 1.0 / 240.0;
/// How well the ground, the walls and people hold on to what slides over them, and how much bounces off them.
const GRIP: f32 = 0.55;
/// Metres in a second at which two things that start inside each other come apart. Faster looks like a blast.
const APART: f32 = 0.6;
/// The air slows a spin, and a swing.
pub(crate) const SPIN: f32 = 0.25;
const AIR: f32 = 0.04;

/// Who a shape belongs to.
#[derive(Debug, Clone)]
pub(crate) struct Owner {
    pub name: String,
    pub loose: Option<usize>,
    pub driven: Option<usize>,
}

/// Something that is driven, and the height that its shape has now.
pub(crate) struct Rider {
    pub handle: RigidBodyHandle,
    pub what: Driven,
    pub tall: f32,
}

pub(crate) struct Built {
    pub world: PhysicsWorld,
    /// By the number that each shape carries.
    pub owners: Vec<Owner>,
    pub riders: Vec<Rider>,
    pub loose: Vec<(RigidBodyHandle, Option<ImpulseJointHandle>)>,
}

/// People and carts are one group, and everything else the other. What somebody lets go of falls past them.
pub(crate) const fn groups(meets_people: bool) -> InteractionGroups {
    let filter = if meets_people { Group::ALL } else { Group::GROUP_2 };
    InteractionGroups::new(Group::GROUP_2, filter, InteractionTestMode::And)
}

pub(crate) fn built(scene: &impl World, loose: &[Loose]) -> Built {
    let mut world = PhysicsWorld::new();
    world.integration_parameters.dt = STEP;
    world.integration_parameters.normalized_max_corrective_velocity = APART;
    let mut built = Built { world, owners: Vec::new(), riders: Vec::new(), loose: Vec::new() };
    if let Some(height) = scene.ground() {
        let slab = ColliderBuilder::cuboid(500.0, 500.0, 5.0).translation(into(Vec3::Z * (height - 5.0)));
        built.fixed("ground", slab);
    }
    for still in scene.still() {
        let at = pose(still.piece.place);
        let own = shape(still.piece.form, still.piece.size);
        let own = own.clone().position(at * own.position);
        built.fixed(&still.name, own);
    }
    let places = scene.places(0.0);
    for (what, (place, tall)) in scene.driven().into_iter().zip(places) {
        built.driven(what, place, tall);
    }
    for (index, one) in loose.iter().enumerate() {
        built.loose(index, one);
    }
    built
}

impl Built {
    fn owned(&mut self, name: &str, loose: Option<usize>, driven: Option<usize>) -> u128 {
        self.owners.push(Owner { name: name.to_owned(), loose, driven });
        // A list is never longer than this number can say.
        u128::try_from(self.owners.len() - 1).unwrap_or(u128::MAX)
    }

    fn fixed(&mut self, name: &str, shape: ColliderBuilder) {
        let owner = self.owned(name, None, None);
        let shape = shape.friction(GRIP).collision_groups(groups(true)).user_data(owner);
        self.world.insert_collider(shape, None);
    }

    fn driven(&mut self, what: Driven, place: Place, tall: f32) {
        let index = self.riders.len();
        let owner = self.owned(&what.name, None, Some(index));
        let people = InteractionGroups::new(Group::GROUP_1, Group::ALL, InteractionTestMode::And);
        let body = RigidBodyBuilder::kinematic_position_based().pose(pose(place));
        let handle = self.world.insert_body(body);
        let shape = shape(what.form, what.size.with_z(tall)).friction(GRIP).collision_groups(people).user_data(owner);
        self.world.insert_collider(shape, Some(handle));
        self.riders.push(Rider { handle, what, tall });
    }

    fn loose(&mut self, index: usize, one: &Loose) {
        let Some(first) = one.pieces.first() else { return };
        let origin = first.place;
        // It does not sleep: gravity that turns would not wake it.
        let body = RigidBodyBuilder::new(resting(one))
            .pose(pose(origin))
            .ccd_enabled(true)
            .linear_damping(AIR)
            .angular_damping(SPIN)
            .can_sleep(false);
        let handle = self.world.insert_body(body);
        let volume = |size: Vec3| size.x * size.y * size.z;
        let whole: f32 = one.pieces.iter().map(|piece| volume(piece.size)).sum();
        let back = origin.turn.inverse();
        for piece in &one.pieces {
            let owner = self.owned(&one.name, Some(index), None);
            let own = shape(piece.form, piece.size);
            let there = Place { centre: back * (piece.place.centre - origin.centre), turn: back * piece.place.turn };
            let own = own
                .clone()
                .position(pose(there) * own.position)
                .mass((one.mass * volume(piece.size) / whole.max(1e-9)).max(1e-4))
                .friction(one.grip * unlike(&one.name).x.mul_add(UNLIKE, 1.0))
                .restitution(one.bounce)
                .collision_groups(groups(true))
                .user_data(owner);
            self.world.insert_collider(own, Some(handle));
        }
        let joint = one.link.map(|link| self.linked(handle, origin, link));
        self.loose.push((handle, joint));
    }

    /// The fixed end of a joint starts right where the thing is, so a place or a way is the same seen from both ends.
    fn linked(&mut self, handle: RigidBodyHandle, origin: Place, link: Link) -> ImpulseJointHandle {
        let world = self.world.insert_body(RigidBodyBuilder::fixed().pose(pose(origin)));
        let back = origin.turn.inverse();
        let own = |at: Vec3| into(back * (at - origin.centre));
        match link {
            Link::Hang { hook, .. } => {
                let joint = SphericalJointBuilder::new().local_anchor1(own(hook)).local_anchor2(own(hook));
                self.world.insert_impulse_joint(world, handle, joint)
            }
            Link::Rail { along } => {
                let joint = PrismaticJointBuilder::new(into(back * along.normalize_or(Vec3::Z)));
                self.world.insert_impulse_joint(world, handle, joint)
            }
            Link::Hinge { edge, axis } => {
                let joint = RevoluteJointBuilder::new(into(back * axis.normalize_or(Vec3::Z)))
                    .local_anchor1(own(edge))
                    .local_anchor2(own(edge));
                self.world.insert_impulse_joint(world, handle, joint)
            }
        }
    }
}

/// How it starts.
pub(crate) fn resting(one: &Loose) -> RigidBodyType {
    if one.freed.as_ref().is_some_and(|(time, _)| *time > 0.0) { RigidBodyType::Fixed } else { RigidBodyType::Dynamic }
}

/// How somebody carries it.
pub(crate) fn hold(body: &mut RigidBody, meets_people: bool, colliders: &mut rapier3d::prelude::ColliderSet) {
    for collider in body.colliders() {
        if let Some(collider) = colliders.get_mut(*collider) {
            collider.set_collision_groups(groups(meets_people));
        }
    }
}
