//! Which moments of the recordings follow each other, so that a body goes the way of the scene.
//!
//! This is motion matching, as games use it, with one change. A game knows only the next second
//! and takes the best moment for now. Here the whole way is known, so the row of moments with
//! the lowest cost over the whole scene is found (Viterbi's method).

use std::sync::LazyLock;

use glam::Vec3;
use underpaint_bank::{Bank, Joint, Pose, RATE, people};

use crate::course::{AHEAD, Course, Way};

/// Beats between two choices.
pub(crate) const HOLD: usize = 4;
/// How many moments are kept at each choice.
const KEPT: usize = 40;
/// Frames of the bank that count as one moment when the best are kept.
const NEAR: usize = 5;
/// How fast a recording may be played.
const SPEEDS: [f32; 4] = [0.9, 1.0, 1.15, 1.3];

/// One moment of the bank, as it can be used.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Moment {
    /// A place in the row of frames.
    pub frame: f32,
    /// The last frame of its recording.
    pub last: usize,
    pub mirrored: bool,
    pub speed: f32,
    /// How far the recording is from the way of the scene after about a second. 1 is far.
    pub astray: f32,
}

impl Moment {
    pub(crate) const fn after(self, beats: usize) -> Self {
        Self { frame: self.speed.mul_add(whole(beats), self.frame), ..self }
    }

    /// Whether two moments are the same place in the same recording.
    pub(crate) fn is(&self, other: &Self) -> bool {
        self.last == other.last && self.mirrored == other.mirrored && (self.frame - other.frame).abs() < 1.5
    }

    /// The pose at this moment, between two frames.
    pub(crate) fn pose(self) -> Pose {
        let (first, share) = self.split();
        let bank = people();
        let (from, to) = (&bank.frames[first].pose, &bank.frames[(first + 1).min(self.last)].pose);
        let pose = Pose(std::array::from_fn(|point| from.0[point].lerp(to.0[point], share)));
        if self.mirrored { pose.mirrored() } else { pose }
    }

    /// Whether the heel and the ball of each foot carry weight.
    pub(crate) fn down(self) -> [[bool; 2]; 2] {
        let (first, share) = self.split();
        let [left, right] = people().frames[if share > 0.5 { (first + 1).min(self.last) } else { first }].down;
        if self.mirrored { [right, left] } else { [left, right] }
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a place in the bank")]
    const fn split(self) -> (usize, f32) {
        let frame = self.frame.clamp(0.0, whole(self.last));
        (frame as usize, frame.fract())
    }
}

/// A count as a number to reckon with.
#[expect(clippy::cast_precision_loss, reason = "the counts here are far below the limit")]
pub(crate) const fn whole(count: usize) -> f32 {
    count as f32
}

/// What decides if one moment can follow another: feet, hands and hips, and how fast they go.
type Shape = [Vec3; 9];

/// Everything about a moment of the bank that is compared.
struct Entry {
    frame: usize,
    last: usize,
    manner: u8,
    /// Whether both feet leave the ground at some moment of the step.
    runs: bool,
    ways: [Scale; SPEEDS.len()],
}

struct Table {
    entries: Vec<Entry>,
    shapes: Vec<Shape>,
}

fn table() -> &'static Table {
    static TABLE: LazyLock<Table> = LazyLock::new(|| Table::new(people()));
    &TABLE
}

impl Table {
    fn new(bank: &Bank) -> Self {
        let shapes = (0..bank.frames.len()).map(|frame| shape(bank, frame)).collect();
        let entries = bank.clips.iter().flat_map(|clip| {
            let end = clip.first + clip.count;
            (clip.first..end.saturating_sub(HOLD * 2)).step_by(3).map(move |frame| Entry {
                frame,
                last: end - 1,
                manner: clip.manner,
                runs: runs(bank, clip.first, frame, end) || (clip.manner == 0 && trots(&bank.frames[frame].pose)),
                ways: SPEEDS.map(|speed| weighed(&way(bank, frame, end - 1, speed), false)),
            })
        });
        Self { entries: entries.collect(), shapes }
    }
}

/// Somebody who walks has both feet on the ground once in every step. Somebody who runs has not.
fn runs(bank: &Bank, first: usize, frame: usize, end: usize) -> bool {
    let near = &bank.frames[frame.saturating_sub(8).max(first)..(frame + 9).min(end)];
    let fast = near.iter().map(|frame| frame.step.length()).sum::<f32>() * RATE > 0.6 * whole(near.len());
    fast && !near.iter().any(|frame| frame.down.iter().all(|foot| foot.contains(&true)))
}

/// The plain walk has long arms. Bent ones are on their way into or out of a run.
fn trots(pose: &Pose) -> bool {
    [0, 1].iter().all(|side| {
        let [shoulder, elbow, wrist] =
            [Joint::Shoulder, Joint::Elbow, Joint::Wrist].map(|joint| pose.pair(joint, *side));
        (elbow - shoulder).normalize_or(Vec3::Z).dot((wrist - elbow).normalize_or(Vec3::Z)) < 0.7
    })
}

fn shape(bank: &Bank, frame: usize) -> Shape {
    let pose = &bank.frames[frame].pose;
    let next = bank.frames.get(frame + 1).map_or(pose, |next| &next.pose);
    let moves = |joint: Joint, side: usize| (next.pair(joint, side) - pose.pair(joint, side)) * (RATE * 0.12);
    [
        pose.pair(Joint::Ankle, 0),
        pose.pair(Joint::Ankle, 1),
        moves(Joint::Ankle, 0),
        moves(Joint::Ankle, 1),
        pose.at(Joint::Hips) * Vec3::new(1.0, 1.0, 2.0),
        pose.pair(Joint::Wrist, 0) * 0.5,
        pose.pair(Joint::Wrist, 1) * 0.5,
        moves(Joint::Wrist, 0) * 0.4,
        moves(Joint::Wrist, 1) * 0.4,
    ]
}

/// The way that a recording goes from one frame on.
fn way(bank: &Bank, frame: usize, last: usize, speed: f32) -> Way {
    let mut way = Way::default();
    let (mut at, mut turned, mut from) = (glam::Vec2::ZERO, 0.0_f32, frame);
    for (seconds, goal) in AHEAD.iter().zip(&mut way) {
        let until = (frame + crate::course::beats(seconds * speed)).min(last);
        for frame in &bank.frames[from..until] {
            let (sin, cos) = libm::sincosf(turned);
            at += glam::Vec2::new(frame.step.x * cos + frame.step.y * sin, frame.step.y * cos - frame.step.x * sin);
            turned += frame.turn.to_radians();
        }
        from = until;
        *goal = [at.x, at.y, turned];
    }
    way
}

/// A way in one row of numbers, each as large as it matters. One square of 1 is about 9
/// centimetres after a second, or 25 degrees.
type Scale = [f32; AHEAD.len() * 3];

fn weighed(way: &Way, mirrored: bool) -> Scale {
    let side = if mirrored { -1.0 } else { 1.0 };
    let mut scale = Scale::default();
    for ((to, [right, ahead, turn]), seconds) in scale.as_chunks_mut::<3>().0.iter_mut().zip(way).zip(AHEAD) {
        let weight = 0.5 / (0.03 + 0.055 * seconds);
        *to = [right * side * weight, ahead * weight, turn * side * (weight * 0.22)];
    }
    scale
}

fn astray(wanted: &Scale, way: &Scale) -> f32 {
    wanted.iter().zip(way).map(|(wanted, way)| (wanted - way) * (wanted - way)).sum()
}

fn unlike(one: &Shape, two: &Shape) -> f32 {
    one.iter().zip(two).map(|(one, two)| one.distance_squared(*two)).sum::<f32>() * 260.0
}

/// What a moment should be like, besides its way.
#[derive(Clone, Copy)]
struct Wish {
    manner: u8,
    runs: bool,
}

/// One moment that is still in the running.
#[derive(Clone, Copy)]
struct Runner {
    moment: Moment,
    /// How far it goes from the way of the scene, alone and with what else speaks against it.
    off: f32,
    astray: f32,
    /// The lowest cost of a row that ends here, and the runner before it in that row.
    cost: f32,
    before: usize,
}

/// The best row of moments for a course, one for every [`HOLD`] beats. `person` keeps two people
/// who do the same from moving as one.
pub(crate) fn choose(course: &Course, manner: u8, person: usize) -> Vec<Moment> {
    let table = table();
    let steps = course.beats.len().div_ceil(HOLD);
    let mut rows: Vec<Vec<Runner>> = Vec::with_capacity(steps);
    for step in 0..steps {
        let way = course.way(step * HOLD);
        let wanted = [false, true].map(|mirrored| weighed(&way, mirrored));
        let wish = Wish { manner, runs: course.at(step * HOLD).runs };
        let mut row = table.best(&wanted, wish, person);
        if let Some(before) = rows.last() {
            row.extend(before.iter().filter_map(|runner| table.go_on(runner.moment, &wanted, wish, person)));
            let ready: Vec<(Moment, Shape, f32)> = before
                .iter()
                .map(|old| {
                    let next = old.moment.after(HOLD);
                    (next, table.shape(next), old.cost)
                })
                .collect();
            for runner in &mut row {
                let start = table.shape(runner.moment);
                let mut best = (0, f32::MAX);
                for (index, (next, shape, cost)) in ready.iter().enumerate() {
                    // The row is in the order of its costs.
                    if *cost >= best.1 {
                        break;
                    }
                    let whole = cost + if next.is(&runner.moment) { 0.0 } else { 0.35 + unlike(shape, &start) };
                    if whole < best.1 {
                        best = (index, whole);
                    }
                }
                (runner.before, runner.cost) = (best.0, best.1 + runner.astray);
            }
        }
        row.sort_by(|a, b| a.cost.total_cmp(&b.cost));
        row.truncate(KEPT * 3 / 2);
        rows.push(row);
    }
    let mut at = 0;
    let mut chosen: Vec<Moment> = rows
        .iter()
        .rev()
        .filter_map(|row| {
            let runner = row.get(at)?;
            at = runner.before;
            Some(Moment { astray: runner.off.sqrt() * 0.1, ..runner.moment })
        })
        .collect();
    chosen.reverse();
    chosen
}

impl Table {
    /// The moments that go the wanted way best, no two of them nearly the same.
    fn best(&self, wanted: &[Scale; 2], wish: Wish, person: usize) -> Vec<Runner> {
        let mut best: Vec<Runner> = Vec::with_capacity(KEPT + 1);
        for entry in self.entries.iter().filter(|entry| entry.manner == wish.manner || entry.manner == 0) {
            let extra = taste(entry, wish, person);
            for (mirrored, wanted) in [false, true].into_iter().zip(wanted) {
                for (speed, way) in SPEEDS.iter().zip(&entry.ways) {
                    let off = astray(wanted, way);
                    let cost = off + extra;
                    if best.len() == KEPT && best.last().is_some_and(|last| last.cost <= cost) {
                        continue;
                    }
                    let moment =
                        Moment { frame: whole(entry.frame), last: entry.last, mirrored, speed: *speed, astray: 0.0 };
                    let near = |old: &Runner| {
                        old.moment.mirrored == mirrored && (old.moment.frame - moment.frame).abs() < whole(NEAR)
                    };
                    if let Some(old) = best.iter().position(near) {
                        if best[old].cost <= cost {
                            continue;
                        }
                        best.remove(old);
                    }
                    let place = best.partition_point(|old| old.cost <= cost);
                    best.insert(place, Runner { moment, off, astray: cost, cost, before: 0 });
                    best.truncate(KEPT);
                }
            }
        }
        best
    }

    /// The same recording, played on.
    fn go_on(&self, moment: Moment, wanted: &[Scale; 2], wish: Wish, person: usize) -> Option<Runner> {
        let moment = moment.after(HOLD);
        let after = self.entries.partition_point(|entry| whole(entry.frame) <= moment.frame);
        let entry = self.entries.get(after.checked_sub(1)?)?;
        if entry.last != moment.last || moment.after(HOLD).frame > whole(entry.last) {
            return None;
        }
        let speed = SPEEDS.iter().position(|speed| (speed - moment.speed).abs() < 1e-3)?;
        let off = astray(&wanted[usize::from(moment.mirrored)], &entry.ways[speed]);
        let cost = off + taste(entry, wish, person);
        Some(Runner { moment, off, astray: cost, cost, before: 0 })
    }

    fn shape(&self, moment: Moment) -> Shape {
        const OTHER: [usize; 9] = [1, 0, 3, 2, 4, 6, 5, 8, 7];
        let (frame, _) = moment.split();
        let shape = &self.shapes[frame];
        if moment.mirrored { OTHER.map(|index| shape[index] * Vec3::new(-1.0, 1.0, 1.0)) } else { *shape }
    }
}

/// What a moment costs before its way is looked at: another manner costs more, and each person
/// likes other parts of the bank a little.
fn taste(entry: &Entry, wish: Wish, person: usize) -> f32 {
    let foreign = if entry.manner == wish.manner { 0.0 } else { 1.2 };
    let wrong = if entry.runs && !wish.runs { 12.0 } else { 0.0 };
    let likes = (entry.frame / 40 + person * 7) * 31 % 17;
    foreign + wrong + whole(likes) * 0.01
}
