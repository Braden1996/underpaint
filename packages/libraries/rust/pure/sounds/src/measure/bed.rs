//! The part of a recording that can go round and round under a scene, and how even it is.

use super::fft::Fourier;
use super::{Loop, RATE, seconds};

/// A tenth of a second.
const TENTH: usize = RATE as usize / 10;
const WINDOW: usize = 4096;
/// Tenths of a second that are compared at the seam.
const SEAM: usize = 5;
/// The longest piece that is looked at, in tenths of a second.
const MOST: usize = 1200;
/// Decibels by which both sides of a seam may differ.
const APART: f32 = 3.5;
const BANDS: [usize; 9] = [1, 8, 16, 32, 64, 128, 256, 512, 1400];

/// Decibels of eight bands, ten times a second.
fn bands(sound: &[f32]) -> Vec<[f32; 8]> {
    let mut fourier = Fourier::new(WINDOW);
    let count = (sound.len() / TENTH).min(MOST);
    (0..count)
        .map(|step| {
            let all = fourier.strengths(sound, step * TENTH);
            let mut found = [0.0; 8];
            for (band, edge) in found.iter_mut().zip(BANDS.windows(2)) {
                let power: f32 = all[edge[0]..edge[1]].iter().map(|one| one * one).sum();
                *band = 10.0 * libm::log10f(power.max(1e-9));
            }
            found
        })
        .collect()
}

/// Where the sound can jump back without anybody noticing.
pub(super) fn round(sound: &[f32]) -> Option<Loop> {
    let bands = bands(sound);
    let count = bands.len();
    if count < 40 {
        return None;
    }
    let differ = |one: usize, other: usize| -> f32 {
        let pairs = bands[one..one + SEAM].iter().zip(&bands[other..other + SEAM]);
        pairs.flat_map(|(one, other)| one.iter().zip(other)).map(|(one, other)| (one - other).abs()).sum::<f32>() / 40.0
    };
    let mut best: Option<(f32, usize, usize)> = None;
    // Most recordings begin and end with a hand on the recorder.
    for from in 3..count / 3 {
        for until in (count * 3 / 5).max(from + 30)..count.saturating_sub(SEAM + 2) {
            let apart = differ(from, until);
            if best.is_none_or(|(least, ..)| apart < least) {
                best = Some((apart, from, until));
            }
        }
    }
    let (apart, from, until) = best.filter(|(apart, ..)| *apart < APART)?;
    Some(Loop { from: seconds(from * TENTH), until: seconds(until * TENTH), apart })
}

/// How much the loudness of its tenths of a second goes up and down, in decibels. Rain has little, footsteps have much.
pub(super) fn uneven(sound: &[f32]) -> f32 {
    let levels = super::loud::levels(sound, TENTH);
    #[expect(clippy::cast_precision_loss, reason = "a recording has a few thousand tenths of a second")]
    let many = levels.len().max(1) as f32;
    let mean = levels.iter().sum::<f32>() / many;
    libm::sqrtf(levels.iter().map(|level| (level - mean) * (level - mean)).sum::<f32>() / many)
}
