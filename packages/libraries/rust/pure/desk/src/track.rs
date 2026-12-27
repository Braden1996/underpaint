//! Where everybody, everything and the camera are during one shot, as numbers.

use block_in_draw::{Piece, Skin, skirt, worn};
use block_in_facts::camera;
use block_in_motion::{Bone, Figure, Loose, Part, Solid, Stage, right_of, softness};
use block_in_schema::{Performer, Prop, Scene, Shot};
use glam::Vec3;
use serde::Serialize;

/// Moments in each second. A viewer goes evenly from one to the next.
pub const RATE: f32 = 12.0;

/// One shot. The time between two frames is the same everywhere, and the last frame is the end of the shot.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Track {
    /// Which part of the body each bone is, for each person, and then what each piece of their clothes and face is.
    pub parts: Vec<Vec<&'static str>>,
    pub frames: Vec<Frame>,
}

/// One moment. All places are metres: east, north, up.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Frame {
    /// Where the camera is, the way it looks, its up, and its lens in millimetres: ten numbers.
    pub camera: Vec<f32>,
    /// For each person, eight numbers for each part: from, its radius there, to, and its radius there.
    pub people: Vec<Vec<f32>>,
    /// For each person the skirt of their coat or robe: the way to their right as two numbers, and then five for each
    /// ring from the top down, its middle and half its width across and along. Nothing for who has none.
    pub skirts: Vec<Vec<f32>>,
    /// For each prop its middle, and the ways that its width, its depth and its height point: twelve numbers. A prop
    /// that changes its size or its shine has four more: its size, and the share of its glow that it gives.
    pub props: Vec<Vec<f32>>,
    /// For each person the block of room that takes their place in the guide film: how much of it, the height of its
    /// front, how soft its edges are, its middle, its size, and its ways to the right, ahead and up. Nothing for who is as they are.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub loose: Vec<Vec<f32>>,
    /// How soft each of the scene's `blurs` is, from 0 to 1, and then each prop with a `body`, in the order of the scene.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub soft: Vec<f32>,
}

/// Every moment of one shot.
pub fn track(scene: &Scene, stage: &Stage<'_>, shot: &Shot) -> Track {
    let rate = if shot.rig.is_some() { RATE.max(f32::from(scene.fps)) } else { RATE };
    let count = (shot.seconds * rate).ceil().clamp(1.0, f32::from(u16::MAX - 1));
    let steps = (0_u16..).map(f32::from).take_while(|step| *step <= count);
    let mut parts = Vec::new();
    let mut frames = Vec::new();
    for step in steps {
        let time = shot.seconds.mul_add(step / count, shot.from);
        let moment = stage.filmed(shot, time);
        let Some(view) = camera(stage, shot, time) else { break };
        let dressed: Vec<_> = moment.people.iter().zip(&scene.cast).collect();
        let people: Vec<_> = dressed.iter().map(|(figure, person)| (*figure, worn(figure, person.wears))).collect();
        parts = people.iter().map(|(figure, worn)| names(figure, worn)).collect();
        frames.push(Frame {
            camera: flat(&[view.eye, view.ahead, view.up]).chain([view.lens]).collect(),
            people: people.iter().map(|(figure, worn)| body(figure, worn)).collect(),
            skirts: dressed.iter().map(|(figure, person)| hem(figure, person)).collect(),
            props: scene
                .props
                .iter()
                .zip(&moment.props)
                .map(|(prop, solid)| thing(prop, block_in_motion::weighed(scene, prop), solid))
                .collect(),
            loose: if moment.people.iter().any(|figure| figure.loose.is_some()) {
                moment.people.iter().map(|figure| figure.loose.as_ref().map_or_else(Vec::new, block)).collect()
            } else {
                Vec::new()
            },
            soft: (scene
                .blurs
                .iter()
                .map(|blur| if blur.films(Some(&shot.id)) { short(softness(blur, time)) } else { 0.0 }))
            .chain(stage.falling(time).map(|(_, share)| short(share)))
            .collect(),
        });
    }
    Track { parts, frames }
}

fn names(figure: &Figure, worn: &[Piece]) -> Vec<&'static str> {
    figure.bones.iter().map(|bone| name(bone.part)).chain(worn.iter().map(cloth)).collect()
}

fn body(figure: &Figure, worn: &[Piece]) -> Vec<f32> {
    let bones =
        figure.bones.iter().map(|&Bone { from, to, from_radius, to_radius, .. }| (from, from_radius, to, to_radius));
    let worn = worn.iter().map(|piece| (piece.from, piece.from_radius, piece.to, piece.to_radius));
    let parts =
        bones.chain(worn).flat_map(|(from, low, to, high)| flat(&[from]).chain([low]).chain(flat(&[to])).chain([high]));
    parts.map(short).collect()
}

fn hem(figure: &Figure, person: &Performer) -> Vec<f32> {
    let hoops = skirt(figure, person.wears.cut);
    if hoops.is_empty() {
        return Vec::new();
    }
    let right = right_of(figure.facing);
    let hoops = hoops.iter().flat_map(|hoop| flat(&[hoop.middle]).chain([hoop.wide, hoop.deep]));
    [right.x, right.y].into_iter().chain(hoops).map(short).collect()
}

fn thing(prop: &Prop, whole: Option<&Prop>, solid: &Solid) -> Vec<f32> {
    let breaks = |prop: &Prop| prop.body.as_ref().is_some_and(|body| body.breaks.is_some());
    // What is on something that breaks goes into its heap.
    let changes = prop.moves.iter().any(|key| key.size.is_some() || key.shine.is_some())
        || breaks(prop)
        || (prop.body.is_none() && whole.is_some_and(breaks));
    let more = changes.then(|| flat(&[solid.size]).chain([short(solid.shine)]));
    flat(&[solid.centre, solid.axes[0], solid.axes[1], solid.axes[2]]).chain(more.into_iter().flatten()).collect()
}

fn block(loose: &Loose) -> Vec<f32> {
    let ways = [Vec3::X, Vec3::Y, Vec3::Z].map(|way| loose.turn * way);
    let places = flat(&[loose.centre, loose.size, ways[0], ways[1], ways[2]]);
    // A head that keeps its form: the neck, and the way up from it.
    let head = loose.head.map(|head| flat(&<[Vec3; 2]>::from(head)));
    [short(loose.share), short(loose.front), short(loose.soft)]
        .into_iter()
        .chain(places)
        .chain(head.into_iter().flatten())
        .collect()
}

fn flat(places: &[Vec3]) -> impl Iterator<Item = f32> + use<> {
    places.iter().flat_map(Vec3::to_array).map(short).collect::<Vec<_>>().into_iter()
}

/// To a tenth of a millimetre. To the millimetre, a thing in a hand trembles when the camera is near.
fn short(number: f32) -> f32 {
    (number * 10_000.0).round() / 10_000.0
}

const fn cloth(piece: &Piece) -> &'static str {
    match piece.skin {
        _ if piece.dome => "cap",
        Skin::Hair => "hair",
        Skin::Eyes => "eyes",
        Skin::Legs => "legs",
        Skin::Shoes => "shoes",
        Skin::Top => "top",
        Skin::Bare | Skin::Thing => "bare",
    }
}

const fn name(part: Part) -> &'static str {
    match part {
        Part::Trunk => "trunk",
        Part::Neck => "neck",
        Part::Head => "head",
        Part::Nose => "nose",
        Part::Thigh => "thigh",
        Part::Shin => "shin",
        Part::Foot => "foot",
        Part::Shoulder => "shoulder",
        Part::UpperArm => "upperArm",
        Part::Forearm => "forearm",
        Part::Hand => "hand",
    }
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::{Blur, Key, from_json};

    use super::track;

    #[test]
    fn a_fast_turn_has_at_least_one_sample_per_delivered_frame() {
        let scene = from_json(
            br#"{
            "version":1,"id":"move","fps":48,"props":[{"id":"post","at":[0,0],"size":[1,1,2]}],
            "shots":[{"id":"fast","from":0,"seconds":1,"of":"post","size":"wide","lens":36,
            "rig":{"base":{"kind":"subject"},"cues":[{"kind":"orbit","degrees":720,"ease":"linear"}]}}]
        }"#,
        )
        .unwrap();
        let track = track(&scene, &Stage::new(&scene), &scene.shots[0]);
        assert_eq!(track.frames.len(), 49);
        assert!(track.frames[0].camera[1] * track.frames[12].camera[1] < 0.0);
        assert!(crate::desk(&scene).shots[0].rig.as_ref().unwrap().contains("orbit 720°"));
    }

    #[test]
    fn a_track_holds_everybody_from_the_first_to_the_last_second() {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let stage = Stage::new(&scene);
        let shot = &scene.shots[0];
        let track = track(&scene, &stage, shot);
        let last = track.frames.last().unwrap();
        assert_eq!((last.camera.len(), last.people.len(), last.props.len()), (10, scene.cast.len(), scene.props.len()));
        assert!(last.people.iter().zip(&track.parts).all(|(bones, parts)| bones.len() == parts.len() * 8));
        assert!(track.parts[0].contains(&"eyes") && track.parts[0].contains(&"cap"));
        assert_eq!(last.skirts.len(), scene.cast.len());
        let ends = stage.at(shot.from + shot.seconds);
        assert!((ends.people[0].bones[0].from.x - last.people[0][0]).abs() < 0.01);
    }

    #[test]
    fn a_thing_that_changes_says_its_size_and_its_shine() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let from = scene.shots[0].from;
        let end = from + scene.shots[0].seconds;
        let key = |time, wide, shine| Key { time, size: Some([wide; 3]), shine: Some(shine), ..Key::default() };
        scene.props[0].moves = vec![key(from, 1.0, 0.0), key(end, 2.0, 1.0)];
        let track = track(&scene, &Stage::new(&scene), &scene.shots[0]);
        let more = |frame: &super::Frame| frame.props[0][12..].to_vec();
        assert_eq!(more(&track.frames[0]), [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(more(track.frames.last().unwrap()), [2.0, 2.0, 2.0, 1.0]);
        assert!(track.frames.iter().all(|frame| frame.props[1].len() == 12));
    }

    #[test]
    fn a_track_says_how_soft_everything_is() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let shot = scene.shots[0].clone();
        let sharp = track(&scene, &Stage::new(&scene), &shot);
        assert!(sharp.frames.iter().all(|frame| frame.loose.is_empty() && frame.soft.is_empty()));

        let (start, of) = (shot.from + shot.seconds - 0.5, vec![scene.cast[0].id.clone()]);
        let does = "the table goes over".to_owned();
        scene.blurs = vec![Blur {
            of,
            start,
            end: start + 9.0,
            ease: 0.5,
            amount: 0.8,
            head: false,
            tall: None,
            shot: None,
            does,
        }];
        let track = track(&scene, &Stage::new(&scene), &shot);
        let (first, last) = (&track.frames[0], track.frames.last().unwrap());
        assert!(first.loose.is_empty() && first.soft == [0.0]);
        assert_eq!(last.soft, [0.8]);
        assert_eq!((last.loose[0].len(), last.loose[1].len()), (18, 0));
        assert!((last.loose[0][0] - 0.8).abs() < 1e-6);
    }
}
