//! What a recording is like, in numbers, for somebody who cannot hear it.
//!
//! Tags are written by strangers. These numbers come from the sound itself.

mod bed;
mod fft;
mod hits;
mod loud;
mod tune;

use serde::{Deserialize, Serialize};

/// Samples in a second of every recording that is measured.
pub const RATE: u32 = 48_000;
/// A hundredth of a second.
const STEP: usize = RATE as usize / 100;

/// Something that begins inside a recording.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Hit {
    /// Second of the recording.
    pub at: f32,
    /// Decibels below the loudest that a file can hold.
    pub peak: f32,
}

/// A piece that can go round and round. Fade its end into its beginning over half a second.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Loop {
    pub from: f32,
    pub until: f32,
    /// Decibels by which the sound differs at the seam.
    pub apart: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Key {
    /// "A minor".
    pub name: String,
    /// No other key fits nearly as well.
    pub sure: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Measured {
    pub seconds: f32,
    pub channels: usize,
    /// LUFS, over the whole recording.
    pub loudness: f32,
    /// Decibels of the loudest sample.
    pub peak: f32,
    /// Decibels of the noise between what happens.
    pub floor: f32,
    /// How much its loudness goes up and down, in decibels.
    pub uneven: f32,
    pub hits: Vec<Hit>,
    /// Seconds in which a hit dies away. The room of the recording echoes no longer than this. An estimate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tail: Option<f32>,
    #[serde(default, rename = "loop", skip_serializing_if = "Option::is_none")]
    pub round: Option<Loop>,
    /// Beats in a minute, for music. An estimate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tempo: Option<f32>,
    /// An estimate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<Key>,
}

#[expect(clippy::cast_precision_loss, reason = "a recording has a few minutes, and a hundredth of a second is enough")]
fn seconds(samples: usize) -> f32 {
    samples as f32 / RATE as f32
}

fn decibels(strength: f32) -> f32 {
    20.0 * libm::log10f(strength.max(1.6e-5))
}

/// Listens to a recording of one or more channels of 48000 samples a second. Only `music` has a tempo and a key.
pub fn measure(channels: &[Vec<f32>], music: bool) -> Measured {
    let long = channels.iter().map(Vec::len).max().unwrap_or(0);
    if long == 0 {
        return Measured::default();
    }
    #[expect(clippy::cast_precision_loss, reason = "a file has a few channels")]
    let share = 1.0 / channels.len() as f32;
    let mut sound = vec![0.0_f32; long];
    for channel in channels {
        sound.iter_mut().zip(channel).for_each(|(sum, one)| *sum += one * share);
    }
    let peak = channels.iter().flatten().fold(0.0_f32, |peak, one| peak.max(one.abs()));
    let levels = loud::levels(&sound, STEP);
    let floor = loud::floor(&levels);
    let news = hits::news(&sound, peak);
    let hits = hits::hits(&sound, &news, &levels);
    let tail = if music { None } else { hits::tail(&sound, &hits, floor) };
    Measured {
        seconds: seconds(long),
        channels: channels.len(),
        loudness: loud::loudness(channels),
        peak: decibels(peak),
        floor,
        uneven: bed::uneven(&sound),
        tail,
        round: bed::round(&sound),
        tempo: if music { tune::tempo(&news) } else { None },
        key: if music { tune::key(&sound) } else { None },
        hits,
    }
}

#[cfg(test)]
mod tests {
    use core::f32::consts::TAU;

    use super::{RATE, measure};

    fn fill(seconds: f32, mut at: impl FnMut(f32) -> f32) -> Vec<f32> {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss,
            reason = "short"
        )]
        (0..(seconds * RATE as f32) as usize).map(|sample| at(sample as f32 / RATE as f32)).collect()
    }

    /// Hiss that is the same every time.
    fn hiss() -> impl FnMut() -> f32 {
        let mut state = 0x2545_f491_u32;
        move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            f32::from(u16::try_from(state >> 16).unwrap()) / 32_768.0 - 1.0
        }
    }

    /// Knocks at some seconds that die away in `long` seconds.
    fn knocks(at: &[f32], seconds: f32, long: f32) -> Vec<f32> {
        let mut hiss = hiss();
        fill(seconds, |time| {
            let last = at.iter().rev().find(|knock| **knock <= time);
            let loud = last.map_or(0.0, |knock| libm::expf(-6.9 * (time - knock) / long));
            hiss() * (loud * 0.5 + 0.0002)
        })
    }

    #[test]
    fn a_tone_is_as_loud_as_the_standard_says() {
        // EBU Tech 3341: a sine of 1000 hertz at -23 dBFS in both channels is -23 LUFS.
        let strength = libm::powf(10.0, -23.0 / 20.0);
        let tone = fill(5.0, |time| libm::sinf((time * 1000.0).fract() * TAU) * strength);
        let found = measure(&[tone.clone(), tone], false);
        assert!((found.loudness + 23.0).abs() < 0.1, "{}", found.loudness);
        assert!((found.peak + 23.0).abs() < 0.1, "{}", found.peak);
    }

    #[test]
    fn every_step_is_found_where_it_falls_and_so_is_the_room() {
        let at = [0.0, 0.61, 1.17, 1.8, 2.42];
        for (long, least, most) in [(0.2, 0.12, 0.3), (0.5, 0.35, 0.7)] {
            let found = measure(&[knocks(&at, 3.4, long)], false);
            assert_eq!(found.hits.len(), at.len(), "{:?}", found.hits);
            for (hit, at) in found.hits.iter().zip(at) {
                assert!((hit.at - at).abs() < 0.006, "{} is not {at}", hit.at);
            }
            let tail = found.tail.unwrap();
            assert!((least..most).contains(&tail), "{tail} for {long}");
        }
    }

    #[test]
    fn an_even_sound_goes_round_and_has_no_hits() {
        let mut hiss = hiss();
        let found = measure(&[fill(12.0, |time| hiss() * 0.1 * (time * 4.0).min(1.0))], false);
        let round = found.round.unwrap();
        assert!(round.until - round.from > 3.0 && round.apart < 3.5);
        assert!(found.hits.len() < 2 && found.tail.is_none(), "{:?}", found.hits);
        // A sound that only gets louder has no place to jump back from.
        let mut hiss = self::hiss();
        assert_eq!(measure(&[fill(12.0, |time| hiss() * libm::powf(10.0, time / 4.0 - 3.0))], false).round, None);
    }

    #[test]
    fn music_has_a_tempo_and_a_key() {
        // A minor, D minor, E major, A minor, a chord on every beat of 96 in a minute.
        let chords = [[57, 60, 64], [62, 65, 69], [64, 68, 71], [57, 60, 64]];
        let beat = 60.0 / 96.0;
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a few beats")]
        let song = fill(20.0, |time| {
            let chord = chords[(time / beat / 4.0) as usize % 4];
            let since = time % beat;
            let tones = chord.map(|note| {
                #[expect(clippy::cast_precision_loss, reason = "a small number")]
                let hertz = 440.0 * libm::powf(2.0, (note - 69) as f32 / 12.0);
                libm::sinf((time * hertz).fract() * TAU)
            });
            tones.iter().sum::<f32>() * 0.1 * libm::expf(-4.0 * since)
        });
        let found = measure(&[song], true);
        assert_eq!(found.tempo, Some(96.0));
        assert_eq!(found.key.unwrap().name, "A minor");
    }

    #[test]
    fn nothing_is_not_a_fault() {
        assert_eq!(measure(&[], true).hits, []);
        let quiet = measure(&[vec![0.0; 100]], false);
        assert!(quiet.hits.is_empty() && quiet.loudness <= -70.0);
    }
}
