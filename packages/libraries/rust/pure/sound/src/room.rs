//! A little echo, so that sounds made one by one stand in one place.

use crate::tool::RATE_F;

/// One echo that comes back again and again, and each time a little duller.
struct Comb {
    line: Vec<f32>,
    at: usize,
    dull: f32,
}

impl Comb {
    fn new(seconds: f32) -> Self {
        Self { line: vec![0.0; crate::tool::count(seconds).max(1)], at: 0, dull: 0.0 }
    }

    fn pass(&mut self, sample: f32) -> f32 {
        let Some(place) = self.line.get_mut(self.at) else { return 0.0 };
        let back = *place;
        self.dull += (back - self.dull) * 0.45;
        *place = sample + self.dull * 0.76;
        self.at = (self.at + 1) % self.line.len();
        back
    }
}

/// The echo of a sound, without the sound itself. `wide` sets the two ears apart.
pub(crate) fn echo(sound: &[f32], wide: f32) -> Vec<f32> {
    let mut combs = [0.0297, 0.0371, 0.0411, 0.0437, 0.0533].map(|seconds| Comb::new(seconds + wide));
    // The first echo comes back after five metres of air.
    let late = crate::tool::count(0.014);
    let silence = std::iter::repeat_n(&0.0, late);
    let mut held = 0.0;
    silence
        .chain(sound)
        .take(sound.len())
        .map(|sample| {
            let all: f32 = combs.iter_mut().map(|comb| comb.pass(*sample)).sum();
            // Without the deepest part, which only makes the mix muddy.
            held += (all - held) * (2.0 * core::f32::consts::PI * 160.0 / RATE_F);
            (all - held) * 0.2
        })
        .collect()
}
