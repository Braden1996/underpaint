//! Which pitches a short piece of sound holds. The sines come from `libm`, so it is the same on every machine.

use core::f32::consts::TAU;

/// Turns a piece of a power of two samples into the strength of each pitch, from silence up to half the rate.
pub(super) struct Fourier {
    window: Vec<f32>,
    turns: Vec<(f32, f32)>,
    room: Vec<(f32, f32)>,
}

impl Fourier {
    pub(super) fn new(size: usize) -> Self {
        #[expect(clippy::cast_precision_loss, reason = "a window has a few thousand samples")]
        let share = |index: usize| index as f32 / size as f32 * TAU;
        Self {
            window: (0..size).map(|index| 0.5 - 0.5 * libm::cosf(share(index))).collect(),
            turns: (0..size / 2).map(|index| (libm::cosf(share(index)), -libm::sinf(share(index)))).collect(),
            room: vec![(0.0, 0.0); size],
        }
    }

    /// The strengths of the piece that begins at `from`. Beyond its end the sound is silent.
    pub(super) fn strengths(&mut self, sound: &[f32], from: usize) -> Vec<f32> {
        let size = self.room.len();
        let bits = size.trailing_zeros();
        for index in 0..size {
            let turned = index.reverse_bits() >> (usize::BITS - bits);
            let sample = sound.get(from + index).copied().unwrap_or(0.0);
            self.room[turned] = (sample * self.window[index], 0.0);
        }
        let mut half = 1;
        while half < size {
            let step = size / (half * 2);
            for start in (0..size).step_by(half * 2) {
                for index in 0..half {
                    let (cos, sin) = self.turns[index * step];
                    let (re, im) = self.room[start + index + half];
                    let (re, im) = (re * cos - im * sin, re * sin + im * cos);
                    let (one, two) = self.room[start + index];
                    self.room[start + index] = (one + re, two + im);
                    self.room[start + index + half] = (one - re, two - im);
                }
            }
            half *= 2;
        }
        self.room[..size / 2].iter().map(|(re, im)| libm::sqrtf(re * re + im * im)).collect()
    }
}
