//! Fit a group in perspective at a constant focal length. A bounding sphere at each end of a bone
//! encloses its silhouette, and the eight corners of a box enclose a prop.

use block_in_motion::{Moment, Stage};
use block_in_schema::Shot;
use glam::Vec3;

use crate::{View, whereabouts, words};

pub(super) struct Fit<'a> {
    pub targets: &'a [String],
    pub margin: f32,
    pub headroom: f32,
    pub screen: [f32; 2],
}

struct Frame {
    right: Vec3,
    ahead: Vec3,
    up: Vec3,
    x: f32,
    y: f32,
    limits: [f32; 4],
}

impl Frame {
    fn project(&self, place: Vec3) -> Vec3 {
        Vec3::new(place.dot(self.right), place.dot(self.up), place.dot(self.ahead))
    }

    /// Move back until this point lies behind the near plane and inside all four sides.
    fn distance(&self, place: Vec3) -> f32 {
        let local = self.project(place);
        let rays = [-self.x, self.x, self.y, -self.y];
        let points = [-local.x, local.x, local.y, -local.y];
        let mut distance = 0.3 - local.z;
        for ((position, start), edge) in points.into_iter().zip(rays).zip(self.limits) {
            distance = distance.max((position - local.z * edge) / (edge - start));
        }
        distance
    }
}

impl Fit<'_> {
    pub(super) fn camera(&self, stage: &Stage<'_>, shot: &Shot, time: f32, aspect: f32) -> Option<(View, Vec3)> {
        // A constant side through a crossing. The pair at the middle of the shot defines the line.
        let middle = stage.at(shot.seconds.mul_add(0.5, shot.from));
        let across = whereabouts(&middle, self.targets.first()?)? - whereabouts(&middle, &shot.of)?;
        let right = across.truncate().normalize_or(glam::Vec2::X).extend(0.0);
        // Fit in the final camera axes. Tilting a level fit afterwards crops the nearer actor.
        let (angle, roll) = words::angle(shot.angle);
        let (rise, flat) = libm::sincosf(angle.to_radians());
        let ahead = Vec3::Z.cross(right) * flat - Vec3::Z * rise;
        let lean = glam::Quat::from_axis_angle(ahead, roll.to_radians());
        let up = lean * right.cross(ahead);
        let right = lean * right;
        let wide = 18.0 / shot.lens;
        let high = wide / aspect;
        let room = 1.0 - 2.0 * self.margin;
        let frame = Frame {
            right,
            ahead,
            up,
            x: wide * (self.screen[0] * 2.0 - 1.0),
            y: high * (1.0 - self.screen[1] * 2.0),
            limits: [room * wide, room * wide, (room - 2.0 * self.headroom) * high, room * high],
        };
        if self.screen[0] <= self.margin
            || self.screen[0] >= 1.0 - self.margin
            || self.screen[1] <= self.margin + self.headroom
            || self.screen[1] >= 1.0 - self.margin
        {
            return None;
        }
        // Average the centre and envelop nearby strides. Always include the present frame.
        let mut centre = Vec3::ZERO;
        let mut edges = Vec::new();
        for dt in [-0.3_f32, -0.15, 0.0, 0.15, 0.3] {
            let moment = stage.at((time + dt).clamp(shot.from, shot.from + shot.seconds));
            centre += self.bounds(&moment, &shot.of, &mut edges)?;
        }
        centre /= 5.0;
        let distance = edges.into_iter().map(|point| frame.distance(point - centre)).fold(0.35_f32, f32::max);
        let eye = centre - (ahead + right * frame.x + up * frame.y) * distance;
        Some((View { eye, ahead, right, up, aspect, lens: shot.lens }, centre))
    }

    fn bounds(&self, moment: &Moment, primary: &str, edges: &mut Vec<Vec3>) -> Option<Vec3> {
        let mut total = Vec3::ZERO;
        let mut count = 0.0;
        for name in std::iter::once(primary).chain(self.targets.iter().map(String::as_str)) {
            let (low, high) = bounds(moment, name)?;
            total += low.midpoint(high);
            count += 1.0;
            for x in [low.x, high.x] {
                for y in [low.y, high.y] {
                    for z in [low.z, high.z] {
                        edges.push(Vec3::new(x, y, z));
                    }
                }
            }
        }
        Some(total / count)
    }
}

fn bounds(moment: &Moment, name: &str) -> Option<(Vec3, Vec3)> {
    if let Some(person) = moment.people.iter().find(|person| person.id == name) {
        let mut low = person.marks.feet.min(person.marks.crown);
        let mut high = person.marks.feet.max(person.marks.crown);
        for bone in &person.bones {
            let ends = [(bone.from, bone.from_radius), (bone.to, bone.to_radius)];
            for (point, radius) in ends {
                low = low.min(point - Vec3::splat(radius));
                high = high.max(point + Vec3::splat(radius));
            }
        }
        return Some((low, high));
    }
    let prop = moment.props.iter().find(|prop| prop.id == name)?;
    let mut half = Vec3::ZERO;
    for (axis, length) in prop.axes.iter().zip(prop.size.to_array()) {
        half += axis.abs() * (length * 0.5);
    }
    Some((prop.centre - half, prop.centre + half))
}
