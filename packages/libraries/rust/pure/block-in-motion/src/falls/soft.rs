//! How soft a thing is while it falls. Our solver and a video model do not agree on every turn and every bounce, so the
//! guide says that something heavy comes down, where and when, and leaves the rest open.

use block_in_physics::{Kind, Past, RATE};
use block_in_schema::Prop;

/// Metres in a second, and radians in a second: here it begins to go soft, and here it is as soft as it gets.
const FAST: (f32, f32) = (0.7, 3.5);
const SPIN: (f32, f32) = (2.0, 8.0);
/// A blow from this speed on is a cloud, for this long, and this much softer than the fall.
const BLOW: f32 = 1.5;
const CLOUD: f32 = 0.12;
const MORE: f32 = 0.2;
/// Something that broke stays a cloud for longer.
const PIECES: f32 = 0.45;
/// Seconds in which it comes, and in which it goes.
const COMES: f32 = 0.15;
const GOES: f32 = 0.4;
/// Nothing is softer than this, or nobody would see where it is.
const MOST: f32 = 0.8;

fn ramp(value: f32, (from, to): (f32, f32)) -> f32 {
    ((value - from) / (to - from)).clamp(0.0, 1.0)
}

/// How soft the thing is at each moment that is written down.
pub(super) fn softness(past: &Past, index: usize, prop: &Prop) -> Vec<f32> {
    let most = prop.body.as_ref().map_or(0.0, |body| body.soft.clamp(0.0, 1.0));
    let Some(track) = past.tracks.get(index).filter(|_| most > 0.0) else { return Vec::new() };
    let mut raw: Vec<f32> =
        track.iter().map(|sample| most * ramp(sample.speed, FAST).max(ramp(sample.spin, SPIN))).collect();
    let cloud = (most + MORE).min(MOST);
    let blows = past.touches.iter().filter(|touch| touch.what == index);
    for touch in blows {
        let long = match touch.kind {
            Kind::Break => PIECES,
            Kind::Hit if touch.speed > BLOW => CLOUD,
            Kind::Hit | Kind::Slide | Kind::Roll | Kind::Tear => continue,
        };
        let inside = |step: usize| (touch.start..touch.start + long).contains(&second(step));
        raw.iter_mut().enumerate().filter(|(step, _)| inside(*step)).for_each(|(_, soft)| *soft = soft.max(cloud));
    }
    // It comes a little before, and goes slowly, and never jumps.
    let mut soft = raw;
    let (up, down) = (cloud / (COMES * RATE), cloud / (GOES * RATE));
    for step in 1..soft.len() {
        soft[step] = soft[step].max(soft[step - 1] - down);
    }
    for step in (1..soft.len()).rev() {
        soft[step - 1] = soft[step - 1].max(soft[step] - up);
    }
    soft
}

fn second(step: usize) -> f32 {
    f32::from(u16::try_from(step).unwrap_or(u16::MAX)) / RATE
}

pub(super) fn at(soft: &[f32], time: f32) -> f32 {
    let step = (time.max(0.0) * RATE).round().min(65_000.0);
    let past = (0..soft.len()).take_while(|index| f32::from(u16::try_from(*index).unwrap_or(u16::MAX)) < step).count();
    soft.get(past).or_else(|| soft.last()).copied().unwrap_or(0.0)
}
