//! What every made sound is built from: chance, filters, tones that ring, and grains.

use core::f32::consts::TAU;

/// Samples in a second.
pub const RATE: u32 = 48_000;
#[expect(clippy::cast_precision_loss, reason = "f32 counts to 16 million exactly")]
pub(crate) const RATE_F: f32 = RATE as f32;

/// The number of samples in some seconds.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a scene is at most a few minutes long")]
pub(crate) fn count(seconds: f32) -> usize {
    (seconds.max(0.0) * RATE_F) as usize
}

/// The second of a sample.
#[expect(clippy::cast_precision_loss, reason = "f32 counts to 16 million exactly, which is more than five minutes")]
pub(crate) fn second(sample: usize) -> f32 {
    sample as f32 / RATE_F
}

pub(crate) fn sin(turns: f32) -> f32 {
    libm::sinf((turns - libm::floorf(turns)) * TAU)
}

/// Chance that is the same every time.
pub(crate) struct Chance(u64);

impl Chance {
    pub(crate) const fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x2545_f491_4f6c_dd1d)
    }

    /// From 0 to 1.
    pub(crate) fn share(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let [.., a, b] = (self.0 >> 24).to_be_bytes();
        let [.., c] = (self.0 >> 40).to_be_bytes();
        (f32::from(a) * 65536.0 + f32::from(b) * 256.0 + f32::from(c)) / 16_777_216.0
    }

    pub(crate) fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.share()
    }

    /// From -1 to 1: hiss, one sample at a time.
    pub(crate) fn hiss(&mut self) -> f32 {
        self.share() * 2.0 - 1.0
    }

    /// Moments in some seconds, about `often` in each, with nothing between them that repeats.
    pub(crate) fn moments(&mut self, seconds: f32, often: f32) -> Vec<f32> {
        let mut found = Vec::new();
        let mut time = 0.0;
        loop {
            time -= libm::logf(1.0 - self.share() * 0.999) / often;
            if time >= seconds {
                return found;
            }
            found.push(time);
        }
    }

    /// Moments one after the other, each a little early or late.
    pub(crate) fn beats(&mut self, seconds: f32, every: f32, loose: f32) -> Vec<f32> {
        let mut found = Vec::new();
        let mut time = every * 0.3;
        loop {
            if time >= seconds {
                return found;
            }
            found.push((time + every * loose * self.hiss()).max(0.0));
            time += every;
        }
    }
}

/// Lets low, middle or high sound through, round a pitch that may move.
#[derive(Default)]
pub(crate) struct Filter {
    low: f32,
    band: f32,
}

/// What a filter leaves.
pub(crate) struct Parts {
    pub low: f32,
    pub band: f32,
    pub high: f32,
}

impl Filter {
    /// `keen` is how narrow it is: 0.7 is wide, 10 nearly whistles.
    pub(crate) fn pass(&mut self, sample: f32, hertz: f32, keen: f32) -> Parts {
        let warp = libm::tanf(core::f32::consts::PI * (hertz / RATE_F).clamp(0.0001, 0.45));
        let damp = 1.0 / keen;
        let high = (sample - (damp + warp) * self.band - self.low) / (1.0 + warp * (warp + damp));
        let band = warp * high + self.band;
        let low = warp * band + self.low;
        self.band = warp * high + band;
        self.low = warp * band + low;
        Parts { low, band: band * damp, high }
    }
}

/// A value that wanders between 0 and 1, about `often` times a second.
pub(crate) struct Drift {
    from: f32,
    to: f32,
    share: f32,
    step: f32,
}

impl Drift {
    pub(crate) fn new(chance: &mut Chance, often: f32) -> Self {
        Self { from: chance.share(), to: chance.share(), share: 0.0, step: often / RATE_F }
    }

    pub(crate) fn next(&mut self, chance: &mut Chance) -> f32 {
        self.share += self.step;
        if self.share >= 1.0 {
            self.share -= 1.0;
            self.from = self.to;
            self.to = chance.share();
        }
        self.from + (self.to - self.from) * ease(self.share)
    }
}

pub(crate) fn ease(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// Falls from 1 at zero to a thousandth of it after `long` seconds.
pub(crate) fn fall(time: f32, long: f32) -> f32 {
    if time < 0.0 { 0.0 } else { libm::expf(-6.9 * time / long) }
}

/// Every sample worked out from its second.
pub(crate) fn fill(seconds: f32, mut at: impl FnMut(f32) -> f32) -> Vec<f32> {
    (0..count(seconds)).map(|sample| at(second(sample))).collect()
}

/// One tone that rings: hertz, seconds until it is gone, and strength.
pub(crate) type Tone = (f32, f32, f32);

/// Something hard that was hit.
pub(crate) fn ring(tones: &[Tone]) -> Vec<f32> {
    let long = tones.iter().map(|(_, long, _)| *long).fold(0.0, f32::max);
    fill(long, |time| {
        let sound: f32 = tones.iter().map(|(hertz, long, loud)| sin(hertz * time) * fall(time, *long) * loud).sum();
        // The first millisecond, without which every hit starts with the same click.
        sound * (time * 1000.0).min(1.0)
    })
}

/// Hiss between two pitches, that is there at once and dies away.
pub(crate) fn burst(chance: &mut Chance, long: f32, low: f32, high: f32) -> Vec<f32> {
    let (mut under, mut over) = (Filter::default(), Filter::default());
    fill(long, |time| {
        let kept = under.pass(chance.hiss(), low, 0.7).high;
        over.pass(kept, high, 0.7).low * fall(time, long) * (time * 2000.0).min(1.0)
    })
}

/// A tone that slides from one pitch to another, as a drop or a bird does.
pub(crate) fn slide(from: f32, to: f32, long: f32, body: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut turns = 0.0;
    fill(long, |time| {
        let share = time / long;
        turns += (from * libm::powf(to / from, share)) / RATE_F;
        sin(turns) * body(share)
    })
}

/// A swell that is silent at both ends of its share from 0 to 1.
pub(crate) fn swell(share: f32) -> f32 {
    let half = sin(share.clamp(0.0, 1.0) / 2.0);
    half * half
}

/// Lays one sound over another at a second.
pub(crate) fn lay(out: &mut [f32], at: f32, sound: &[f32], loud: f32) {
    let from = count(at);
    for (under, over) in out.iter_mut().skip(from).zip(sound) {
        *under += over * loud;
    }
}

/// Silence of some seconds.
pub(crate) fn still(seconds: f32) -> Vec<f32> {
    vec![0.0; count(seconds)]
}

#[cfg(test)]
mod tests {
    use super::{Chance, Filter, fill, sin};

    fn loud(sound: &[f32]) -> f32 {
        sound.iter().map(|one| one * one).sum::<f32>().sqrt()
    }

    #[test]
    fn a_filter_keeps_what_it_is_asked_to_keep() {
        let tone = |hertz: f32| fill(0.3, move |time| sin(hertz * time));
        let passed = |hertz: f32| {
            let mut filter = Filter::default();
            tone(hertz).into_iter().map(|one| filter.pass(one, 1000.0, 0.7).low).collect::<Vec<_>>()
        };
        assert!(loud(&passed(100.0)) > loud(&tone(100.0)) * 0.95);
        assert!(loud(&passed(10_000.0)) < loud(&tone(10_000.0)) * 0.05);
    }

    #[test]
    fn chance_is_even_and_moments_are_as_often_as_asked() {
        let mut chance = Chance::new(7);
        let mean = (0..10_000).map(|_| chance.hiss()).sum::<f32>() / 10_000.0;
        assert!(mean.abs() < 0.03, "{mean}");
        let moments = chance.moments(100.0, 5.0).len();
        assert!((400..600).contains(&moments), "{moments}");
    }
}
