//! Numbers that change over a shot, looked at a dozen times in each second.

use glam::Vec3;

/// Looks in each second.
pub(super) const RATE: f32 = 12.0;

/// 0 up to the first number, 1 from the second on, and even between them.
pub(super) fn ramp(value: f32, from: f32, to: f32) -> f32 {
    ((value - from) / (to - from)).clamp(0.0, 1.0)
}

/// Several reasons together: each takes its share of what the others leave.
pub(super) fn either(shares: &[f32]) -> f32 {
    1.0 - shares.iter().map(|share| 1.0 - share).product::<f32>()
}

/// The looks round one look, itself among them.
pub(super) fn near<T>(all: &[T], index: usize, reach: usize) -> &[T] {
    let to = (index + reach + 1).min(all.len());
    all.get(index.saturating_sub(reach)..to).unwrap_or_default()
}

/// The mean of the looks round each look, so that one step of a run does not count.
pub(super) fn calm(all: &[f32], reach: usize) -> Vec<f32> {
    let mean = |index| {
        let few = near(all, index, reach);
        few.iter().sum::<f32>() / count(few)
    };
    (0..all.len()).map(mean).collect()
}

/// The same for places.
pub(super) fn settled(all: &[Vec3], reach: usize) -> Vec<Vec3> {
    let mean = |index| {
        let few = near(all, index, reach);
        few.iter().copied().sum::<Vec3>() / count(few)
    };
    (0..all.len()).map(mean).collect()
}

fn count<T>(few: &[T]) -> f32 {
    few.iter().map(|_| 1.0).sum::<f32>().max(1.0)
}

/// How each number changes in a second.
pub(super) fn speeds(all: &[Vec3]) -> Vec<Vec3> {
    let one = |index| {
        let few = near(all, index, 1);
        let gaps = (count(few) - 1.0).max(1.0);
        few.first().zip(few.last()).map_or(Vec3::ZERO, |(first, last)| (*last - *first) * RATE / gaps)
    };
    (0..all.len()).map(one).collect()
}

/// Degrees in a second that a way turns.
pub(super) fn turns(ways: &[Vec3]) -> Vec<f32> {
    let one = |index| {
        let few = near(ways, index, 1);
        let gaps = (count(few) - 1.0).max(1.0);
        few.windows(2).map(|two| two[0].angle_between(two[1]).to_degrees()).sum::<f32>() * RATE / gaps
    };
    (0..ways.len()).map(one).collect()
}

/// The most degrees between a way and the same way a little before or after. A pose that is held is none.
pub(super) fn swings(ways: &[Vec3], reach: usize) -> Vec<f32> {
    let most = |(index, way): (usize, &Vec3)| {
        near(ways, index, reach).iter().map(|other| way.angle_between(*other).to_degrees()).fold(0.0, f32::max)
    };
    ways.iter().enumerate().map(most).collect()
}

/// The most that a speed differs from the speed a little before or after. An even flight is none.
pub(super) fn jerks(speeds: &[Vec3], reach: usize) -> Vec<f32> {
    let most = |(index, speed): (usize, &Vec3)| {
        near(speeds, index, reach).iter().map(|other| speed.distance(*other)).fold(0.0, f32::max)
    };
    speeds.iter().enumerate().map(most).collect()
}
