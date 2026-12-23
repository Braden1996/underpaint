//! The camera has room to stand, and sees what the shot is about.

use glam::Vec3;
use underpaint_camera::view;
use underpaint_facts::{apart, hides};
use underpaint_motion::{Bone, Moment, Stage};
use underpaint_schema::{Shot, Side, Size};

use crate::{Finding, Rule, Severity};

/// Moments of a shot that are looked at, spread over its length.
const LOOKS: u8 = 12;
/// The share of a shot during which the subject may be hidden.
const LOST: f32 = 0.34;
/// Anything longer than this, in metres, is part of the set and can be taken away.
const WALL: f32 = 2.4;
/// The room that a camera needs round it, in metres.
const ROOM: f32 = 0.15;

/// Every side, from the front and going round to the right.
pub(crate) const SIDES: [(Side, &str); 8] = [
    (Side::Front, "front"),
    (Side::FrontRight, "front right"),
    (Side::Right, "right"),
    (Side::BackRight, "back right"),
    (Side::Behind, "behind"),
    (Side::BackLeft, "back left"),
    (Side::Left, "left"),
    (Side::FrontLeft, "front left"),
];

/// What goes wrong in one shot, and the second at which it starts.
#[derive(Default)]
struct Sight {
    /// The name of what the camera is in.
    inside: Option<(String, f32)>,
    /// The name of what is in the way, and the share of the shot that it hides.
    hidden: Option<(String, f32)>,
    lost: f32,
    /// When the subject is first outside the picture, and the share of the shot that it is.
    out: Option<f32>,
    gone: f32,
}

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let judged = scene.shots.iter().flat_map(|shot| {
        let moments = moments(stage, shot);
        let mut found = judge(stage, shot, &moments);
        found.extend(headless(stage, shot, &moments));
        found
    });
    judged.collect()
}

/// Somebody beside the subject whose head is cut off by the top of the picture.
fn headless(stage: &Stage<'_>, shot: &Shot, moments: &[(f32, Moment)]) -> Option<Finding> {
    let [width, height] = stage.scene().picture;
    let shape = f32::from(width) / f32::from(height.max(1));
    // A close-up of hands or of a thing has no room for heads.
    let person = stage.scene().cast.iter().any(|person| person.id == shot.of);
    if !person
        || matches!(shot.size, Size::ExtremeClose | Size::Close)
        || shot.allow.contains_key(Rule::HeadCutOff.name())
    {
        return None;
    }
    // Nobody expects the face of somebody whose shoulder the camera looks over.
    let beside = stage.scene().cast.iter().enumerate();
    let beside = beside.filter(|(_, person)| person.id != shot.of && shot.over.as_ref() != Some(&person.id));
    beside.into_iter().find_map(|(index, person)| {
        let cut = moments.iter().filter(|(time, moment)| {
            let Some(camera) = view(stage, shot, *time, shape) else { return false };
            let Some(marks) = moment.people.get(index).map(|figure| &figure.marks) else { return false };
            let (eyes, waist) = (camera.project(marks.eyes), camera.project(marks.waist));
            waist.z > 0.3 && waist.x.abs() < 0.9 && waist.y.abs() < 1.0 && eyes.y > 1.0
        });
        let cut: Vec<f32> = cut.map(|(time, _)| *time).collect();
        let lost = f32::from(u8::try_from(cut.len()).unwrap_or(LOOKS)) / f32::from(LOOKS);
        (lost > LOST).then(|| Finding {
            rule: Rule::HeadCutOff,
            severity: Severity::Warning,
            who: shot.id.clone(),
            at: cut.first().copied().unwrap_or(shot.from),
            measured: Some(lost),
            limit: Some(LOST),
            message: format!(
                "the top of the picture cuts off the head of {} for {:.0}% of the shot",
                person.id,
                lost * 100.0
            ),
            fix: format!(
                "make \"{}\" the subject, take a wider size, or film from the side where {} is farther away",
                person.id, person.id
            ),
        })
    })
}

/// Whether the camera has room, and sees its subject for long enough.
pub(crate) fn clear(stage: &Stage<'_>, shot: &Shot) -> bool {
    let sight = look(stage, shot, &moments(stage, shot));
    sight.inside.is_none() && sight.lost <= LOST
}

fn moments(stage: &Stage<'_>, shot: &Shot) -> Vec<(f32, Moment)> {
    let times = (0..LOOKS).map(|look| shot.from + shot.seconds * (f32::from(look) + 0.5) / f32::from(LOOKS));
    times.map(|time| (time, stage.filmed(shot, time))).collect()
}

fn judge(stage: &Stage<'_>, shot: &Shot, moments: &[(f32, Moment)]) -> Vec<Finding> {
    let sight = look(stage, shot, moments);
    let fix = || {
        if !shot.path.is_empty() {
            return "move the keys of its path, or allow it with a reason".to_owned();
        }
        if let Some(names) = without(stage, shot) {
            return format!("take it away for this shot: \"without\": [\"{}\"]", names.join("\", \""));
        }
        clear_side(stage, shot, moments).map_or_else(
            || "try a longer lens, or move the subject into the open".to_owned(),
            |side| format!("film it from \"{side}\""),
        )
    };
    let mut found = Vec::new();
    if let Some((name, at)) = sight.inside {
        found.extend(finding(Rule::CameraBlocked, shot, at, format!("the camera is inside \"{name}\""), fix));
        // What hides the subject is then the same thing, and one fix settles both.
        return found;
    }
    if let Some((name, at)) = sight.hidden
        && sight.lost > LOST
    {
        let message = format!("\"{name}\" hides {} for {:.0}% of the shot", shot.of, sight.lost * 100.0);
        found.extend(finding(Rule::HiddenSubject, shot, at, message, fix).map(|finding| Finding {
            measured: Some(sight.lost),
            limit: Some(LOST),
            ..finding
        }));
    }
    if let Some(at) = sight.out
        && sight.gone > LOST
    {
        let message = format!("{} is outside the picture for {:.0}% of the shot", shot.of, sight.gone * 100.0);
        let fix = || "let the camera follow with \"operator\": \"tripod\", or start the shot later".to_owned();
        found.extend(finding(Rule::OutOfPicture, shot, at, message, fix).map(|finding| Finding {
            measured: Some(sight.gone),
            limit: Some(LOST),
            ..finding
        }));
    }
    found
}

fn finding(rule: Rule, shot: &Shot, at: f32, message: String, fix: impl Fn() -> String) -> Option<Finding> {
    (!shot.allow.contains_key(rule.name())).then(|| Finding {
        rule,
        severity: Severity::Error,
        who: shot.id.clone(),
        at,
        measured: None,
        limit: None,
        message,
        fix: fix(),
    })
}

/// The walls that have to go before the camera sees its subject, if only walls are in the way.
pub(crate) fn without(stage: &Stage<'_>, shot: &Shot) -> Option<Vec<String>> {
    let mut shot = shot.clone();
    for _ in 0..4 {
        let sight = look(stage, &shot, &moments(stage, &shot));
        if sight.inside.is_none() && sight.lost <= LOST {
            return Some(shot.without);
        }
        let name = sight.inside.or(sight.hidden)?.0;
        let wall = stage.scene().props.iter().find(|prop| prop.id == name)?;
        // What has a look of its own is part of the story and not only of the set.
        if wall.look.is_some() || wall.size.iter().copied().fold(0.0, f32::max) < WALL || shot.without.contains(&name) {
            return None;
        }
        shot.without.push(name);
    }
    None
}

/// The side nearest to the one asked for that has nothing in the way.
fn clear_side(stage: &Stage<'_>, shot: &Shot, moments: &[(f32, Moment)]) -> Option<&'static str> {
    let now = SIDES.iter().position(|(side, _)| *side == shot.side)?;
    [1, 7, 2, 6, 3, 5, 4].into_iter().find_map(|step| {
        let (side, name) = SIDES[(now + step) % SIDES.len()];
        let sight = look(stage, &Shot { side, ..shot.clone() }, moments);
        (sight.inside.is_none() && sight.lost <= LOST).then_some(name)
    })
}

fn look(stage: &Stage<'_>, shot: &Shot, moments: &[(f32, Moment)]) -> Sight {
    let [width, height] = stage.scene().picture;
    let mut sight = Sight::default();
    for (time, moment) in moments {
        let Some(camera) = view(stage, shot, *time, f32::from(width) / f32::from(height.max(1))) else { break };
        if sight.inside.is_none() {
            sight.inside = around(moment, camera.eye).map(|name| (name, *time));
        }
        let targets = targets(moment, shot);
        let blocks: Vec<&str> = targets.iter().filter_map(|to| hides(moment, &shot.of, camera.eye, *to)).collect();
        if let Some(name) = blocks.first()
            && blocks.len() * 2 > targets.len()
        {
            sight.lost += 1.0 / f32::from(LOOKS);
            sight.hidden.get_or_insert_with(|| ((*name).to_owned(), *time));
        }
        // The first place is the face of a person.
        if targets.first().is_some_and(|to| camera.project(*to).truncate().abs().max_element() > 1.0) {
            sight.gone += 1.0 / f32::from(LOOKS);
            sight.out.get_or_insert(*time);
        }
    }
    sight
}

/// The places on the subject that a viewer has to see.
fn targets(moment: &Moment, shot: &Shot) -> Vec<Vec3> {
    if let Some(person) = moment.people.iter().find(|person| person.id == shot.of) {
        let marks = &person.marks;
        return match shot.size {
            Size::ExtremeClose | Size::Close => vec![marks.eyes, marks.chin, marks.brow],
            Size::MediumClose | Size::Medium => vec![marks.eyes, marks.chin, marks.chest],
            Size::MediumFull | Size::Full | Size::Wide | Size::Establishing => {
                vec![marks.eyes, marks.chest, marks.waist]
            }
        };
    }
    let thing = moment.props.iter().find(|prop| prop.id == shot.of);
    // Its middle, and near its corners: the hand that holds a letter covers the middle.
    thing.map_or_else(Vec::new, |prop| {
        let corners = [(0.0, 0.0), (-0.4, -0.4), (0.4, -0.4), (-0.4, 0.4), (0.4, 0.4)];
        let at = |(across, up): (f32, f32)| {
            prop.centre + prop.axes[0] * (across * prop.size.x) + prop.axes[2] * (up * prop.size.z)
        };
        corners.map(at).to_vec()
    })
}

fn around(moment: &Moment, eye: Vec3) -> Option<String> {
    let prop = moment.props.iter().find(|prop| {
        let near = prop.local(eye).abs() - prop.size / 2.0;
        !prop.away && !prop.open() && near.max_element() < ROOM
    });
    let person = moment.people.iter().find(|person| {
        person.bones.iter().any(|bone| to_bone(eye, bone) < bone.from_radius.max(bone.to_radius) + ROOM)
    });
    prop.map(|prop| prop.id.clone()).or_else(|| person.map(|person| person.id.clone()))
}

fn to_bone(place: Vec3, bone: &Bone) -> f32 {
    apart(place, place, bone.from, bone.to)
}
