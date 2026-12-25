//! Whether a finished picture was taken from where the plan has its camera.
//!
//! The lines of the room are compared, by the way they run and not by their light: walls, doors and floor are in the plan as
//! well. The plan is moved and scaled over the picture until both agree best. When that is somewhere else than where the
//! plan stands, the camera stands somewhere else. A video model that gets such a picture jumps to it.

use serde::Serialize;
use underpaint_draw::{Guide, Picture, clay};
use underpaint_facts::{Frame, camera};
use underpaint_motion::Stage;
use underpaint_schema::Shot;

use crate::Wrong;

/// The width at which both are compared. Smaller things than a door do not count.
const WIDTH: usize = 120;
/// Ways in which a line can run.
const WAYS: usize = 6;
/// Pixels round a place in which its line may lie.
const NEAR: usize = 1;
/// Pixels within which a line counts beside the others there, so that a dark corner has a say.
const ROUND: usize = 4;
/// The scales that are tried, in twentieths.
const SCALES: std::ops::RangeInclusive<u16> = 14..=28;
/// The largest move that is tried, as a share of the picture.
const FAR: f32 = 0.2;
/// This much is no other camera: a share of the picture, and a part of the scale.
const FREE: f32 = 0.025;
const SPARE: f32 = 0.06;
/// How much better the other place has to agree, and how well at least.
const BETTER: f32 = 0.07;
const LEAST: f32 = 0.15;

/// Where the room of a picture is, seen from the plan.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Stood {
    /// How far everything lies to the right and down, as a share of the picture.
    pub right: f32,
    pub down: f32,
    /// How large everything is. At 1.2 the camera is nearer or its lens longer.
    pub scale: f32,
    /// How well the room agrees there, and how well where the plan has it. 1 is the same picture.
    pub there: f32,
    pub here: f32,
}

impl Stood {
    /// Whether it is another camera. Two rooms that agree nowhere say nothing.
    pub fn moved(&self) -> bool {
        self.there >= LEAST && self.there - self.here >= BETTER
    }

    pub(crate) fn wrong(&self) -> Option<Wrong> {
        let mut ways = Vec::new();
        for (share, more, less) in [(self.right, "to the right", "to the left"), (self.down, "lower", "higher")] {
            if share.abs() > FREE {
                ways.push(format!("{:.0}% {}", share.abs() * 100.0, if share > 0.0 { more } else { less }));
            }
        }
        if (self.scale - 1.0).abs() > SPARE {
            let more = if self.scale > 1.0 { "larger" } else { "smaller" };
            ways.push(format!("{:.0}% {more}", (self.scale - 1.0).abs() * 100.0));
        }
        self.moved().then(|| Wrong {
            kind: "camera",
            who: Vec::new(),
            message: format!("the room is not where the plan has it: about {}", ways.join(", ")),
            fix: "send the plan first and say that its camera, its walls and its doors stay where they are. A video model \
                  that gets this picture jumps to it"
                .to_owned(),
        })
    }
}

/// The lines of a picture: how strongly they run each way, at every place.
struct Lines {
    width: usize,
    height: usize,
    /// Nothing where somebody stands.
    ways: Vec<Option<[f32; WAYS]>>,
}

/// Holds the room of a picture against the plan at any of these seconds, and keeps the one that it fits best.
pub(crate) fn steady(stage: &Stage<'_>, shot: &Shot, times: &[f32], made: &Picture, people: &[Frame]) -> Option<Stood> {
    let all = times.iter().filter_map(|time| Some(stood(&bare(stage, shot, *time, made)?, made, people)));
    all.max_by(|a, b| a.here.total_cmp(&b.here))
}

/// The place without people, and with nothing blurred.
fn bare(stage: &Stage<'_>, shot: &Shot, time: f32, made: &Picture) -> Option<Picture> {
    let mut moment = stage.filmed(shot, time);
    moment.hazes.clear();
    let width = WIDTH * 4;
    Some(clay(&moment, &camera(stage, shot, time)?, width, width * made.height / made.width.max(1), Guide::Empty))
}

/// Compares the empty plan with a picture. `people` are the places in the picture that say nothing about the room.
fn stood(plan: &Picture, made: &Picture, people: &[Frame]) -> Stood {
    let height = (WIDTH * made.height).div_ceil(made.width.max(1)).max(8);
    let made = lines(made, WIDTH, height, people);
    let mut best = Stood { right: 0.0, down: 0.0, scale: 1.0, there: f32::NEG_INFINITY, here: f32::NEG_INFINITY };
    let [most_across, most_down] = [WIDTH, height].map(|size| step(size, FAR));
    for twentieths in SCALES {
        let scale = f32::from(twentieths) / 20.0;
        let sized = |size: usize| (size * usize::from(twentieths) + 10) / 20;
        let plan = lines(plan, sized(WIDTH), sized(height), &[]);
        let mut look = |across: isize, down: isize| {
            let score = agree(&plan, &made, across, down);
            let (right, down) = (share(across, WIDTH), share(down, height));
            if score > best.there {
                best = Stood { right, down, scale, there: score, ..best };
            }
            if right.abs() <= FREE && down.abs() <= FREE && (scale - 1.0).abs() <= SPARE {
                best.here = best.here.max(score);
            }
            score
        };
        // Every second place first, and then those round the best of them.
        let mut top = (f32::NEG_INFINITY, 0, 0);
        for down in (-most_down..=most_down).step_by(2) {
            for across in (-most_across..=most_across).step_by(2) {
                let score = look(across, down);
                if score > top.0 {
                    top = (score, across, down);
                }
            }
        }
        for down in -1..=1 {
            for across in -1..=1 {
                look(top.1 + across, top.2 + down);
                look(across, down);
            }
        }
    }
    best
}

fn step(size: usize, share: f32) -> isize {
    #[expect(clippy::cast_possible_truncation, reason = "a small share of a small picture")]
    let step = (f32::from(u16::try_from(size).unwrap_or(u16::MAX)) * share) as isize;
    step
}

fn share(moved: isize, size: usize) -> f32 {
    let [moved, size] = [moved, size.cast_signed()].map(|value| f32::from(i16::try_from(value).unwrap_or(i16::MAX)));
    moved / size
}

/// How alike the lines are when the middle of the plan lies so far from the middle of the picture.
fn agree(plan: &Lines, made: &Lines, across: isize, down: isize) -> f32 {
    let left = (made.width.cast_signed() - plan.width.cast_signed()) / 2 + across;
    let top = (made.height.cast_signed() - plan.height.cast_signed()) / 2 + down;
    let (mut both, mut one, mut other, mut count) = (0.0_f32, 0.0_f32, 0.0_f32, 0_usize);
    for row in 0..made.height {
        let Some(from) = row.checked_add_signed(-top).filter(|row| *row < plan.height) else { continue };
        let first = left.max(0).unsigned_abs();
        let last = (left + plan.width.cast_signed()).clamp(0, made.width.cast_signed()).unsigned_abs();
        for column in first..last {
            let Some(there) = made.ways[row * made.width + column] else { continue };
            let Some(here) = plan.ways[from * plan.width + column.saturating_add_signed(-left)] else { continue };
            for (a, b) in here.iter().zip(&there) {
                both += a * b;
                one += a * a;
                other += b * b;
            }
            count += 1;
        }
    }
    // A small corner of both can agree by chance.
    if count * 2 < made.width * made.height { f32::NEG_INFINITY } else { both / (one * other).sqrt().max(1e-6) }
}

fn lines(picture: &Picture, width: usize, height: usize, people: &[Frame]) -> Lines {
    let light = small(picture, width, height);
    let at = |column: usize, row: usize| light[row.min(height - 1) * width + column.min(width - 1)];
    let mut ways = vec![[0.0_f32; WAYS]; width * height];
    let mut power = vec![0.0_f32; width * height];
    for row in 0..height {
        for column in 0..width {
            let across = (at(column + 1, row) - at(column.saturating_sub(1), row)) / 2.0;
            let down = (at(column, row + 1) - at(column, row.saturating_sub(1))) / 2.0;
            let strong = across.hypot(down);
            let way = libm::atan2f(down, across).rem_euclid(std::f32::consts::PI) / std::f32::consts::PI;
            power[row * width + column] = strong;
            for (index, slot) in ways[row * width + column].iter_mut().enumerate() {
                let index = f32::from(u8::try_from(index).unwrap_or(u8::MAX));
                let apart = way.mul_add(WAYS_F, -index).rem_euclid(WAYS_F);
                *slot = strong * (1.0 - apart.min(WAYS_F - apart)).max(0.0);
            }
        }
    }
    // Beside the lines round it, so that a lit wall does not outweigh a dark one.
    let squares: Vec<f32> = power.iter().map(|power| power * power).collect();
    let usual = around(&squares, width, height, ROUND);
    for (all, usual) in ways.iter_mut().zip(&usual) {
        let size = usual.max(0.0).sqrt() + 0.04;
        for way in all.iter_mut() {
            *way = (*way / size).min(3.0);
        }
    }
    let mut spread = vec![[0.0_f32; WAYS]; width * height];
    for way in 0..WAYS {
        let one: Vec<f32> = ways.iter().map(|all| all[way]).collect();
        let soft = around(&one, width, height, NEAR);
        let middle = soft.iter().sum::<f32>() / share_of(soft.len());
        for (all, soft) in spread.iter_mut().zip(&soft) {
            all[way] = soft - middle;
        }
    }
    let hidden = |column: usize, row: usize| {
        let [across, down] = [share_of(column) / share_of(width), share_of(row) / share_of(height)];
        people.iter().any(|one| (one.left..one.right).contains(&across) && (one.top..one.bottom).contains(&down))
    };
    let ways = spread.into_iter().enumerate();
    let ways = ways.map(|(index, all)| (!hidden(index % width, index / width)).then_some(all)).collect();
    Lines { width, height, ways }
}

const WAYS_F: f32 = 6.0;

fn share_of(count: usize) -> f32 {
    f32::from(u16::try_from(count).unwrap_or(u16::MAX))
}

/// The light of a picture as an eye takes it, much smaller.
fn small(picture: &Picture, width: usize, height: usize) -> Vec<f32> {
    let mut light = vec![0.0_f32; width * height];
    let mut count = vec![0_u16; width * height];
    for (index, rgb) in picture.rgb.as_chunks::<3>().0.iter().enumerate() {
        let (column, row) = (index % picture.width, index / picture.width);
        let to = (row * height / picture.height) * width + column * width / picture.width;
        light[to] += rgb.iter().map(|part| f32::from(*part)).sum::<f32>() / 3.0;
        count[to] = count[to].saturating_add(1);
    }
    light.iter().zip(count).map(|(sum, count)| libm::logf(sum / f32::from(count.max(1)) + 12.0)).collect()
}

/// The mean of the square round each place.
fn around(values: &[f32], width: usize, height: usize, reach: usize) -> Vec<f32> {
    let line = |values: &[f32], width: usize, height: usize| {
        let mut turned = vec![0.0; values.len()];
        for row in 0..height {
            for column in 0..width {
                let (first, last) = (column.saturating_sub(reach), (column + reach + 1).min(width));
                let part = &values[row * width + first..row * width + last];
                turned[column * height + row] = part.iter().sum::<f32>() / share_of(part.len());
            }
        }
        turned
    };
    line(&line(values, width, height), height, width)
}

#[cfg(test)]
mod tests {
    use underpaint_draw::Picture;

    use super::stood;

    /// A door and the end of a wall, so many pixels from their place, bright on dark or the other way round.
    fn room(right: usize, down: usize, dark: bool) -> Picture {
        let (width, height) = (480, 200);
        let mut rgb = Vec::new();
        for row in 0..height {
            for column in 0..width {
                let (across, below) = ((column + 480 - right) % 480, (row + 200 - down) % 200);
                let door = (120..190).contains(&across) && (60..150).contains(&below);
                let floor = below > 150 && below > 150 + (across / 12);
                let wall = across > 330 && below < 150;
                let light = if door {
                    200
                } else if floor {
                    120
                } else if wall {
                    60
                } else {
                    90
                };
                rgb.extend([if dark { 230 - light } else { light }; 3]);
            }
        }
        Picture { width, height, rgb }
    }

    #[test]
    fn a_room_in_other_light_is_the_same_room() {
        let same = stood(&room(0, 0, false), &room(0, 0, true), &[]);
        assert!(!same.moved() && same.here > 0.5, "{same:?}");
    }

    #[test]
    fn another_camera_is_found_and_told() {
        let moved = stood(&room(0, 0, false), &room(48, 20, true), &[]);
        assert!(moved.moved(), "{moved:?}");
        assert!((moved.right - 0.1).abs() < 0.03 && (moved.down - 0.1).abs() < 0.03, "{moved:?}");
        let told = moved.wrong().unwrap().message;
        assert!(told.contains("to the right") && told.contains("lower"), "{told}");
    }
}
