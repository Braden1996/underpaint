//! The tempo and the key of music.

use super::fft::Fourier;
use super::{Key, RATE};

const WINDOW: usize = 8192;
const NAMES: [&str; 12] = ["C", "C sharp", "D", "E flat", "E", "F", "F sharp", "G", "A flat", "A", "B flat", "B"];
/// How well each note belongs to a key, as listeners told Krumhansl and Kessler in 1982.
const MAJOR: [f32; 12] = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88];
const MINOR: [f32; 12] = [6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17];

/// Beats in a minute, from how what is new comes back. `news` has a hundred values a second.
pub(super) fn tempo(news: &[f32]) -> Option<f32> {
    if news.len() < 800 {
        return None;
    }
    #[expect(clippy::cast_precision_loss, reason = "a mean needs no more")]
    let mean = news.iter().sum::<f32>() / news.len() as f32;
    let even: Vec<f32> = news.iter().map(|one| one - mean).collect();
    let again = |lag: usize| even.iter().zip(&even[lag..]).map(|(one, other)| one * other).sum::<f32>();
    let whole = again(0).max(1e-9);
    let bpm = |lag: f32| 6000.0 / lag;
    #[expect(clippy::cast_precision_loss, reason = "a lag is at most a few hundred")]
    let score = |lag: usize| {
        // Half and double the tempo come back too. People tap near 120.
        let off = libm::log2f(bpm(lag as f32) / 120.0) / 0.9;
        (again(lag) + 0.5 * again(lag * 2)) / whole * libm::expf(-0.5 * off * off)
    };
    let scores: Vec<(usize, f32)> = (30..=110).map(|lag| (lag, score(lag))).collect();
    let (lag, most) = scores.iter().copied().max_by(|one, other| one.1.total_cmp(&other.1))?;
    // Four beats measure the time between them four times as finely.
    let four = (lag * 4 - 4..=lag * 4 + 4).max_by(|one, other| again(*one).total_cmp(&again(*other)))?;
    #[expect(clippy::cast_precision_loss, reason = "a lag is at most a few hundred")]
    let fine = four as f32 / 4.0;
    (most > 0.12).then(|| libm::roundf(bpm(fine)))
}

/// How much of each note there is, over all octaves.
fn notes(sound: &[f32]) -> [f32; 12] {
    let mut fourier = Fourier::new(WINDOW);
    let mut notes = [0.0; 12];
    for from in (0..sound.len().saturating_sub(WINDOW)).step_by(WINDOW) {
        let all = fourier.strengths(sound, from);
        for (bin, strength) in all.iter().enumerate().skip(1) {
            #[expect(clippy::cast_precision_loss, reason = "both are small")]
            let hertz = bin as f32 * RATE as f32 / WINDOW as f32;
            if (100.0..2000.0).contains(&hertz) {
                let note = libm::roundf(12.0 * libm::log2f(hertz / 261.63)).rem_euclid(12.0);
                #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "it is from 0 to 11")]
                let note = note as usize % 12;
                notes[note] += strength;
            }
        }
    }
    notes
}

fn alike(one: &[f32; 12], other: impl Fn(usize) -> f32) -> f32 {
    let (mine, theirs) = (one.iter().sum::<f32>() / 12.0, (0..12).map(&other).sum::<f32>() / 12.0);
    let (mut both, mut left, mut right) = (0.0, 0.0, 0.0);
    for (note, value) in one.iter().enumerate() {
        let (here, there) = (value - mine, other(note) - theirs);
        both += here * there;
        left += here * here;
        right += there * there;
    }
    both / libm::sqrtf(left * right).max(1e-9)
}

/// The key that the notes fit best. It is a guess: a key and its relative share most of their notes.
pub(super) fn key(sound: &[f32]) -> Option<Key> {
    let notes = notes(sound);
    let all = (0..12).flat_map(|first| {
        [("major", &MAJOR), ("minor", &MINOR)]
            .map(|(mode, belongs)| (alike(&notes, |note| belongs[(note + 12 - first) % 12]), first, mode))
    });
    let mut all: Vec<(f32, usize, &str)> = all.collect();
    all.sort_by(|one, other| other.0.total_cmp(&one.0));
    let [(best, first, mode), (second, ..), ..] = all.as_slice() else { return None };
    (*best > 0.5).then(|| Key { name: format!("{} {mode}", NAMES[*first]), sure: best - second > 0.05 })
}
