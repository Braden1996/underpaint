//! Four linked legs for the quadrupeds built by the script's beast helper.
//! Only the jointed solids change. The trunk, its rider, physics and guide forms stay authored.

mod stride;
#[cfg(test)]
mod tests;

use block_in_schema::{Action, Scene, Shape};
use glam::{Quat, Vec2, Vec3};

use self::stride::{Target, Trail};
use crate::joint::bend;
use crate::ride::Base;
use crate::{Moment, Solid, Stage, bearing_of, smooth};

/// A measurement on the actual shin cylinder in the moving floor's coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct Paw {
    pub who: String,
    /// Back left, front left, back right, front right.
    pub leg: usize,
    /// Compare positions only during the same planted step of the same leg.
    pub step: i32,
    /// Centre of the distal end of the shin, in metres on the floor.
    pub at: [f32; 2],
    /// Signed clearance at the lowest point of the cylinder, including its rim.
    pub gap: f32,
    /// A scheduled contact, independent of whether the leg actually reaches.
    pub planted: bool,
}

#[derive(Debug, Clone, Copy)]
struct Leg {
    thigh: usize,
    shin: usize,
    mount: Vec2,
    upper: f32,
}

#[derive(Debug, Clone)]
pub(crate) struct Gait {
    root: usize,
    floor: Option<usize>,
    legs: [Leg; 4],
    tall: f32,
    trail: Trail,
}

fn handled(scene: &Scene, id: &str) -> bool {
    scene.cast.iter().flat_map(|person| &person.actions).any(|action| {
        matches!(action, Action::Hold { prop, .. } | Action::Give { prop, .. } | Action::Open { prop, .. } if prop == id)
    })
}

fn recognize(scene: &Scene, root: usize) -> Option<Gait> {
    let trunk = &scene.props[root];
    if trunk.moved_by.as_deref() != Some("its own legs")
        || trunk.body.is_some()
        || trunk.shape != Shape::Ball
        || trunk.size.iter().any(|&size| size < 0.005)
        || trunk.moves.iter().any(|key| key.size.is_some())
        || handled(scene, &trunk.id)
    {
        return None;
    }
    let find = |id: &str| scene.props.iter().position(|prop| prop.id == id);
    let floor = match &trunk.on {
        Some(id) => Some(find(id)?),
        None => None,
    };
    let leg = |name: &str| {
        let thigh = find(&format!("{}-leg-{name}", trunk.id))?;
        let upper = &scene.props[thigh];
        let shin = find(&format!("{}-shin", upper.id))?;
        let lower = &scene.props[shin];
        if upper.on.as_ref() != Some(&trunk.id)
            || lower.on.as_ref() != Some(&upper.id)
            || lower.lift < 0.005
            || lower.lift > upper.size[2]
            || Vec2::from(lower.at).length() > 1e-4
        {
            return None;
        }
        // Decline a custom chain carrying something else. Its dependent pose would go stale.
        for part in [upper, lower] {
            if part.body.is_some()
                || part.shape != Shape::Cylinder
                || part.size.iter().any(|&size| size < 0.005)
                || part.moves.iter().any(|key| key.at.is_some() || key.lift.is_some() || key.size.is_some())
                || scene.props.iter().any(|p| p.on.as_ref() == Some(&part.id) && p.id != lower.id)
                || scene.cast.iter().any(|p| p.on.as_ref() == Some(&part.id))
                || handled(scene, &part.id)
            {
                return None;
            }
        }
        Some(Leg { thigh, shin, mount: upper.at.into(), upper: lower.lift })
    };
    let legs = [leg("back-left")?, leg("front-left")?, leg("back-right")?, leg("front-right")?];
    let tall = trunk.size[2] / 0.42;
    (tall > 0.05).then(|| Gait { root, floor, legs, tall, trail: Trail::new(trunk, tall) })
}

pub(crate) fn gaits(scene: &Scene) -> Vec<Gait> {
    (0..scene.props.len()).filter_map(|root| recognize(scene, root)).collect()
}

/// How far the lower edge of a tilted ellipse projects below its centre.
fn rim(axes: [Vec3; 3], size: Vec3, up: Vec3) -> f32 {
    0.5 * Vec2::new(axes[0].dot(up) * size.x, axes[1].dot(up) * size.y).length()
}

fn axes(along: Vec3, right: Vec3) -> [Vec3; 3] {
    let down = along.normalize_or(Vec3::NEG_Z);
    let across = right.reject_from_normalized(down).normalize_or(down.any_orthonormal_vector());
    [across, down.cross(across), down]
}

fn place(solid: &mut Solid, base: Vec3, axes: [Vec3; 3]) {
    solid.axes = axes;
    solid.centre = base + axes[2] * (0.5 * solid.size.z);
    solid.facing = bearing_of(axes[1].truncate());
}

/// Amount to pull an upper leg in so its cap still intersects the trunk.
/// Sample inside the brim to leave room for the faceted surface in the guide.
fn attach(trunk: &Solid, socket: Vec3, upper: [Vec3; 3], size: Vec3) -> Vec3 {
    let delta = |point| 2.0 * trunk.local(point) / trunk.size;
    let mut near = delta(socket);
    if near.length_squared() < 0.9 {
        return Vec3::ZERO;
    }
    for i in 0_u8..12 {
        let (sin, cos) = libm::sincosf(f32::from(i) * std::f32::consts::TAU / 12.0);
        let along = upper[0] * size.x * cos + upper[1] * size.y * sin;
        let inside = delta(socket + along * 0.45);
        if inside.length_squared() < near.length_squared() {
            near = inside;
        }
    }
    let depth = near.length() - 0.953;
    if depth <= 0.0 {
        return Vec3::ZERO;
    }
    let gradient = near.normalize() * 2.0 / trunk.size;
    let shift = -gradient * depth / gradient.length_squared();
    trunk.axes[0] * shift.x + trunk.axes[1] * shift.y + trunk.axes[2] * shift.z
}

impl Gait {
    fn support(&self, props: &[Solid]) -> Base {
        self.floor.map_or(Base { place: Vec3::ZERO, turn: Quat::IDENTITY }, |index| Base::of(&props[index]))
    }

    fn flight(&self, floor: Base, props: &[Solid]) -> f32 {
        // The authored back bobs by up to 5% of the animal's height while running.
        let lift = floor.into(Base::of(&props[self.root]).place).z / self.tall;
        smooth((lift - 0.632) / 0.095)
    }

    fn solve(&self, props: &mut [Solid], floor: Base, leg: Leg, target: Target, flight: f32) {
        let trunk = &props[self.root];
        let up = floor.turn * Vec3::Z;
        let right = trunk.axes[0];
        // The elbow folds back and the hind knee folds forward.
        let bend_to = -leg.mount.y.signum() * trunk.axes[1];
        let shin = &props[leg.shin];
        let size = shin.size;
        let reach = leg.upper + size.z;
        let foot = floor.out(target.at.extend(self.tall * target.height));
        // The helper puts the pivot near the spine, further from the floor than
        // both bones together. Let the shoulder blade slide inside the chest.
        let rest = Base::of(trunk).out((leg.mount * Vec2::new(0.76, 0.86)).extend(trunk.size.z * 0.2));
        let extension = foot - rest;
        let slide = (extension.length() - 0.987 * reach).clamp(0.0, 0.115 * self.tall);
        let mut socket = rest + extension.normalize_or(-up) * slide;
        let thigh = &props[leg.thigh];
        let mut tip = foot;
        let mut knee = socket;
        // The rim's offset depends on shin angle. Refine the ankle height without
        // changing its requested horizontal position or either segment's length.
        for pass in 0..8 {
            let distance = (tip - socket).length().clamp((leg.upper - size.z).abs() + 0.001, reach - 0.0001);
            tip = socket + (tip - socket).normalize_or(-up) * distance;
            knee = bend(socket, tip, leg.upper, size.z, bend_to);
            if pass < 5 {
                socket += attach(trunk, socket, axes(knee - socket, right), thigh.size);
            }
            tip = foot + up * rim(axes(tip - knee, right), size, up);
        }
        // Blend towards the original airborne pose by rotating each bone independently.
        let hip = socket.lerp(Base::of(thigh).place, flight);
        let upper = axes((knee - socket).normalize_or(-up).lerp(thigh.axes[2], flight), right);
        let lower = axes((tip - knee).normalize_or(-up).lerp(shin.axes[2], flight), right);
        place(&mut props[leg.thigh], hip, upper);
        place(&mut props[leg.shin], hip + upper[2] * leg.upper, lower);
    }
}

impl Stage<'_> {
    /// Trunks with four complete and independently movable leg chains.
    pub fn beasts(&self) -> impl Iterator<Item = &str> {
        self.beasts.iter().map(|gait| self.scene.props[gait.root].id.as_str())
    }

    pub(crate) fn settle_paws(&self, time: f32, props: &mut [Solid]) {
        for gait in &self.beasts {
            if !self.scene.motion.paws.contains(&props[gait.root].id) {
                continue;
            }
            let floor = gait.support(props);
            let flight = gait.flight(floor, props);
            if flight >= 1.0 {
                continue;
            }
            for (index, &leg) in gait.legs.iter().enumerate() {
                gait.solve(props, floor, leg, gait.trail.target(index, leg.mount, time), flight);
            }
        }
    }

    /// Read back rendered geometry, using the same contact clock on unsolved and solved takes.
    pub fn paw_contacts(&self, moment: &Moment, time: f32) -> Vec<Paw> {
        let props = &moment.props;
        let mut samples = Vec::new();
        if props.len() != self.scene.props.len() {
            return samples;
        }
        for gait in &self.beasts {
            let floor = gait.support(props);
            let up = floor.turn * Vec3::Z;
            let flight = gait.flight(floor, props);
            for (index, leg) in gait.legs.iter().enumerate() {
                let target = gait.trail.target(index, leg.mount, time);
                let shin = &props[leg.shin];
                let half = shin.axes[2] * (0.5 * shin.size.z);
                let tip = floor.into(shin.centre + half);
                let lowest = floor.into(shin.centre).z - half.dot(up).abs() - rim(shin.axes, shin.size, up);
                samples.push(Paw {
                    who: props[gait.root].id.clone(),
                    leg: index,
                    step: target.step,
                    at: tip.truncate().into(),
                    gap: lowest,
                    planted: target.planted && flight <= 0.0,
                });
            }
        }
        samples
    }
}
