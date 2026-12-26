//! How much happens to one person: balance, sudden changes of speed, and what comes near.

use block_in_motion::{Bone, Figure, Part};
use block_in_schema::{Action, Performer, Pose, Spot, Stunt};
use glam::Vec3;

use super::Look;
use super::curve::{calm, either, near, ramp, settled, speeds, swings, turns};
use super::thing::Thing;

/// Metres in a second for each second, over five looks. A run starts with 8.
const PUSH: (f32, f32) = (5.0, 18.0);
/// Degrees from upright. A run leans 20.
const LEAN: (f32, f32) = (30.0, 80.0);
/// Degrees that the trunk turns within three quarters of a second. Who lies or rides in one pose turns none.
const SWING: (f32, f32) = (20.0, 60.0);
/// Metres that the hips come nearer to the feet, for each metre of the person.
const DROP: (f32, f32) = (0.16, 0.3);
/// Degrees in a second that the trunk turns.
const WHIRL: (f32, f32) = (80.0, 300.0);
/// Metres in a second at which somebody is on their way, and at which something near them is a danger.
const GOES: (f32, f32) = (0.7, 3.0);
const DANGER: (f32, f32) = (2.5, 8.0);
/// Metres from the middle of a body to what comes near.
const NEAR: (f32, f32) = (0.6, 3.0);
/// How much a move counts that the scene names. The grey body hardly shows it.
const NAMED: f32 = 0.7;
/// Degrees from upright at which a straight body is a plank that somebody tipped, and those at which it lies.
const PLANK: (f32, f32) = (30.0, 42.0);
const LIES: (f32, f32) = (76.0, 86.0);
/// Degrees between the legs and the trunk. A real body bends at the hips before it leans that far.
const BENT: (f32, f32) = (12.0, 30.0);
/// How much a plank counts.
const GUESS: f32 = 0.7;
/// Seconds in which a move that is named begins and ends.
const ROUND: f32 = 0.2;

/// Why it is hard to show somebody as a solid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Why {
    Balance,
    Push,
    Whirl,
    Danger,
    Named,
    Plank,
}

impl Why {
    pub(super) const fn words(self) -> &'static str {
        match self {
            Self::Balance => "the body tips over or drops low",
            Self::Push => "the body changes its speed at once",
            Self::Whirl => "the body whirls round",
            Self::Danger => "something fast comes close",
            Self::Plank => "the body leans like a plank, and nobody holds themselves so. The pose is a guess",
            Self::Named => "the scene names a move that is more than the solid shows",
        }
    }
}

/// The score at each look, and its strongest reason.
pub(super) fn body(
    person: &Performer,
    (index, cast): (usize, &[Performer]),
    looks: &[Look],
    things: &[Thing<'_>],
    downs: &[Vec3],
) -> Vec<(f32, Why)> {
    let figures: Vec<&Figure> = looks.iter().filter_map(|look| look.moment.people.get(index)).collect();
    if figures.len() != looks.len() {
        return Vec::new();
    }
    let middles: Vec<Vec3> = figures.iter().map(|one| one.marks.waist.midpoint(one.marks.shoulders)).collect();
    let trunks: Vec<Vec3> =
        figures.iter().map(|one| (one.marks.shoulders - one.marks.waist).normalize_or(Vec3::Z)).collect();
    let paces = speeds(&settled(&middles, 1));
    let pushes: Vec<f32> = speeds(&settled(&paces, 2)).iter().map(|push| push.length()).collect();
    let whirls = calm(&turns(&trunks), 2);
    let tips = swings(&trunks, 9);
    let hips: Vec<f32> = figures.iter().map(|one| above_feet(one) / one.height.max(0.1)).collect();
    let threats = threats(&middles, looks, things);

    let mut scores = Vec::with_capacity(looks.len());
    let mut reasons = Vec::with_capacity(looks.len());
    for (at, look) in looks.iter().enumerate() {
        let lean = trunks[at].angle_between(Vec3::Z).to_degrees();
        let goes = ramp(paces[at].length(), GOES.0, GOES.1).max(ramp(whirls[at], 40.0, 150.0));
        let tip = ramp(lean, LEAN.0, LEAN.1) * 0.8_f32.mul_add(ramp(tips[at], SWING.0, SWING.1), 0.2);
        let drop = near(&hips, at, 9).iter().copied().fold(0.0, f32::max) - hips[at];
        // Somebody on a horse goes with the horse, and that has a score of its own.
        let own = if rides(person, look.time) { 0.0 } else { 1.0 };
        let shares = [
            (own * goes * either(&[tip, ramp(drop, DROP.0, DROP.1)]), Why::Balance),
            (own * 0.6 * ramp(pushes[at], PUSH.0, PUSH.1), Why::Push),
            (own * 0.7 * ramp(whirls[at], WHIRL.0, WHIRL.1), Why::Whirl),
            (own * 0.7 * threats[at], Why::Danger),
            (named(person, cast, look.time), Why::Named),
            (own * plank(figures[at], trunks[at], downs[at]), Why::Plank),
        ];
        let shown = if look.shows(middles[at], 1.3) { 1.0 } else { 0.0 };
        scores.push(shown * either(&shares.map(|(share, _)| share)));
        reasons.push(shares.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).map_or(Why::Push, |(_, why)| why));
    }
    calm(&scores, 2).into_iter().zip(reasons).collect()
}

/// How much somebody stands there like a plank that was tipped over, from 0 to 1.
fn plank(figure: &Figure, trunk: Vec3, down: Vec3) -> f32 {
    let legs = (figure.marks.waist - figure.marks.feet).normalize_or(trunk);
    let lean = legs.angle_between(-down).to_degrees();
    let bent = legs.angle_between(trunk).to_degrees();
    GUESS * ramp(lean, PLANK.0, PLANK.1) * (1.0 - ramp(lean, LIES.0, LIES.1)) * (1.0 - ramp(bent, BENT.0, BENT.1))
}

/// Metres from the lower foot up to the hips.
fn above_feet(figure: &Figure) -> f32 {
    let feet = figure.bones.iter().filter(|bone| bone.part == Part::Foot);
    let lowest = feet.map(|Bone { from, to, .. }| from.z.min(to.z)).fold(f32::INFINITY, f32::min);
    if lowest.is_finite() { figure.marks.waist.z - lowest } else { 0.0 }
}

/// How dangerous the nearest fast thing is at each look, from 0 to 1.
fn threats(middles: &[Vec3], looks: &[Look], things: &[Thing<'_>]) -> Vec<f32> {
    let mut most = vec![0.0_f32; looks.len()];
    for thing in things {
        for ((share, middle), (solid, speed)) in most.iter_mut().zip(middles).zip(thing.solids.iter().zip(&thing.speed))
        {
            let outside = (solid.local(*middle).abs() - solid.size / 2.0).max(Vec3::ZERO).length();
            *share = share.max(ramp(*speed, DANGER.0, DANGER.1) * (1.0 - ramp(outside, NEAR.0, NEAR.1)));
        }
    }
    most
}

fn rides(person: &Performer, time: f32) -> bool {
    person.actions.iter().any(|action| {
        matches!(action, Action::Pose { pose: Pose::Ride | Pose::Sit, start, end, .. } if *start <= time && time < *end)
    })
}

/// A stumble, somebody who gets low on the run, and all that happens at an edge: the scene names it, and the solid only
/// bends a little. A roll, a slide and a dive are blocks of room by themselves.
fn named(person: &Performer, cast: &[Performer], time: f32) -> f32 {
    let runs = |time: f32| {
        person.actions.iter().any(
            |action| matches!(action, Action::Walk { pace, start, end, .. } if pace.runs() && *start < time && time < *end),
        )
    };
    let moves = person.actions.iter().filter_map(|action| {
        let (Action::Stunt { stunt: Stunt::Stumble, start, end, .. }
        | Action::Pose { pose: Pose::Crouch, start, end, .. }) = action
        else {
            return None;
        };
        (matches!(action, Action::Stunt { .. }) || runs(*start)).then_some((*start, *end))
    });
    let moves = moves.chain(edges(person, cast));
    let share = |(start, end): (f32, f32)| ramp(time, start - ROUND, start) * (1.0 - ramp(time, end, end + ROUND));
    NAMED * moves.map(share).fold(0.0, f32::max)
}

/// Seconds in which somebody comes up over an edge, and in which somebody gets up from the front.
const UP: (f32, f32) = (1.5, 0.9);

/// From when to when somebody hangs, lies at an edge, or is one of two who hold on to each other. A model that sees the
/// legs or the outline of a solid here copies them, also while nobody moves.
fn edges<'a>(person: &'a Performer, cast: &'a [Performer]) -> impl Iterator<Item = (f32, f32)> + 'a {
    let own = person.actions.iter().filter_map(|action| {
        let Action::Pose { pose, on: Some(_), start, end, .. } = action else { return None };
        let up = if *pose == Pose::Hang { UP.0 } else { UP.1 };
        matches!(pose, Pose::Hang | Pose::Prone).then_some((*start, end + up))
    });
    let grips = cast.iter().flat_map(|one| one.actions.iter().map(move |action| (one, action)));
    let grips = grips.filter_map(|(one, action)| {
        let Action::Reach { at, spot: Spot::Wrist, start, end, .. } = action else { return None };
        (one.id == person.id || *at == person.id).then_some((*start, *end))
    });
    own.chain(grips)
}
