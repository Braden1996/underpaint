//! How soft things are in the guide film, moment by moment.

use block_in_schema::{Blur, Likeness, Scene};
use glam::{Mat3, Quat, Vec2, Vec3};

use crate::body::{Figure, Loose, Marks};
use crate::stage::Stage;
use crate::time::{lerp, smooth};

/// The body under a sharp head: across and from back to front, for each metre of the height.
const BUST: Vec2 = Vec2::new(0.3, 0.18);

/// Things that are soft together at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Haze {
    /// Nobody is the whole picture.
    pub of: Vec<String>,
    /// From 0 to 1.
    pub share: f32,
    /// Whether it is one thing that falls, and not a group of the scene.
    pub falls: bool,
}

/// How soft this blur is at one moment, from 0 to 1.
pub fn softness(blur: &Blur, time: f32) -> f32 {
    let ease = blur.ease.max(0.01);
    let comes = smooth((time - blur.start + ease) / ease);
    let goes = 1.0 - smooth((time - blur.end) / ease);
    comes * goes * blur.amount.clamp(0.0, 1.0)
}

/// These names, and those of all that stands on them or hangs from them.
fn whole(scene: &Scene, of: &[String]) -> Vec<String> {
    let mut names = of.to_vec();
    let mut next = 0;
    while let Some(name) = names.get(next).cloned() {
        let on = scene.props.iter().filter(|prop| prop.on.as_ref() == Some(&name));
        let new: Vec<String> = on.map(|prop| prop.id.clone()).filter(|id| !names.contains(id)).collect();
        names.extend(new);
        next += 1;
    }
    names
}

/// Everything that is soft now.
pub(crate) fn hazes(stage: &Stage<'_>, time: f32, shot: Option<&str>) -> Vec<Haze> {
    let scene = stage.scene;
    let here = scene.blurs.iter().filter(|blur| blur.films(shot));
    let told = here.map(|blur| Haze { of: whole(scene, &blur.of), share: softness(blur, time), falls: false });
    let falling =
        stage.falling(time).map(|(name, share)| Haze { of: whole(scene, &[name.to_owned()]), share, falls: true });
    told.chain(falling).filter(|haze| haze.share > 0.0).collect()
}

impl Stage<'_> {
    /// How soft each thing with a weight is now, from 0 to 1, in the order of the scene.
    pub fn falling(&self, time: f32) -> impl Iterator<Item = (&str, f32)> {
        let falls = self.falls.as_deref();
        let bodies = self.scene.props.iter().filter(|prop| prop.body.is_some());
        bodies.map(move |prop| (prop.id.as_str(), falls.map_or(0.0, |falls| falls.soft(&prop.id, time))))
    }
}

/// Seconds before and after a moment through which a soft body is followed, and the steps in each half.
const REACH: f32 = 0.3;
const STEPS: u8 = 4;
/// Metres round the middle of a body that it fills, for each metre of its height.
const GIRTH: f32 = 0.16;

/// The softness from which on a box is all the room that the body passes through. A sharp one fits the body.
const SWEPT: f32 = 0.5;

/// What stands in the place of somebody's solid: a box, a block of room while they are soft, or a soft body under a head.
pub(crate) fn room(
    scene: &Scene,
    figure: &Figure,
    (time, shot): (f32, Option<&str>),
    at: &dyn Fn(f32) -> Figure,
) -> Option<Loose> {
    let shape = scene.likeness(&figure.id, shot);
    let own = scene.blurs.iter().filter(|blur| blur.films(shot) && blur.of.contains(&figure.id));
    // A shape that somebody asked for stays as it is, and only its edge goes soft. Shoulders are soft in every close-up.
    let own = own.filter(|blur| softness(blur, time) > 0.0 && (shape != Some(Likeness::Blob) || blur.head));
    let blur = own.max_by(|a, b| softness(a, time).total_cmp(&softness(b, time)));
    let soft = blur.map_or(0.0, |blur| softness(blur, time));
    match shape {
        Some(Likeness::Body) => None,
        Some(Likeness::Box) => Some(boxed(figure, blur, soft, &|away| at(time + away))),
        // Whoever asks for a blob gets one in a stunt too.
        None if figure.loose.is_some() => figure.loose,
        Some(Likeness::Blob) | None => {
            let blur = blur?;
            if blur.head {
                return Some(bust(figure, soft));
            }
            // The way ahead is that of the whole moment, so the block keeps its sides.
            let (centre, size, turn) = block(figure, at(blur.start).facing, REACH, &|away| at(time + away));
            let (centre, size) = lower(centre, size, blur.tall.unwrap_or(f32::INFINITY));
            Some(Loose { share: soft, soft, centre, size, front: 1.0, turn, head: None })
        }
    }
}

/// The box of somebody who is one for a whole shot. It turns with them, grows with what is soft, and becomes the room of a stunt.
fn boxed(figure: &Figure, blur: Option<&Blur>, soft: f32, at: &dyn Fn(f32) -> Figure) -> Loose {
    let reach = REACH * (soft / SWEPT).min(1.0);
    let (centre, size, turn) = block(figure, figure.facing, reach, at);
    let tall = blur.and_then(|blur| blur.tall).filter(|tall| *tall < size.z);
    let most = blur.map_or(1.0, |blur| blur.amount.max(0.01));
    let (centre, size) = lower(centre, size, tall.map_or(size.z, |tall| lerp(size.z, tall, soft / most)));
    let still = Loose { share: 1.0, soft, centre, size, front: 1.0, turn, head: None };
    figure.loose.map_or(still, |stunt| Loose {
        share: 1.0,
        soft: soft.max(stunt.soft),
        centre: centre.lerp(stunt.centre, stunt.share),
        size: size.lerp(stunt.size, stunt.share),
        front: lerp(1.0, stunt.front, stunt.share),
        turn: turn.slerp(stunt.turn, stunt.share),
        head: None,
    })
}

/// The same block, no higher than this, on the same ground.
fn lower(centre: Vec3, size: Vec3, tall: f32) -> (Vec3, Vec3) {
    let high = size.z.min(tall);
    (centre.with_z(centre.z - (size.z - high) / 2.0), size.with_z(high))
}

/// The middle, the size and the way of the upright block round a body, with all that it passes through in so many seconds before
/// and after. It does not tip over with the body, because a block that does is filmed as a person who tips over like a post.
fn block(figure: &Figure, facing: f32, reach: f32, at: &dyn Fn(f32) -> Figure) -> (Vec3, Vec3, Quat) {
    let turn = Quat::from_rotation_z(-facing.to_radians());
    let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    let girth = GIRTH * figure.height * figure.wide;
    let mut hold = |body: &Figure| {
        let Marks { crown, feet, waist, .. } = body.marks;
        for place in [crown, waist, feet] {
            let place = turn.inverse() * place;
            low = low.min(place - Vec3::new(girth, girth, 0.0));
            high = high.max(place + Vec3::new(girth, girth, 0.0));
        }
        // The block of somebody who hangs goes up to the edge, or they float below it.
        for hand in body.hands.into_iter().filter(|hand| hand.z > body.marks.crown.z) {
            high.z = high.z.max(hand.z);
        }
    };
    hold(figure);
    if reach > 0.0 {
        for step in (0..=2 * STEPS).filter(|step| *step != STEPS) {
            hold(&at((f32::from(step) / f32::from(STEPS) - 1.0) * reach));
        }
    }
    // Somebody who lies flat still has a depth.
    let size = (high - low).max(Vec3::new(0.0, 0.0, 2.0 * girth));
    (turn * low.midpoint(high).with_z(low.z + size.z / 2.0), size, turn)
}

/// The body of somebody close to the camera, from the feet to the neck. The head above it says where they look.
fn bust(figure: &Figure, share: f32) -> Loose {
    let marks = &figure.marks;
    let neck = marks.shoulders.lerp(marks.chin, 0.4);
    let up = (marks.crown - marks.waist).normalize_or(Vec3::Z);
    let right = figure.chest.cross(up).normalize_or(up.any_orthonormal_vector());
    let turn = Quat::from_mat3(&Mat3::from_cols(right, up.cross(right), up));
    let size = (BUST * figure.height * figure.wide).extend((neck - marks.feet).length());
    Loose { share, soft: share, centre: marks.feet.midpoint(neck), size, front: 1.0, turn, head: Some((neck, up)) }
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Scene, from_json};

    use crate::Stage;

    /// A cart with a lamp on it, and somebody who runs past, soft from 2 to 3 seconds.
    fn scene() -> Scene {
        let text = r#"{ "version": 1, "id": "cart", "fps": 24,
            "props": [ { "id": "cart", "at": [2, 4], "size": [1, 2, 1] }, { "id": "lamp", "on": "cart", "at": [0, 0], "size": [0.2, 0.2, 0.3] } ],
            "cast": [ { "id": "red", "height": 1.7, "at": [0, 0], "facing": 0,
                "actions": [ { "kind": "walk", "to": [0, 14], "pace": "run", "start": 0, "end": 5 } ] } ],
            "blurs": [ { "of": ["red", "cart"], "start": 2, "end": 3, "amount": 0.8, "does": "the cart goes over, and she jumps it" },
                { "start": 2.5, "end": 2.6, "amount": 0.4, "does": "dust" } ] }"#;
        from_json(text.as_bytes()).unwrap()
    }

    #[test]
    fn softness_comes_and_goes_without_a_jump() {
        let scene = scene();
        let stage = Stage::new(&scene);
        let share = |time: f32| stage.at(time).people[0].loose.map_or(0.0, |loose| loose.share);
        assert!(share(1.4) <= 0.0 && share(3.6) <= 0.0);
        assert!((share(2.0) - 0.8).abs() < 1e-3 && (share(3.0) - 0.8).abs() < 1e-3);
        let mut last = share(1.4);
        for step in 1_u8..=55 {
            let now = share(f32::from(step).mul_add(0.04, 1.4));
            assert!((now - last).abs() < 0.11, "{step}: {last} to {now}");
            last = now;
        }
    }

    #[test]
    fn a_group_is_as_soft_as_one_and_takes_along_what_stands_on_it() {
        let scene = scene();
        let moment = Stage::new(&scene).at(2.2);
        assert_eq!(moment.hazes[0].of, ["red", "cart", "lamp"]);
        assert!(moment.people[0].loose.is_some_and(|loose| (loose.share - moment.hazes[0].share).abs() < 1e-6));
        // The whole picture is a second layer over them.
        assert!(moment.hazes[1].of.is_empty() && moment.hazes[1].share < moment.hazes[0].share);
    }

    #[test]
    fn a_soft_body_fills_the_room_of_its_move_and_does_not_tip_over() {
        let text = r#"{ "version": 1, "id": "tips", "fps": 24,
            "props": [ { "id": "board", "at": [0, 0], "size": [1, 1, 0.1], "moves": [ { "time": 1, "tilt": [0, 0] }, { "time": 1.6, "tilt": [80, 0] } ] } ],
            "cast": [ { "id": "blue", "height": 1.7, "at": [0, 0], "facing": 0, "on": "board" } ],
            "shots": [ { "id": "sees", "from": 0, "seconds": 3, "of": "blue", "size": "full", "lens": 35 },
                { "id": "again", "from": 0, "seconds": 3, "of": "blue", "size": "wide", "lens": 35 } ],
            "blurs": [ { "of": ["blue"], "start": 1, "end": 1.6, "amount": 1, "tall": 1.2, "shot": "sees", "does": "falls" } ] }"#;
        let scene: Scene = from_json(text.as_bytes()).unwrap();
        let stage = Stage::new(&scene);
        let loose = |shot: usize, time: f32| stage.filmed(&scene.shots[shot], time).people[0].loose;
        let block = loose(0, 1.3).unwrap();
        assert!((block.turn * glam::Vec3::Z).z > 0.999, "{block:?}");
        assert!(block.size.z <= 1.2 + 1e-4 && block.size.x.max(block.size.y) > 1.0, "{block:?}");
        // Another camera on the same seconds, and the stage itself, know nothing of it.
        assert!(loose(1, 1.3).is_none() && stage.at(1.3).people[0].loose.is_none());
        assert_eq!(stage.filmed(&scene.shots[1], 1.3).hazes, []);
    }

    #[test]
    fn a_head_keeps_its_place_above_a_soft_body() {
        let mut scene = scene();
        scene.blurs[0].head = true;
        let stage = Stage::new(&scene);
        let person = &stage.at(2.5).people[0];
        let (neck, up) = person.loose.and_then(|loose| loose.head).unwrap();
        let above = |place: glam::Vec3| (place - neck).dot(up);
        assert!(above(person.marks.crown) > 0.15 && above(person.marks.shoulders) < 0.0, "{person:?}");
    }
}
