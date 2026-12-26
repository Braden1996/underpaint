//! When something begins inside a recording, and how long it rings on.

use super::fft::Fourier;
use super::{Hit, RATE, STEP, decibels, seconds};

const WINDOW: usize = 1024;
/// The least time between two hits, in steps of a hundredth of a second.
const APART: usize = 8;
/// A hit is louder than what was just before it by so many decibels.
const RISE: f32 = 6.0;
/// What is so much softer than the loudest hit is a rustle.
const RUSTLE: f32 = 36.0;

/// How much new sound there is at each hundredth of a second.
pub(super) fn news(sound: &[f32], peak: f32) -> Vec<f32> {
    let mut fourier = Fourier::new(WINDOW);
    let mut before = vec![0.0_f32; WINDOW / 2];
    let scale = 1.0 / peak.max(1e-6);
    (0..sound.len().div_ceil(STEP))
        .map(|step| {
            // The window ends where the step does, so nothing is heard before it happens.
            let from = (step + 1) * STEP;
            let now: Vec<f32> = if from < WINDOW {
                let mut early = vec![0.0; WINDOW - from];
                early.extend(sound.iter().take(from));
                fourier.strengths(&early, 0)
            } else {
                fourier.strengths(sound, from - WINDOW)
            };
            let now: Vec<f32> = now.into_iter().map(|one| libm::logf(1.0 + one * scale)).collect();
            let new = now.iter().zip(&before).map(|(now, before)| (now - before).max(0.0)).sum();
            before = now;
            new
        })
        .collect()
}

fn middle(all: &[f32]) -> f32 {
    let mut sorted = all.to_vec();
    sorted.sort_by(f32::total_cmp);
    sorted.get(sorted.len() / 2).copied().unwrap_or(0.0)
}

/// The sample at which a hit begins: where the sound first comes near what it rises to.
fn begin(sound: &[f32], step: usize) -> usize {
    let from = (step * STEP).saturating_sub(WINDOW);
    let piece = &sound[from.min(sound.len())..((step + 4) * STEP).min(sound.len())];
    let peak = piece.iter().fold(0.0_f32, |peak, one| peak.max(one.abs()));
    from + piece.iter().position(|one| one.abs() > peak * 0.25).unwrap_or(0)
}

/// Everything that begins: steps, knocks, drops, the first moment of a rush.
pub(super) fn hits(sound: &[f32], news: &[f32], levels: &[f32]) -> Vec<Hit> {
    let most = news.iter().copied().fold(0.0, f32::max);
    let mut found: Vec<(usize, Hit)> = Vec::new();
    for (step, new) in news.iter().enumerate() {
        let near = &news[step.saturating_sub(APART / 2)..(step + APART / 2 + 1).min(news.len())];
        let around = &news[step.saturating_sub(40)..(step + 40).min(news.len())];
        let first = near.iter().all(|one| one <= new);
        if !first || *new < middle(around) * 1.6 + most * 0.08 {
            continue;
        }
        let start = begin(sound, step);
        let now =
            levels[step.min(levels.len() - 1)..(step + 6).min(levels.len())].iter().copied().fold(-96.0, f32::max);
        let at = start / STEP;
        let was = levels[at.saturating_sub(5)..at].iter().copied().fold(f32::INFINITY, f32::min);
        let was = if at == 0 { -96.0 } else { was };
        let late = found.last().is_none_or(|(last, _)| start >= last + APART * STEP);
        if now - was >= RISE && late {
            let end = (start + RATE as usize / 10).min(sound.len());
            let peak = sound[start..end].iter().fold(0.0_f32, |peak, one| peak.max(one.abs()));
            found.push((start, Hit { at: seconds(start), peak: decibels(peak) }));
        }
    }
    let loudest = found.iter().map(|(_, hit)| hit.peak).fold(-96.0, f32::max);
    found.into_iter().map(|(_, hit)| hit).filter(|hit| hit.peak > loudest - RUSTLE).collect()
}

/// Seconds in which the end of a hit falls by sixty decibels.
///
/// The thing that was hit rings too, so the room echoes no longer than this, and maybe less. Of all hits the shorter ones
/// say most about the room. A recording in which nothing dies away undisturbed says nothing.
pub(super) fn tail(sound: &[f32], hits: &[Hit], floor: f32) -> Option<f32> {
    /// Samples in two hundredths of a second over ten.
    const FINE: usize = STEP / 2;
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a place in the same sound")]
    #[expect(clippy::cast_precision_loss, reason = "48000 is exact")]
    let place = |at: f32| (at * RATE as f32) as usize;
    let mut tails: Vec<f32> = Vec::new();
    for (index, hit) in hits.iter().enumerate() {
        let from = place(hit.at).min(sound.len());
        let until = hits.get(index + 1).map_or(sound.len(), |next| place(next.at)).max(from);
        let levels = super::loud::levels(&sound[from..until], FINE);
        let top = (0..levels.len().min(30)).max_by(|one, other| levels[*one].total_cmp(&levels[*other]));
        let Some(top) = top else { continue };
        let quiet = levels[top..].iter().position(|level| *level < floor + 6.0).unwrap_or(levels.len() - top);
        // The energy that is still to come falls smoothly, where the sound itself jumps up and down.
        let mut left = 0.0_f32;
        let mut falls: Vec<f32> = levels[top..top + quiet]
            .iter()
            .rev()
            .map(|level| {
                left += libm::powf(10.0, level / 10.0);
                10.0 * libm::log10f(left)
            })
            .collect();
        falls.reverse();
        let Some(whole) = falls.first().copied() else { continue };
        let when = |down: f32| falls.iter().position(|level| *level < whole - down);
        if let (Some(five), Some(twenty)) = (when(5.0), when(20.0)) {
            tails.push(seconds((twenty - five).max(1) * FINE) * 4.0);
        }
    }
    tails.sort_by(f32::total_cmp);
    tails.get(tails.len() / 4).copied()
}
