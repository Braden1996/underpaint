//! How much happens to a thing: a ceiling that comes down, a wolf that bursts through a door.

use block_in_motion::{Guise, Solid};
use block_in_schema::{Action, Performer, Pose, Prop, Scene};
use glam::Vec3;

use super::Look;
use super::curve::{calm, either, jerks, ramp, settled, speeds, swings, turns};

/// Metres in a second of the end of a thing that moves fastest: from here on it counts, and from here on fully.
const FAST: (f32, f32) = (1.5, 5.0);
/// The same for degrees in a second.
const SPIN: (f32, f32) = (60.0, 300.0);
/// Metres in a second that a speed has to change within a quarter of a second, or the thing goes evenly.
const JERK: (f32, f32) = (1.0, 4.0);
/// Degrees that it has to turn within three quarters of a second.
const SWING: (f32, f32) = (15.0, 60.0);
/// The share that an even flight keeps.
const EVEN: f32 = 0.15;
/// The share of the picture's width from which on a thing is noticed.
const LARGE: (f32, f32) = (0.008, 0.035);

/// One thing over a shot.
pub(super) struct Thing<'a> {
    /// What it is a part of, as the scene names it.
    pub whole: &'a str,
    pub solids: Vec<&'a Solid>,
    /// Metres in a second of its fastest end.
    pub speed: Vec<f32>,
    pub score: Vec<f32>,
}

pub(super) fn things<'a>(scene: &'a Scene, looks: &'a [Look]) -> Vec<Thing<'a>> {
    // What falls by its weight is soft already, and is meant to be sudden.
    let own = |prop: &Prop| block_in_motion::weighed(scene, prop).is_none();
    let all = scene.props.iter().enumerate().filter(|(_, prop)| in_guide(prop) && own(prop));
    all.filter_map(|(index, prop)| {
        let solids: Vec<&Solid> = looks.iter().filter_map(|look| look.moment.props.get(index)).collect();
        // What somebody holds or wears belongs to them. The legs of a wolf are not in the guide where one solid stands for it.
        let worn = |solid: &Solid| scene.cast.iter().any(|one| Some(&one.id) == solid.root.as_ref());
        let left = |solid: &&Solid| worn(solid) || solid.guise == Guise::Covered;
        if solids.len() != looks.len() || solids.first().is_some_and(left) {
            return None;
        }
        let places: Vec<Vec3> = solids.iter().map(|solid| solid.centre).collect();
        if solids.windows(2).all(|two| two[0].centre == two[1].centre && two[0].axes == two[1].axes) {
            return None;
        }
        Some(thing(top(scene, prop), solids, &places, looks))
    })
    .collect()
}

/// Flames and lamps flicker as long as they burn, and an empty form is only a handle for others.
fn in_guide(prop: &Prop) -> bool {
    prop.glow.is_none() && prop.guide.as_ref().is_none_or(|forms| !forms.is_empty())
}

/// What this is a part of: a leg belongs to a wolf. What people stand on is a floor, and no thing of its own.
fn top<'a>(scene: &'a Scene, prop: &'a Prop) -> &'a str {
    let under = |one: &&'a Prop| scene.props.iter().find(|below| one.on.as_ref() == Some(&below.id));
    let floor = |one: &Prop| scene.cast.iter().any(|person| person.on.as_ref() == Some(&one.id) && !rides(person));
    let chain = std::iter::successors(Some(prop), under).take(scene.props.len());
    chain.take_while(|one| !floor(one)).last().map_or(prop.id.as_str(), |one| one.id.as_str())
}

fn rides(person: &Performer) -> bool {
    person.actions.iter().any(|action| matches!(action, Action::Pose { pose: Pose::Ride, .. }))
}

fn thing<'a>(whole: &'a str, solids: Vec<&'a Solid>, places: &[Vec3], looks: &[Look]) -> Thing<'a> {
    let ways = |axis: usize| -> Vec<Vec3> { solids.iter().map(|solid| solid.axes[axis]).collect() };
    let (ahead, up) = (ways(1), ways(2));
    let spins: Vec<f32> = turns(&ahead).into_iter().zip(turns(&up)).map(|(one, other)| one.max(other)).collect();
    let flights = speeds(&settled(places, 1));
    let changes = jerks(&flights, 3).into_iter().zip(swings(&up, 9));
    let news = changes.map(|(jerk, swing)| ramp(jerk, JERK.0, JERK.1).max(ramp(swing, SWING.0, SWING.1)));
    let mut speed = Vec::with_capacity(solids.len());
    let mut score = Vec::with_capacity(solids.len());
    for ((((solid, look), pace), spin), new) in solids.iter().zip(looks).zip(&flights).zip(&spins).zip(news) {
        let end = pace.length() + spin.to_radians() * solid.size.max_element() / 2.0;
        let busy = either(&[ramp(end, FAST.0, FAST.1), 0.6 * ramp(*spin, SPIN.0, SPIN.1)]);
        speed.push(end);
        score.push(busy * EVEN.max(new) * noticed(look, solid));
    }
    Thing { whole, solids, speed, score: calm(&score, 1) }
}

/// From 0 for what is outside the picture or a speck in it, to 1.
fn noticed(look: &Look, solid: &Solid) -> f32 {
    let half = solid.axes[2] * (solid.size.z / 2.0);
    if solid.away || ![-half, Vec3::ZERO, half].iter().any(|to| look.shows(solid.centre + *to, 1.15)) {
        return 0.0;
    }
    let far = look.view.eye.distance(solid.centre).max(0.3);
    // The side of a square as large as its largest face: a beam is not a speck, and a rope is.
    let [wide, deep, high] = solid.size.to_array();
    let face = (wide * deep).max(wide * high).max(deep * high).sqrt();
    ramp(face / far * look.view.lens / 36.0, LARGE.0, LARGE.1)
}
