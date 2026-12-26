//! Recordings of lines, made ready for a video model: without the silence round them, and as long as the model wants them.

use std::path::Path;
use std::process::Command;

use block_in_sound::{RATE, Stereo};
use underpaint_pack::{Media, Recorded, Video};

use crate::Fault;
use crate::print::keep;

/// What is this much quieter than the loudest moment is not the voice.
const QUIET: f32 = 0.02;
/// Seconds before the voice. A first letter right at the start of a file is lost.
const LEAD: f32 = 0.2;
/// Seconds that a recording may be longer than its line.
const OVER: f32 = 0.15;

/// Writes each recording into a pack as `voice-1.wav` and so on. The one that does not fit its line is refused, because the model
/// would speak too fast or lose the last word.
pub(crate) fn copy(
    all: &[Recorded<'_>],
    medias: &mut [Media],
    path: &str,
    to: &Path,
    model: &Video,
) -> Result<(), Fault> {
    let beside = Path::new(path).parent().unwrap_or_else(|| Path::new(""));
    for (index, (one, media)) in all.iter().zip(medias).enumerate() {
        let from = beside.join(one.file);
        let sound = ready(&read(&from)?, one, model).map_err(|why| format!("{}: {why}", from.display()))?;
        let name = format!("voice-{}.wav", index + 1);
        keep(&to.join(&name), &Stereo { left: sound.clone(), right: sound }.wav())?;
        media.file = name;
    }
    Ok(())
}

/// The voice with a little silence before it, and with enough behind it.
fn ready(sound: &[f32], line: &Recorded<'_>, model: &Video) -> Result<Vec<f32>, String> {
    let loudest = sound.iter().fold(0.0_f32, |most, sample| most.max(sample.abs()));
    let heard = |sample: &f32| sample.abs() > loudest * QUIET;
    let (Some(first), Some(last)) = (sound.iter().position(heard), sound.iter().rposition(heard)) else {
        return Err("nothing is heard in it".to_owned());
    };
    let voice = &sound[first..=last];
    let long = seconds(voice.len());
    if long > line.seconds + OVER {
        return Err(format!(
            "the voice takes {long:.2} s, and the line \"{}\" has {:.2} s from {:.2} s on. End the line at {:.2} s",
            line.line,
            line.seconds,
            line.start,
            line.start + long
        ));
    }
    let [short, most] = model.recording;
    if LEAD + long > most {
        return Err(format!("the voice takes {long:.1} s, and {} hears at most {most:.0} s", model.name));
    }
    let mut ready = vec![0.0; samples(LEAD)];
    ready.extend(voice);
    // A recording that is exactly as long as the least is refused by some services.
    ready.resize(ready.len().max(samples(short + LEAD)), 0.0);
    Ok(ready)
}

#[expect(clippy::cast_precision_loss, reason = "a recording has far fewer samples than a float can count")]
fn seconds(samples: usize) -> f32 {
    samples as f32 / RATE as f32
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a few seconds, and never below 0"
)]
fn samples(seconds: f32) -> usize {
    (seconds * RATE as f32) as usize
}

/// Any sound file as samples of one channel.
fn read(file: &Path) -> Result<Vec<f32>, Fault> {
    if !file.is_file() {
        return Err(format!("{}: there is no such recording", file.display()).into());
    }
    let done = Command::new("ffmpeg")
        .args(["-v", "error", "-nostdin", "-i"])
        .arg(file)
        .args(["-vn", "-ac", "1", "-ar", &RATE.to_string(), "-f", "f32le", "-"])
        .output()
        .map_err(|error| format!("ffmpeg did not start ({error})"))?;
    if !done.status.success() {
        return Err(format!("{}: {}", file.display(), String::from_utf8_lossy(&done.stderr).trim()).into());
    }
    Ok(done.stdout.as_chunks().0.iter().map(|four| f32::from_le_bytes(*four)).collect())
}

#[cfg(test)]
mod tests {
    use underpaint_pack::{Recorded, SEEDANCE_2_5};

    use super::{ready, samples, seconds};

    fn line(seconds: f32) -> Recorded<'static> {
        Recorded { who: "ada", line: "Behind us!", file: "behind.wav", start: 3.0, seconds }
    }

    /// A second of silence, so much of a voice, and a second of silence.
    fn sound(voice: f32) -> Vec<f32> {
        [vec![0.0; samples(1.0)], vec![0.5; samples(voice)], vec![0.001; samples(1.0)]].concat()
    }

    #[test]
    fn a_short_voice_gets_silence_and_begins_at_once() {
        let ready = ready(&sound(0.8), &line(0.9), &SEEDANCE_2_5).unwrap();
        assert!(seconds(ready.len()) > 2.0 && seconds(ready.len()) < 2.3);
        assert!(ready[samples(0.15)] == 0.0 && ready[samples(0.25)] > 0.4);
    }

    #[test]
    fn a_voice_that_is_longer_than_its_line_is_refused() {
        let why = ready(&sound(1.6), &line(1.0), &SEEDANCE_2_5).unwrap_err();
        assert!(why.contains("End the line at 4.60 s"), "{why}");
        assert_eq!(ready(&[0.0; 100], &line(1.0), &SEEDANCE_2_5).unwrap_err(), "nothing is heard in it");
    }
}
