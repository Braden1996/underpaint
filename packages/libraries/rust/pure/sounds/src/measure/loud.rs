//! How loud a recording is, as television measures it (ITU-R BS.1770), and how loud it is where nothing happens.

use super::{RATE, decibels};

/// A filter of two steps back.
struct Filter {
    ahead: [f64; 3],
    back: [f64; 2],
    was: [f64; 4],
}

impl Filter {
    const fn new(ahead: [f64; 3], back: [f64; 2]) -> Self {
        Self { ahead, back, was: [0.0; 4] }
    }

    fn pass(&mut self, sample: f64) -> f64 {
        let [one, two, out, before] = self.was;
        let next = self.ahead[0] * sample + self.ahead[1] * one + self.ahead[2] * two
            - self.back[0] * out
            - self.back[1] * before;
        self.was = [sample, one, next, out];
        next
    }
}

/// The square of every sample, as an ear weighs it. The numbers are those of the standard for 48000 samples a second.
fn weighed(sound: &[f32]) -> Vec<f64> {
    let mut head = Filter::new(
        [1.535_124_859_586_97, -2.691_696_189_406_38, 1.198_392_810_852_85],
        [-1.690_659_293_182_41, 0.732_480_774_215_85],
    );
    let mut low = Filter::new([1.0, -2.0, 1.0], [-1.990_047_454_833_98, 0.990_072_250_366_21]);
    let square = |sample: &f32| {
        let sample = low.pass(head.pass(f64::from(*sample)));
        sample * sample
    };
    sound.iter().map(square).collect()
}

fn mean(all: &[f64]) -> f64 {
    #[expect(clippy::cast_precision_loss, reason = "a mean needs no more")]
    let many = all.len().max(1) as f64;
    all.iter().sum::<f64>() / many
}

#[expect(clippy::cast_possible_truncation, reason = "decibels need no more")]
fn units(power: f64) -> f32 {
    (10.0 * libm::log10(power.max(1e-12)) - 0.691) as f32
}

/// Loudness in LUFS. What is shorter than a block of the standard is one block.
pub(super) fn loudness(channels: &[Vec<f32>]) -> f32 {
    let weighed: Vec<Vec<f64>> = channels.iter().map(|channel| weighed(channel)).collect();
    let long = channels.iter().map(Vec::len).max().unwrap_or(0);
    let block = (RATE as usize * 2 / 5).min(long.max(1));
    let power =
        |from: usize| -> f64 { weighed.iter().map(|one| mean(&one[from..(from + block).min(one.len())])).sum() };
    let blocks: Vec<f64> = (0..=long.saturating_sub(block)).step_by((block / 4).max(1)).map(power).collect();
    let over = |least: f32| -> f64 {
        let kept: Vec<f64> = blocks.iter().copied().filter(|power| units(*power) > least).collect();
        mean(&kept)
    };
    let all = over(-70.0);
    units(over(units(all) - 10.0).max(0.0)).max(-70.0)
}

/// Decibels of the quiet between what happens: a tenth of the recording is softer.
pub(super) fn floor(levels: &[f32]) -> f32 {
    let mut sorted = levels.to_vec();
    sorted.sort_by(f32::total_cmp);
    sorted.get(sorted.len() / 10).copied().unwrap_or(-96.0)
}

/// Decibels of each piece of `step` samples.
pub(super) fn levels(sound: &[f32], step: usize) -> Vec<f32> {
    let level = |piece: &[f32]| {
        #[expect(clippy::cast_precision_loss, reason = "a piece has a few hundred samples")]
        let many = piece.len() as f32;
        decibels(libm::sqrtf(piece.iter().map(|one| one * one).sum::<f32>() / many))
    };
    sound.chunks(step).map(level).collect()
}
