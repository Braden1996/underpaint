//! Who and what is in the picture, and how a viewer would say where.

use glam::Vec3;
use serde::Serialize;
use underpaint_camera::View;
use underpaint_motion::{Figure, Moment, Part, Solid, Stage, bearing_of, lerp, turn_between};
use underpaint_schema::Shot;

use crate::{camera, hides};

/// The share of a body below which a viewer would not notice it.
const SLIVER: f32 = 0.02;
/// Metres from the middle of a face to its side.
const CHEEK: f32 = 0.055;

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
    /// How much of a face the camera could see from the front: 0.5 when a shoulder covers half of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face: Option<f32>,
}

/// Everything visible in one shot at one second of the scene, from left to right.
pub fn seen(stage: &Stage<'_>, shot: &Shot, time: f32) -> Vec<Seen> {
    seen_of(stage, shot, time, |_| true)
}

/// The same for some of the props only. Whether a thing is hidden takes a line of sight to each of its corners.
pub fn seen_of(stage: &Stage<'_>, shot: &Shot, time: f32, about: impl Fn(&str) -> bool) -> Vec<Seen> {
    let Some(camera) = camera(stage, shot, time) else { return Vec::new() };
    let moment = stage.filmed(shot, time);
    let people = moment.people.iter().filter_map(|person| someone(&moment, &camera, person));
    let props = moment.props.iter().filter(|prop| about(&prop.id) && !prop.away && in_view(&camera, prop));
    let props = props.filter(|prop| !part(stage, prop)).filter_map(|prop| something(&moment, &camera, prop));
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
    let cheek = person.face.cross(Vec3::Z).normalize_or(Vec3::X) * CHEEK;
    let face = [marks.brow, marks.chin, marks.eyes, marks.eyes + cheek, marks.eyes - cheek];
    let face = one(moment, camera, &person.id, &face).map(|seen| seen.shown);
    // In a close-up a sleeve or a shoulder can fill the edge while no joint is in the picture.
    let skin = || one(moment, camera, &person.id, &skin(camera, person)).filter(|seen| seen.shown > SLIVER);
    one(moment, camera, &person.id, &places).or_else(skin).map(|seen| {
        let ends = person.bones.iter().flat_map(|bone| [bone.from, bone.to]);
        Seen { person: true, turned, face, tall: tall(camera, ends), ..seen }
    })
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

fn one(moment: &Moment, camera: &View, name: &str, places: &[Vec3]) -> Option<Seen> {
    let inside = places.iter().filter_map(|place| {
        let at = camera.project(*place);
        let there = at.z > 0.1 && at.x.abs() < 1.0 && at.y.abs() < 1.0;
        (there && hides(moment, name, camera.eye, *place).is_none()).then_some(at)
    });
    let (sum, count) = inside.fold((Vec3::ZERO, 0_u16), |(sum, count), at| (sum + at, count + 1));
    if count == 0 {
        return None;
    }
    let middle = sum / f32::from(count);
    let shown = f32::from(count) / f32::from(u16::try_from(places.len()).unwrap_or(u16::MAX));
    let (name, across, up, far) = (name.to_owned(), middle.x, middle.y, middle.z);
    Some(Seen { name, person: false, across, up, tall: 0.0, far, shown, turned: None, face: None })
}

impl Seen {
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
