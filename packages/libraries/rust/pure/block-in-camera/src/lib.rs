//! From shot words to a camera.
//!
//! The distance is worked out and not guessed: a size says which part of the body fills which
//! share of the picture, and the lens then leaves one place to stand.

mod bases;
mod group;
#[cfg(test)]
mod rehearsal;
mod rig;
#[cfg(test)]
mod simulation;
mod travel;
mod view;
mod words;

pub use view::View;
pub use words::{Span, span};

use block_in_motion::{Figure, Moment, Solid, Stage, bearing_of, forward, glide, lerp, smooth};
use block_in_schema::{Move, Operator, Shot, Size};
use glam::Vec3;

/// How the camera follows somebody who moves.
struct Follow {
    travels: bool,
    turns: bool,
    /// Seconds over which movement is smoothed out.
    calm: f32,
    /// Degrees of sway on a 50 mm lens.
    sway: f32,
}

const fn follow(operator: Operator) -> Follow {
    let (travels, turns, calm, sway) = match operator {
        Operator::Locked => (false, false, 0.0, 0.0),
        Operator::Tripod => (false, true, 0.35, 0.0),
        Operator::Dolly => (true, true, 0.45, 0.0),
        Operator::Steadicam => (true, true, 0.28, 0.12),
        Operator::Handheld => (true, true, 0.16, 0.55),
    };
    Follow { travels, turns, calm, sway }
}

/// What the shot moves change, as the shot goes on.
#[derive(Clone, Copy)]
struct Change {
    distance: f32,
    lens: f32,
    turn: f32,
    rise: f32,
}

/// The camera of one shot at one second of the scene. `aspect` is width over height. Nothing
/// comes back if the subject is not in the scene.
pub fn view(stage: &Stage<'_>, shot: &Shot, time: f32, aspect: f32) -> Option<View> {
    if let Some(rig) = &shot.rig {
        return rig::solve(stage, shot, rig, time, aspect);
    }
    if !shot.path.is_empty() {
        return along(stage, shot, time, aspect);
    }
    let (eye, at, lens, roll) = setup(stage, shot, time, aspect)?;
    let sway = sway(time, follow(shot.operator).sway * 50.0 / lens);
    Some(View::new(eye, at, lens, aspect, roll).turned(sway))
}

fn setup(stage: &Stage<'_>, shot: &Shot, time: f32, aspect: f32) -> Option<(Vec3, Vec3, f32, f32)> {
    let mut follow = follow(shot.operator);
    // A camera that leads or chases goes along, whoever holds it.
    let travels = travel::goes(shot).is_some();
    if travels {
        (follow.travels, follow.turns, follow.calm) = (true, true, follow.calm.max(0.16));
    }
    let middle = shot.seconds.mul_add(0.5, shot.from);
    // A camera that stays in one place is set up for the middle of its shot.
    let stand = if follow.travels { time } else { middle };
    let looks = if follow.turns { time } else { middle };
    let set = subject(&stage.at(middle), shot)?;
    let change = changes(&shot.moves, smooth((time - shot.from) / shot.seconds.max(1e-3)));

    let base = calm(stage, shot, stand, follow.calm)?;
    let aim = calm(stage, shot, looks, follow.calm)?;
    // A whole body that falls or gets up stays in the picture of a camera that cannot follow it.
    let mid = if follow.turns { None } else { reach(stage, shot) };
    let (base, aim) = (base.raised(mid), aim.raised(mid));
    let lens = shot.lens * change.lens;
    let distance = (base.tall / base.share * aspect * shot.lens / 36.0).max(0.35) * change.distance;
    let over = shot.over.as_ref().and_then(|name| shoulder(&stage.at(stand), name, base.centre, shot, distance));
    let (way, distance) = over.map_or_else(
        || (forward(set.facing + words::side(shot.side) + change.turn), distance),
        |over| (forward(over.bearing + change.turn), over.distance),
    );
    let (rise, roll) = words::angle(shot.angle);
    let (up, flat) = libm::sincosf((rise + change.rise).to_radians());
    let mut eye = base.centre + (way * flat + Vec3::Z * up) * distance;
    if travels {
        let way = travel::away(stage, shot, stand, distance * flat, set.facing)?;
        eye = base.centre + way + Vec3::Z * (up * distance);
    }
    if let Some(over) = over {
        eye.z = eye.z.max(over.height);
    }
    eye.z = eye.z.max(0.12);
    Some((eye, aim.centre, lens, roll))
}

/// The camera of a shot that has a way of its own.
fn along(stage: &Stage<'_>, shot: &Shot, time: f32, aspect: f32) -> Option<View> {
    // The shot is still about somebody, and they have to be in the scene.
    subject(&stage.at(time), shot)?;
    let keys = || shot.path.iter();
    let eye = glide(keys().map(|key| (key.time, key.eye)), time)?;
    let at = glide(keys().map(|key| (key.time, key.at)), time)?;
    let lens = glide(keys().filter_map(|key| Some((key.time, [key.lens?]))), time).map_or(shot.lens, |[lens]| lens);
    let roll = glide(keys().filter_map(|key| Some((key.time, [key.roll?]))), time).map_or(0.0, |[roll]| roll);
    let sway = sway(time, follow(shot.operator).sway * 50.0 / lens);
    Some(View::new(eye.into(), at.into(), lens, aspect, roll).turned(sway))
}

/// Where a camera stands to look past somebody.
#[derive(Clone, Copy)]
struct Over {
    /// The way from the subject to the camera.
    bearing: f32,
    distance: f32,
    height: f32,
}

/// Half the width of a head with its hair, and some air beside it, in metres.
const HEAD: f32 = 0.15;
/// The same for a trunk with its arm, which is what stands in the way of somebody who sits.
const TRUNK: f32 = 0.3;

/// The shoulder is always in the picture and never in front of the face: the lens says how wide
/// the picture is where that person stands, and their head goes beside its middle.
fn shoulder(moment: &Moment, name: &str, subject: Vec3, shot: &Shot, wanted: f32) -> Option<Over> {
    let person = moment.people.iter().find(|person| person.id == name)?;
    let line = (person.marks.eyes - subject).truncate();
    let apart = line.length().max(0.3);
    // Behind a shoulder the camera cannot come closer than that shoulder. A long lens needs more room.
    let distance = wanted.max(apart + 0.55_f32.max(shot.lens * 0.011));
    let wide = (distance - apart) * 18.0 / shot.lens;
    // Set up at a steady height above the actor's floor. Following the live eyes
    // would let a nod move the camera and change the background at a cut.
    let floor = person.place.z;
    let height = floor + person.height.mul_add(0.9, 0.06);
    // How high the camera looks past that person: over the shoulder, or beside the ribs.
    let past = lerp(height.max(subject.z), subject.z, (distance - apart) / distance) - floor;
    let half = lerp(TRUNK, HEAD, smooth((past - 0.72 * person.height) / (0.1 * person.height)));
    let aside = libm::asinf((wide.mul_add(0.3, half) / apart).min(0.9)).to_degrees();
    // The subject's right is clockwise from the front.
    let hand: f32 = if words::side(shot.side) > 0.0 { 1.0 } else { -1.0 };
    Some(Over { bearing: hand.mul_add(aside, bearing_of(line)), distance, height })
}

struct Framed {
    centre: Vec3,
    tall: f32,
    share: f32,
    facing: f32,
}

impl Framed {
    fn raised(mut self, to: Option<f32>) -> Self {
        self.centre.z = to.unwrap_or(self.centre.z);
        self
    }
}

/// Halfway between the lowest and the highest that a person gets in a shot of their whole body.
fn reach(stage: &Stage<'_>, shot: &Shot) -> Option<f32> {
    if !matches!(shot.size, Size::Full | Size::Wide | Size::Establishing) {
        return None;
    }
    let mut ends: Option<(f32, f32)> = None;
    for look in 0..9_u8 {
        let moment = stage.at(f32::from(look).mul_add(shot.seconds / 8.0, shot.from));
        let person = moment.people.iter().find(|person| person.id == shot.of)?;
        let (low, high) = (person.marks.feet.z, person.marks.crown.z);
        let (low, high) = (low.min(high), low.max(high));
        ends = Some(ends.map_or((low, high), |(least, most)| (least.min(low), most.max(high))));
    }
    ends.map(|(least, most)| least.midpoint(most))
}

fn subject(moment: &Moment, shot: &Shot) -> Option<Framed> {
    let span = span(shot.size);
    let person = moment.people.iter().find(|person| person.id == shot.of);
    let thing = || moment.props.iter().find(|prop| prop.id == shot.of);
    let mut framed =
        person.map(|person| framed_person(person, &span, shot)).or_else(|| Some(framed_thing(thing()?, &span)))?;
    let other = shot.toward.as_ref().and_then(|name| whereabouts(moment, name));
    let way = other.map(|place| (place - framed.centre).truncate());
    if let Some(way) = way.filter(|way| way.length() > 0.05) {
        framed.facing = bearing_of(way);
    }
    Some(framed)
}

fn whereabouts(moment: &Moment, name: &str) -> Option<Vec3> {
    let person = moment.people.iter().find(|person| person.id == name).map(|person| person.marks.chest);
    person.or_else(|| moment.props.iter().find(|prop| prop.id == name).map(|prop| prop.centre))
}

fn framed_person(person: &Figure, span: &Span, shot: &Shot) -> Framed {
    let (low, high) = words::ends(shot.size, &person.marks);
    // The height of a standing person, so that a bent knee does not move the camera.
    Framed { centre: low.midpoint(high), tall: span.body * person.height, share: span.share, facing: person.facing }
}

fn framed_thing(thing: &Solid, span: &Span) -> Framed {
    Framed { centre: thing.centre, tall: thing.size.max_element(), share: span.thing, facing: thing.facing }
}

/// The subject, averaged over the seconds round a moment, so that a step does not shake the picture.
fn calm(stage: &Stage<'_>, shot: &Shot, time: f32, seconds: f32) -> Option<Framed> {
    let mut whole = subject(&stage.at(time), shot)?;
    if seconds > 0.0 {
        let mut sum = Vec3::ZERO;
        for share in [-1.0_f32, -0.5, 0.0, 0.5, 1.0] {
            // What happens after the cut must not pull the camera.
            let near = share.mul_add(seconds, time).clamp(shot.from, shot.from + shot.seconds.max(0.01) - 0.005);
            sum += subject(&stage.at(near), shot)?.centre;
        }
        whole.centre = sum / 5.0;
    }
    Some(whole)
}

fn changes(moves: &[Move], share: f32) -> Change {
    let mut change = Change { distance: 1.0, lens: 1.0, turn: 0.0, rise: 0.0 };
    for one in moves {
        match one {
            Move::Lead | Move::Chase => {}
            Move::PushIn => change.distance *= lerp(1.0, 0.75, share),
            Move::PullOut => change.distance *= lerp(1.0, 1.33, share),
            // Clockwise from above is to the camera's left when it looks at the middle.
            Move::OrbitLeft => change.turn += 35.0 * share,
            Move::OrbitRight => change.turn -= 35.0 * share,
            Move::CraneUp => change.rise += 22.0 * share,
            Move::CraneDown => change.rise -= 22.0 * share,
            Move::ZoomIn => change.lens *= lerp(1.0, 1.33, share),
            Move::ZoomOut => change.lens *= lerp(1.0, 0.75, share),
            Move::DollyZoom => {
                let near = lerp(1.0, 0.6, share);
                change.distance *= near;
                change.lens *= near;
            }
        }
    }
    change
}

/// Degrees left and up. Waves whose lengths never line up look like a hand and not like a machine.
fn sway(time: f32, amount: f32) -> (f32, f32) {
    let wave = |speed: f32, offset: f32| libm::sinf(speed.mul_add(time, offset));
    let across = 0.6 * wave(1.7, 0.0) + 0.3 * wave(3.9, 1.3) + 0.1 * wave(9.1, 4.0);
    let up = 0.6 * wave(2.1, 2.0) + 0.3 * wave(4.7, 0.4) + 0.1 * wave(8.3, 1.0);
    (across * amount, up * amount)
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::{Action, Scene, from_json};

    use super::view;

    #[test]
    fn a_medium_shot_is_filled_by_the_upper_body() {
        let scene = from_json(&std::fs::read("../../../../../examples/gate.scene.json").unwrap()).unwrap();
        let stage = Stage::new(&scene);
        let shot = scene.shots.iter().find(|shot| shot.id == "guard-waits").unwrap();
        let camera = view(&stage, shot, 8.0, 2.39).unwrap();
        let moment = stage.at(8.0);
        let guard = moment.people.iter().find(|person| person.id == "guard").unwrap();
        let share = (camera.project(guard.marks.crown).y - camera.project(guard.marks.waist).y) / 2.0;
        assert!((share - 0.82).abs() < 0.03, "{share}");
    }

    #[test]
    fn raising_a_conversation_preserves_the_view_past_a_shoulder() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let mut shot = scene.shots.iter().find(|shot| shot.id == "denies").unwrap().clone();
        shot.over = Some("wren".to_owned());
        assert_ne!(shot.of, "wren");
        let camera = |scene: &Scene| view(&Stage::new(scene), &shot, 9.0, 2.39).unwrap();
        let before = camera(&scene);
        for person in &mut scene.cast {
            person.lift += 12.0;
        }
        for prop in &mut scene.props {
            if prop.on.is_none() {
                prop.lift += 12.0;
            }
        }
        let after = camera(&scene);
        assert!(after.eye.distance(before.eye + glam::Vec3::Z * 12.0) < 0.001);
        assert!(after.ahead.distance(before.ahead) < 0.001);
    }

    #[test]
    fn toward_somebody_holds_when_the_subject_looks_away() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let shot = scene.shots.iter_mut().find(|shot| shot.id == "denies").unwrap();
        (shot.over, shot.toward) = (None, Some("wren".to_owned()));
        let shot = shot.clone();
        let eye = |scene: &Scene| view(&Stage::new(scene), &shot, 9.0, 2.39).unwrap().eye;
        let before = eye(&scene);
        let osric = scene.cast.iter_mut().find(|person| person.id == "osric").unwrap();
        osric.actions.retain(|action| !matches!(action, Action::Look { .. }));
        osric.actions.push(Action::Turn { to: 0.0, start: 7.5, how: None });
        assert!((eye(&scene) - before).length() < 0.3, "{before} {}", eye(&scene));
    }
}
