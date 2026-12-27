//! Bearings, and a limb that bends once.

use glam::{Quat, Vec2, Vec3};

/// The direction on the ground of a bearing in degrees, clockwise from north.
pub fn forward(bearing: f32) -> Vec3 {
    let (sin, cos) = libm::sincosf(bearing.to_radians());
    Vec3::new(sin, cos, 0.0)
}

/// The right of somebody who faces this bearing.
pub fn right_of(bearing: f32) -> Vec3 {
    forward(bearing + 90.0)
}

/// The bearing of a direction on the ground.
pub fn bearing_of(way: Vec2) -> f32 {
    libm::atan2f(way.x, way.y).to_degrees()
}

/// The shortest way from one bearing to another, from -180 to 180.
pub fn turn_between(from: f32, to: f32) -> f32 {
    (to - from + 180.0).rem_euclid(360.0) - 180.0
}

/// The centre and radius of the circle on which a knee or elbow can turn while both ends stay put.
fn circle(upper: f32, lower: f32, length: f32) -> (f32, f32) {
    let near = lower.mul_add(-lower, upper.mul_add(upper, length * length)) / (2.0 * length);
    let out = near.mul_add(-near, upper * upper).max(0.0).sqrt();
    (near, out)
}

/// When the pole points straight down the limb, a world axis can be parallel to it too.
fn radial(pole: Vec3, along: Vec3) -> Vec3 {
    let perpendicular = along.cross(pole).cross(along);
    if perpendicular.length_squared() > 1e-12 { perpendicular.normalize() } else { along.any_orthonormal_vector() }
}

/// Where the bend can sit on the boundary of a socket, preferring the nearer side.
fn boundary(along: Vec3, pole: Vec3, axis: Vec3, slack: f32, radius: f32) -> Option<[Vec3; 2]> {
    let across = along.cross(axis).cross(along);
    let span = across.length() * radius;
    if slack < -span || span < 1e-7 {
        return None;
    }
    let normal = across.normalize();
    let edge = (slack / span).min(1.0);
    let tangent = along.cross(normal);
    let offset = tangent * (tangent.dot(pole).signum() * (1.0 - edge * edge).sqrt());
    Some([normal * edge + offset, normal * edge - offset])
}

/// Where an animal's knee is, given its own proportions and direction of bend.
pub(crate) fn bend(root: Vec3, tip: Vec3, upper: f32, lower: f32, toward: Vec3) -> Vec3 {
    let reach = tip - root;
    let length = reach.length().clamp((upper - lower).abs() + 1e-3, upper + lower - 1e-4);
    let along = reach.normalize_or(Vec3::NEG_Z);
    let (near, out) = circle(upper, lower, length);
    root + along * near + radial(toward, along) * out
}

/// Segment lengths in shares of the trunk height.
pub(crate) const LEG: [f32; 2] = [0.248, 0.246];
pub(crate) const ARMS: [f32; 2] = [0.168, 0.158];
pub(crate) const ARM_FOLD: f32 = 0.07;

/// One two-link chain in the actor's axes. Broad limits for the stand-in leave room for the recorded motion.
/// The shorter reach bounds flexion and a small reserve at full stretch keeps the hinge from locking.
pub(crate) struct Chain {
    upper: f32,
    lower: f32,
    folded: f32,
    /// A knee bends toward the toes, or out to the side in a low pose. The upper arm can roll freely.
    knee: Option<Vec3>,
    /// Maximum backward and inward projections of the upper segment as fractions of its length.
    limits: [(Vec3, f32); 2],
}

impl Chain {
    pub(crate) fn arm(tall: f32, front: Vec3, out: Vec3) -> Self {
        Self {
            upper: tall * ARMS[0],
            lower: tall * ARMS[1],
            folded: tall * ARM_FOLD,
            knee: None,
            limits: [(-front, 0.98), (-out, 0.7)],
        }
    }

    pub(crate) fn leg(tall: f32, front: Vec3, out: Vec3, bend: Vec3) -> Self {
        Self {
            upper: tall * LEG[0],
            lower: tall * LEG[1],
            folded: tall * 0.12,
            knee: Some(bend),
            limits: [(-front, 0.9), (-out, 0.45)],
        }
    }

    fn straight(&self) -> f32 {
        self.upper + self.lower - 0.0001
    }

    /// A later contact correction must obey the same limits as the first solve.
    pub(crate) fn permits(&self, root: Vec3, joint: Vec3, end: Vec3) -> bool {
        const EPS: f32 = 1e-5;
        let distance = root.distance(end);
        distance >= self.folded - EPS
            && distance <= self.straight() + EPS
            && self.limits.iter().all(|(axis, limit)| (joint - root).dot(*axis) <= self.upper * limit + EPS)
    }

    /// Fit the actual wrist or ankle along with the hinge. Clamping only the hinge stretches the second bone.
    pub(crate) fn solve(&self, root: Vec3, target: Vec3, pole: Vec3) -> (Vec3, Vec3) {
        let delta = target - root;
        let distance = delta.length();
        let length = distance.clamp(self.folded, self.straight());
        let along = delta.normalize_or(Vec3::NEG_Z);
        let (near, radius) = circle(self.upper, self.lower, length);
        let centre = along * near;
        let mut direction = along.cross(pole).cross(along);
        if let Some(bend) = self.knee {
            // A nearly straight recording has a noisy pole. Keep its sideways motion,
            // but never let that noise fold the knee backwards during a deep crouch.
            let guide = radial(bend, along);
            if direction.dot(guide) < 0.0 {
                let lateral = along.cross(guide);
                direction = lateral * direction.dot(lateral) + guide * 0.001;
            }
        }
        let mut side = if direction.length_squared() > 1e-10 {
            direction.normalize()
        } else {
            radial(self.knee.unwrap_or(-self.limits[1].0), along)
        };
        for (axis, limit) in self.limits {
            let slack = limit * self.upper - centre.dot(axis);
            if side.dot(axis) * radius <= slack {
                continue;
            }
            // Move the joint around the circle first so a reachable palm or planted foot stays exactly there.
            if let Some(choices) = boundary(along, side, axis, slack, radius)
                && let Some(choice) = choices.into_iter().find(|d| self.knee.is_none_or(|k| d.dot(k) >= 0.0))
            {
                side = choice;
                continue;
            }
            // The goal is impossible. Turn both links together, keeping the knee forward.
            let upper = (centre + side * radius).normalize();
            let turn = Self::swing(upper, axis, limit, self.knee);
            return (root + (turn * upper) * self.upper, root + (turn * along) * length);
        }
        let tip = if (distance - length).abs() < f32::EPSILON { target } else { root + along * length };
        (root + centre + side * radius, tip)
    }

    fn swing(upper: Vec3, axis: Vec3, limit: f32, knee: Option<Vec3>) -> Quat {
        // The turn around the knee guide leaves the forward bend unchanged. If even
        // that circle misses the limit, take the shortest turn to its boundary.
        if let Some(guide) = knee.and_then(Vec3::try_normalize) {
            let start = guide.cross(upper).cross(guide);
            let slack = limit - upper.dot(guide) * guide.dot(axis);
            if let Some([end, _]) = boundary(guide, start, axis, slack, start.length()) {
                let angle = libm::atan2f(guide.dot(start.cross(end)), start.dot(end));
                return Quat::from_axis_angle(guide, angle);
            }
        }
        let valid = axis * limit + radial(upper, axis) * (1.0 - limit * limit).sqrt();
        Quat::from_vec4(upper.cross(valid).extend(1.0 + upper.dot(valid))).normalize()
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::{ARMS, Chain, LEG, bend, turn_between};
    use crate::{Part, Stage};
    use block_in_schema::from_json;

    fn fit(chain: &Chain, root: Vec3, target: Vec3, pole: Vec3) -> (Vec3, Vec3) {
        let (hinge, end) = chain.solve(root, target, pole);
        assert!((root.distance(hinge) - chain.upper).abs() < 0.00001);
        assert!((hinge.distance(end) - chain.lower).abs() < 0.00001);
        assert!(chain.permits(root, hinge, end));
        (hinge, end)
    }

    #[test]
    fn a_folded_or_overextended_limb_stops_at_its_limit_even_with_no_pole() {
        let root = Vec3::new(1.0, -2.0, 3.0);
        for chain in [Chain::arm(1.8, Vec3::Y, Vec3::X), Chain::leg(1.8, Vec3::Y, Vec3::X, Vec3::Y)] {
            let (_, close) = fit(&chain, root, root, Vec3::ZERO);
            let (_, far) = fit(&chain, root, root - Vec3::Z * 2.0, Vec3::Z);
            assert!((close.distance(root) - chain.folded).abs() < 0.00001);
            assert!((far.distance(root) - chain.straight()).abs() < 0.00001);
        }
    }

    #[test]
    fn socket_limits_keep_reachable_contacts_and_leave_impossible_ones_short() {
        let front = Vec3::X;
        for out in [Vec3::NEG_Y, Vec3::Y] {
            let shoulder = out * 0.2;
            let arm = Chain::arm(1.7, front, out);
            let target = shoulder - Vec3::Z * 0.26;
            let (elbow, wrist) = fit(&arm, shoulder, target, -out);
            assert_eq!(wrist, target);
            assert!((elbow - shoulder).dot(-out) <= 0.7 * arm.upper + 0.00001);
            let leg = Chain::leg(1.7, front, out, front);
            for limb in [&leg, &arm] {
                for axis in [-front, -out] {
                    let goal = shoulder + axis * limb.straight();
                    let (_, end) = fit(limb, shoulder, goal, -Vec3::Z);
                    assert!(end.distance(goal) > 0.01);
                }
            }
            let (knee, ankle) = fit(&leg, shoulder, target, -front);
            assert_eq!(ankle, target);
            assert!((knee - shoulder).dot(front) > 0.1);
            // Both places on the hip limit can be behind the leg. Move the ankle instead.
            let across = shoulder - out * 0.49 - front * 0.1;
            let (knee, ankle) = fit(&leg, shoulder, across, front);
            assert!(ankle.distance(across) > 0.01);
            let bend = (knee - shoulder).reject_from_normalized((ankle - shoulder).normalize());
            assert!(bend.dot(front) > 0.0);
        }
    }

    #[test]
    fn the_letter_and_the_ledge_use_the_same_bone_lengths_in_every_pose() {
        for bytes in [
            include_bytes!("../../../../../../examples/letter.scene.json").as_slice(),
            include_bytes!("../../../../../../examples/ledge.scene.json").as_slice(),
        ] {
            let mut scene = from_json(bytes).unwrap();
            scene.motion.hands = true;
            let stage = Stage::new(&scene);
            let end = stage.end();
            for time in (0..u16::MAX).map(|tick| f32::from(tick) / 24.0).take_while(|t| *t < end) {
                for person in stage.at(time).people {
                    for bone in person.bones {
                        let fraction = match bone.part {
                            Part::UpperArm => ARMS[0],
                            Part::Forearm => ARMS[1],
                            Part::Thigh => LEG[0],
                            Part::Shin => LEG[1],
                            Part::Trunk
                            | Part::Neck
                            | Part::Head
                            | Part::Nose
                            | Part::Foot
                            | Part::Shoulder
                            | Part::Hand => continue,
                        };
                        let error = bone.from.distance(bone.to) - person.trunk * fraction;
                        assert!(error.abs() < 0.00001, "{} at {time}: {bone:?}, {error}", person.id);
                    }
                }
            }
        }
    }

    #[test]
    fn a_bend_keeps_both_lengths() {
        let (hip, ankle) = (Vec3::new(0.0, 0.0, 0.9), Vec3::new(0.1, 0.3, 0.1));
        let knee = bend(hip, ankle, 0.45, 0.45, Vec3::Y);
        assert!((knee.distance(hip) - 0.45).abs() < 1e-4);
        assert!((knee.distance(ankle) - 0.45).abs() < 1e-4);
    }

    #[test]
    fn a_turn_takes_the_short_way() {
        assert!((turn_between(350.0, 10.0) - 20.0).abs() < 1e-3);
        assert!((turn_between(10.0, 350.0) + 20.0).abs() < 1e-3);
    }
}
