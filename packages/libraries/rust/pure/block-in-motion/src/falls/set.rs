//! A scene, as the solver sees it.

use block_in_physics::{Driven, Form, Gravity, Link, Loose, Piece, Place, Push, Still, World};
use block_in_schema::{Action, Body, Cause, Hand, Joint, Material, Prop, Scene, Shape};
use glam::{Quat, Vec3};

use super::{placed, whole};
use crate::solid::Solid;
use crate::stage::Stage;
use crate::time::{lerp, smooth};

/// Metres in a second in each second.
const EARTH: f32 = 9.81;
/// A thing smaller than this in every way is only a handle for others.
const HANDLE: f32 = 0.05;
/// The breadth of a body that runs into things, for each metre of its height.
const BREADTH: f32 = 0.24;
/// The share of its size that is really there. Furniture is mostly air.
const FULL: f32 = 0.3;

pub(super) struct Set<'a, 'b> {
    stage: &'b Stage<'a>,
    loose: &'b [&'a Prop],
    /// What moves by itself, or with somebody who opens it.
    moving: Vec<&'a Prop>,
}

/// Which way things fall at one second, in metres in a second in each second, and the cause that turned it last.
pub(crate) fn pull(scene: &Scene, time: f32) -> (Vec3, Option<&Cause>) {
    let mut turns: Vec<&Cause> = scene.causes.iter().filter(|one| one.gravity.is_some() && one.at <= time).collect();
    turns.sort_by(|a, b| a.at.total_cmp(&b.at));
    let start = (Vec3::NEG_Z, None);
    let (down, cause) = turns.into_iter().fold(start, |(before, last), cause| {
        let Some(new) = cause.gravity else { return (before, last) };
        let share = if new.over > 0.0 { smooth((time - cause.at) / new.over) } else { 1.0 };
        (turned(before, Vec3::from(new.down), share), Some(cause))
    });
    (down * EARTH, cause)
}

/// A way that turns into another one, and does not pass through the middle.
fn turned(from: Vec3, to: Vec3, share: f32) -> Vec3 {
    let (Some(one), Some(other)) = (from.try_normalize(), to.try_normalize()) else { return from.lerp(to, share) };
    let angle = libm::acosf(one.dot(other).clamp(-1.0, 1.0));
    let axis = one.cross(other).try_normalize().unwrap_or_else(|| one.any_orthonormal_vector());
    Quat::from_axis_angle(axis, angle * share) * one * lerp(from.length(), to.length(), share)
}

const fn form(shape: Shape) -> Form {
    match shape {
        Shape::Block => Form::Block,
        // Nothing falls through the hole of a ring that matters on a stage.
        Shape::Cylinder | Shape::Ring => Form::Cylinder,
        Shape::Ball => Form::Ball,
        Shape::Cone => Form::Cone,
        Shape::Roof => Form::Roof,
    }
}

fn piece(solid: &Solid) -> Piece {
    Piece { place: placed(solid), size: solid.size, form: form(solid.shape) }
}

/// Kilograms in a cubic metre.
const fn dense(material: Material) -> f32 {
    match material {
        Material::Metal => 7800.0,
        Material::Stone | Material::Cobbles => 2500.0,
        Material::Brick | Material::Tiles | Material::Earth | Material::Sand => 1800.0,
        Material::Plaster => 1200.0,
        Material::Water => 1000.0,
        Material::Wood => 650.0,
        Material::Snow | Material::Grass => 400.0,
        Material::Cloth => 250.0,
        Material::Leaves => 80.0,
    }
}

/// Kilograms of a thing and all that is on it.
pub(super) fn weight(prop: &Prop, body: &Body, pieces: &[(&Prop, Solid)]) -> f32 {
    let own = |(prop, solid): &(&Prop, Solid)| {
        let [x, y, z] = solid.size.to_array();
        dense(prop.material) * x * y * z * FULL
    };
    let all: f32 = pieces.iter().filter(|(one, _)| one.id != prop.id || body.weight.is_none()).map(own).sum();
    body.weight.unwrap_or(all).max(0.02)
}

impl<'a, 'b> Set<'a, 'b> {
    pub(super) fn new(stage: &'b Stage<'a>, loose: &'b [&'a Prop]) -> Self {
        let scene = stage.scene;
        let moving =
            scene.props.iter().filter(|prop| solid(prop) && !worn(scene, prop) && whole(scene, prop).is_none());
        let moving = moving.filter(|prop| goes(scene, prop) && !limb(scene, prop)).collect();
        Self { stage, loose, moving }
    }

    fn pieces(&self, prop: &'a Prop) -> Vec<(&'a Prop, Solid)> {
        let scene = self.stage.scene;
        let own = std::iter::once(prop);
        let parts = scene.props.iter().filter(|one| {
            one.id != prop.id && whole(scene, one).is_some_and(|whole| whole.id == prop.id) && solid(one)
        });
        own.chain(parts).map(|one| (one, self.stage.unheld(one, 0.0, &[]))).collect()
    }

    fn body(&self, prop: &'a Prop) -> Option<Loose> {
        let (scene, body) = (self.stage.scene, prop.body.as_ref()?);
        let pieces = self.pieces(prop);
        let first = &pieces.first()?.1;
        let link = body.joint.map(|joint| link(joint, first));
        let freed = body.until.as_ref().map(|until| {
            let at = scene.causes.iter().find(|cause| cause.id == *until).map_or(f32::INFINITY, |cause| cause.at);
            (at, until.clone())
        });
        let pushes = scene.causes.iter().filter(|cause| cause.of.as_ref() == Some(&prop.id));
        let pushes = pushes
            .filter_map(|cause| Some(Push { time: cause.at, speed: Vec3::from(cause.push?), cause: cause.id.clone() }));
        let mut pushes: Vec<Push> = pushes.collect();
        pushes.sort_by(|a, b| a.time.total_cmp(&b.time));
        let keeps = self.stage.keeps.iter().filter(|keep| keep.prop == prop.id);
        let mut carried: Vec<(f32, f32, String)> =
            keeps.map(|keep| (keep.start, keep.end, scene.cast[keep.person].id.clone())).collect();
        carried.sort_by(|a, b| a.0.total_cmp(&b.0));
        Some(Loose {
            name: prop.id.clone(),
            mass: weight(prop, body, &pieces),
            pieces: pieces.iter().map(|(_, solid)| piece(solid)).collect(),
            bounce: body.bounce,
            grip: body.grip,
            link,
            freed,
            pushes,
            breaks: body.breaks,
            carried,
        })
    }
}

fn link(joint: Joint, solid: &Solid) -> Link {
    match joint {
        Joint::Hang { long, holds } => {
            let hook = solid.centre + solid.axes[2] * solid.size.z.mul_add(0.5, long);
            Link::Hang { hook, holds }
        }
        Joint::Rail { along } => Link::Rail { along: Vec3::from(along) },
        Joint::Hinge { side } => {
            let edge = if side == Hand::Left { -0.5 } else { 0.5 } * solid.size.x;
            Link::Hinge { edge: solid.centre + solid.axes[0] * edge, axis: solid.axes[2] }
        }
    }
}

fn solid(prop: &Prop) -> bool {
    prop.size.iter().any(|side| *side > HANDLE)
}

/// Whether somebody wears it or has it in the hand at some time. Then it is part of them, and not in the way.
fn worn(scene: &Scene, prop: &Prop) -> bool {
    let mut chain = chain(scene, prop);
    let person = |name: &Option<String>| scene.cast.iter().any(|person| Some(&person.id) == name.as_ref());
    chain.any(|one| {
        let held = |action: &Action| matches!(action, Action::Hold { prop, .. } if *prop == one.id);
        person(&one.on) || scene.cast.iter().flat_map(|person| &person.actions).any(held)
    })
}

fn chain<'a>(scene: &'a Scene, prop: &'a Prop) -> impl Iterator<Item = &'a Prop> {
    let on = |prop: &Prop| scene.props.iter().find(|one| Some(&one.id) == prop.on.as_ref());
    std::iter::successors(Some(prop), move |one| on(one)).take(scene.props.len())
}

/// Whether it is a leg, a tail or a wheel of something that goes: it swings by keys of its own. The trunk does the pushing, as
/// a shin at a gallop would throw a table through the roof.
fn limb(scene: &Scene, prop: &Prop) -> bool {
    let carrier = chain(scene, prop).skip(1).find(|one| solid(one));
    carrier.is_some_and(|carrier| goes(scene, carrier))
}

/// Whether it goes anywhere by its keys, or somebody opens it.
fn goes(scene: &Scene, prop: &Prop) -> bool {
    chain(scene, prop).any(|one| {
        let keyed = one.moves.iter().any(|key| {
            key.at.is_some() || key.lift.is_some() || key.facing.is_some() || key.tilt.is_some() || key.size.is_some()
        });
        let opened = |action: &Action| matches!(action, Action::Open { prop, .. } if *prop == one.id);
        keyed || scene.cast.iter().flat_map(|person| &person.actions).any(opened)
    })
}

impl World for Set<'_, '_> {
    fn still(&self) -> Vec<Still> {
        let scene = self.stage.scene;
        let still = scene
            .props
            .iter()
            .filter(|prop| solid(prop) && !worn(scene, prop) && whole(scene, prop).is_none() && !goes(scene, prop));
        still.map(|prop| Still { name: prop.id.clone(), piece: piece(&self.stage.unheld(prop, 0.0, &[])) }).collect()
    }

    fn driven(&self) -> Vec<Driven> {
        let people = self.stage.scene.cast.iter().map(|person| {
            let wide = BREADTH * person.height * person.build.unwrap_or_default().wide;
            Driven { name: person.id.clone(), size: Vec3::new(wide, wide, person.height), form: Form::Capsule }
        });
        let things = self.moving.iter().map(|prop| Driven {
            name: prop.id.clone(),
            size: Vec3::from(prop.size),
            form: form(prop.shape),
        });
        people.chain(things).collect()
    }

    fn loose(&self) -> Vec<Loose> {
        self.loose.iter().filter_map(|prop| self.body(prop)).collect()
    }

    fn places(&self, time: f32) -> Vec<(Place, f32)> {
        let people = (0..self.stage.scene.cast.len()).map(|index| {
            let figure = self.stage.figure(index, time, [None; 2]);
            let (feet, crown) = (figure.marks.feet, figure.marks.crown);
            let up = (crown - feet).normalize_or(Vec3::Z);
            let place = Place { centre: feet.midpoint(crown), turn: Quat::from_rotation_arc(Vec3::Z, up) };
            (place, feet.distance(crown).max(0.4))
        });
        let things = self.moving.iter().map(|prop| {
            let solid = self.stage.unheld(prop, time, &[]);
            (placed(&solid), solid.size.z)
        });
        people.chain(things).collect()
    }

    fn carried(&self, loose: usize, time: f32) -> Option<Place> {
        let prop = self.loose.get(loose)?;
        let keep =
            self.stage.keeps.iter().find(|keep| keep.prop == prop.id && (keep.start..keep.end).contains(&time))?;
        let people: Vec<_> = (0..=keep.person).map(|index| self.stage.figure(index, time, [None; 2])).collect();
        Some(placed(&self.stage.solid(prop, time, &people)))
    }

    fn gravity(&self, time: f32) -> Gravity {
        let (pull, cause) = pull(self.stage.scene, time);
        Gravity { pull, cause: cause.map(|cause| cause.id.clone()) }
    }

    fn ground(&self) -> Option<f32> {
        Some(0.0)
    }
}
