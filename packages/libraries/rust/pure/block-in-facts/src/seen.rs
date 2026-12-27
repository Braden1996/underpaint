//! Who and what is in the picture, and how a viewer would say where.

use block_in_camera::View;
use block_in_motion::{Figure, Moment, Part, Solid, Stage, bearing_of, lerp, turn_between};
use block_in_schema::Shot;
use glam::Vec3;
use serde::Serialize;

use crate::{camera, hides};

/// The share of a body below which a viewer would not notice it.
const SLIVER: f32 = 0.02;

/// A person's own arm between the camera and a feature of their face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ArmOver {
    Mouth,
    Eyes,
    Both,
}

/// One person or prop in the picture.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Seen {
    pub name: String,
    pub person: bool,
    /// The middle of what is visible: from -1 at the left edge to 1 at the right, and from -1 at
    /// the bottom to 1 at the top.
    pub across: f32,
    pub up: f32,
    /// Its height as a share of the picture. Above 1 it does not fit.
    pub tall: f32,
    /// Metres from the camera.
    pub far: f32,
    /// How much of it is visible, from 0 to 1.
    pub shown: f32,
    /// How the camera sees a head: 0 from the front, 180 from behind. Above 0 it sees their left.
    /// Nothing stands here when the head is hidden or outside the picture. For a prop, how far its
    /// front is turned away.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turned: Option<f32>,
    /// Angle from the posed face to the lens, including a head tipped up or down.
    /// The horizontal bearing in `turned` alone cannot describe an overhead close-up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_angle: Option<f32>,
    /// How much of a face the camera could see from the front: 0.5 when a shoulder covers half of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arm_over: Option<ArmOver>,
}

/// Everything visible in one shot at one second of the scene, from left to right.
pub fn seen(stage: &Stage<'_>, shot: &Shot, time: f32) -> Vec<Seen> {
    seen_of(stage, shot, time, |_| true)
}

/// The same for some of the props only. Whether a thing is hidden takes a line of sight to each of its corners.
pub fn seen_of(stage: &Stage<'_>, shot: &Shot, time: f32, about: impl Fn(&str) -> bool) -> Vec<Seen> {
    let Some(camera) = camera(stage, shot, time) else { return Vec::new() };
    in_camera(stage, &stage.filmed(shot, time), camera, about)
}

pub(super) fn in_camera(stage: &Stage<'_>, moment: &Moment, camera: View, about: impl Fn(&str) -> bool) -> Vec<Seen> {
    let people = moment.people.iter().filter_map(|person| someone(moment, &camera, person));
    let props = moment.props.iter().filter(|prop| about(&prop.id) && !prop.away && in_view(&camera, prop));
    let props = props.filter(|prop| !part(stage, prop)).filter_map(|prop| something(moment, &camera, prop));
    let mut found: Vec<Seen> = people.chain(props).collect();
    found.sort_by(|a, b| a.across.total_cmp(&b.across));
    found
}

/// How much of a thing and of all its parts can be seen, from 0 to 1. The trunk of a wolf can be in full view while somebody
/// stands before its head.
pub fn whole(stage: &Stage<'_>, shot: &Shot, time: f32, id: &str) -> f32 {
    let Some(camera) = camera(stage, shot, time) else { return 0.0 };
    let moment = stage.filmed(shot, time);
    let parts = moment.props.iter().filter(|prop| !prop.away && (prop.id == id || prop.root.as_deref() == Some(id)));
    let (count, shown) = parts.fold((0_u16, 0.0), |(count, shown), prop| {
        (count + 1, shown + one(&moment, &camera, &prop.id, &[prop.centre]).map_or(0.0, |seen| seen.shown))
    });
    shown / f32::from(count.max(1))
}

/// Whether the ball round a thing could touch the picture. It lets some through that are beside it.
fn in_view(camera: &View, prop: &Solid) -> bool {
    let reach = prop.size.length() / 2.0;
    (prop.centre - camera.eye).dot(camera.ahead) + reach > 0.1
}

/// Whether it is only a part of something else: it is carried, and nobody says how it looks.
pub(crate) fn part(stage: &Stage<'_>, prop: &Solid) -> bool {
    let look = || stage.scene().props.iter().any(|one| one.id == prop.id && one.look.is_some());
    prop.root.is_some() && !look()
}

fn someone(moment: &Moment, camera: &View, person: &Figure) -> Option<Seen> {
    let marks = &person.marks;
    let [left, right] = person.hands;
    let head = [marks.brow, marks.eyes, marks.chin];
    let mut places = vec![marks.shoulders, marks.chest, marks.waist, marks.thighs, left, right];
    places.extend(head);
    places
        .extend(person.bones.iter().filter(|bone| bone.part == Part::Forearm).map(|bone| bone.from.midpoint(bone.to)));
    let to_camera = bearing_of((camera.eye - person.place).truncate());
    let turned = one(moment, camera, &person.id, &head).map(|_| turn_between(person.gaze, to_camera));
    let (face, arm_over) = face(moment, camera, person);
    let face_angle = turned
        .and_then(|_| (camera.eye - marks.eyes).try_normalize())
        .map(|way| person.face.angle_between(way).to_degrees());
    // In a close-up a sleeve or a shoulder can fill the edge while no joint is in the picture.
    let skin = || one(moment, camera, &person.id, &skin(camera, person)).filter(|seen| seen.shown > SLIVER);
    one(moment, camera, &person.id, &places).or_else(skin).map(|seen| {
        let ends = person.bones.iter().flat_map(|bone| [bone.from, bone.to]);
        Seen { person: true, turned, face, face_angle, arm_over, tall: tall(camera, ends), ..seen }
    })
}

/// Keep ordinary body rays free of self intersections. Only a face can be hidden by its own hands.
fn face(moment: &Moment, camera: &View, person: &Figure) -> (Option<f32>, Option<ArmOver>) {
    let [left, right, mouth] = person.features().map(|[a, b]| a.midpoint(b));
    let points = [left, right, mouth, person.marks.brow, person.marks.chin];
    let mut clear = 0_u8;
    let [a, b, lips, ..] = points.map(|point| {
        if !inside(camera.project(point)) || hides(moment, &person.id, camera.eye, point).is_some() {
            return false;
        }
        let covered = person.bones.iter().any(|bone| {
            matches!(bone.part, Part::Shoulder | Part::UpperArm | Part::Forearm | Part::Hand)
                && crate::line::across(bone, camera.eye, point)
        });
        clear += u8::from(!covered);
        covered
    });
    let arm = match (lips, a && b) {
        (true, true) => Some(ArmOver::Both),
        (true, false) => Some(ArmOver::Mouth),
        (false, true) => Some(ArmOver::Eyes),
        (false, false) => None,
    };
    ((clear > 0).then(|| f32::from(clear) / 5.0), arm)
}

/// Places along every limb: its middle line, and both edges as the camera sees them.
fn skin(camera: &View, person: &Figure) -> Vec<Vec3> {
    let edges = [-0.9_f32, 0.0, 0.9];
    let along = person.bones.iter().flat_map(|bone| [0.1, 0.5, 0.9].map(|share| (bone, share)));
    along
        .flat_map(|(bone, share)| {
            let thick = lerp(bone.from_radius, bone.to_radius, share);
            edges.map(|edge| bone.from.lerp(bone.to, share) + camera.right * (edge * thick))
        })
        .collect()
}

fn something(moment: &Moment, camera: &View, prop: &Solid) -> Option<Seen> {
    // On the skin and not inside it, so that a hand round its middle does not hide it.
    let steps = [-0.45_f32, 0.0, 0.45];
    let places: Vec<Vec3> = steps
        .into_iter()
        .flat_map(|x| steps.map(|y| Vec3::new(x, y, 0.0)))
        .flat_map(|flat| steps.map(|z| flat.with_z(z)))
        .filter(|at| *at != Vec3::ZERO)
        .map(|at| {
            let away = at * prop.size;
            prop.centre + prop.axes[0] * away.x + prop.axes[1] * away.y + prop.axes[2] * away.z
        })
        .collect();
    one(moment, camera, &prop.id, &places).map(|seen| {
        let turned = prop.axes[1].angle_between(camera.eye - prop.centre).to_degrees();
        Seen { turned: Some(turned), tall: tall(camera, places.iter().copied()), ..seen }
    })
}

/// The height in the picture from the lowest to the highest of these places.
fn tall(camera: &View, places: impl Iterator<Item = Vec3>) -> f32 {
    let ups = places.map(|place| camera.project(place)).filter(|at| at.z > 0.1).map(|at| at.y);
    let (low, high) = ups.fold((f32::MAX, f32::MIN), |(low, high), up| (low.min(up), high.max(up)));
    ((high - low) / 2.0).max(0.0)
}

fn inside(at: Vec3) -> bool {
    at.z > 0.1 && at.x.abs() < 1.0 && at.y.abs() < 1.0
}

fn one(moment: &Moment, camera: &View, name: &str, places: &[Vec3]) -> Option<Seen> {
    let visible = places.iter().filter_map(|place| {
        let at = camera.project(*place);
        (inside(at) && hides(moment, name, camera.eye, *place).is_none()).then_some(at)
    });
    let (sum, count) = visible.fold((Vec3::ZERO, 0_u16), |(sum, count), at| (sum + at, count + 1));
    if count == 0 {
        return None;
    }
    let middle = sum / f32::from(count);
    let shown = f32::from(count) / f32::from(u16::try_from(places.len()).unwrap_or(u16::MAX));
    let (name, across, up, far) = (name.to_owned(), middle.x, middle.y, middle.z);
    Some(Seen {
        name,
        person: false,
        across,
        up,
        tall: 0.0,
        far,
        shown,
        turned: None,
        face: None,
        face_angle: None,
        arm_over: None,
    })
}

impl Seen {
    /// Enough of a frontal face for this use, with at least one eye and the mouth clear of the arms.
    pub fn shows_face(&self, minimum: f32) -> bool {
        self.arm_over.is_none()
            && self.face.is_some_and(|share| share >= minimum)
            && self.face_angle.is_some_and(|angle| angle < 70.0)
    }

    /// Where it is and which way it faces, as a viewer would say it.
    pub fn words(&self) -> String {
        let place = match self.across {
            across if across < -0.55 => "at the left edge",
            across if across < -0.2 => "left of the middle",
            across if across <= 0.2 => "in the middle",
            across if across <= 0.55 => "right of the middle",
            _ => "at the right edge",
        };
        let far = metres(self.far);
        let Some(way) = self.way() else {
            let head = if self.person { ", the head not in view" } else { "" };
            return format!("{place}, {far} from the camera{head}");
        };
        format!("{place}, {far} from the camera, {way}")
    }

    /// From which side the camera sees a head that is in view.
    pub fn way(&self) -> Option<&'static str> {
        Some(match self.turned.filter(|_| self.person)?.abs() {
            turned if turned < 25.0 => "facing the camera",
            turned if turned < 70.0 => "seen half from the front",
            turned if turned < 110.0 => "seen from the side",
            turned if turned < 155.0 => "seen half from behind",
            _ => "seen from behind",
        })
    }

    /// Whether a viewer would describe both in the same words.
    pub fn like(&self, other: &Self) -> bool {
        self.name == other.name && self.words() == other.words()
    }
}

/// A distance as a person would say it.
pub fn metres(far: f32) -> String {
    if far < 0.95 {
        "less than a metre".to_owned()
    } else if far < 1.5 {
        "about 1 metre".to_owned()
    } else {
        format!("about {far:.0} metres")
    }
}

#[cfg(test)]
mod tests {
    use block_in_camera::View;
    use block_in_motion::{Bone, Part, Stage};
    use block_in_schema::from_json;
    use glam::Vec3;

    use super::{ArmOver, face};

    #[test]
    fn a_hand_only_masks_features_between_the_lens_and_the_face() {
        let scene = from_json(
            br#"{"version":1,"id":"gesture","fps":24,
            "cast":[{"id":"jo","height":1.7,"at":[0,0],"facing":0}],
            "shots":[{"id":"line","of":"jo","size":"close","lens":35,"from":0,"seconds":2}]}"#,
        )
        .unwrap();
        let moment = Stage::new(&scene).at(1.0);
        let mut jo = moment.people[0].clone();
        let eyes = jo.marks.eyes;
        let view = View::new(eyes + Vec3::Y, eyes, 35.0, 1.8, 0.0);
        let [a, b] = jo.features()[2];
        let lips = a.midpoint(b);
        let mut mask = |point| {
            jo.bones = vec![Bone {
                part: Part::Hand,
                from: point - Vec3::X * 0.06,
                to: point + Vec3::X * 0.06,
                from_radius: 0.02,
                to_radius: 0.02,
            }];
            face(&moment, &view, &jo).1
        };
        assert_eq!(mask(eyes + Vec3::Y * 0.2), Some(ArmOver::Eyes));
        assert_eq!(mask(lips.lerp(view.eye, 0.2)), Some(ArmOver::Mouth));
        assert_eq!(mask(lips.lerp(view.eye, -0.2)), None);
        assert_eq!(mask(lips.lerp(view.eye, 1.2)), None);
    }
}
