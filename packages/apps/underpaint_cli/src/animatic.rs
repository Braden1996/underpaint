//! The animatic: the film for people, with voices, sounds and captions. The guide for the video model has none of them.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, fs, io, process};

use underpaint_desk::name_of;
use underpaint_draw::{Picture, Slate, slate};
use underpaint_pack::named;
use underpaint_schema::Scene;
use underpaint_sound::{Heard, RATE, Recordings, Said, Stereo, heard, mix, said};

use crate::film::{For, film};
use crate::movie::Movie;
use crate::{Fault, voice};

/// Captions of sounds that are shown at once.
const SOUNDS: usize = 2;

/// The words under the pictures of one scene.
pub(crate) struct Captions {
    said: Vec<Said>,
    heard: Vec<Heard>,
    name: String,
}

impl Captions {
    /// `number` counts the scenes from 1, when there are more than one.
    pub(crate) fn new(scene: &Scene, number: Option<usize>) -> Self {
        let name = named(name_of(&scene.id));
        let name = number.map_or_else(|| name.clone(), |number| format!("{number}. {name}"));
        Self { said: said(scene), heard: heard(scene), name }
    }

    /// The strip at one second of the scene's film, which is `film` seconds of the whole one.
    pub(crate) fn at(&self, time: f32, film: f32, shot: &str, width: usize) -> Result<Picture, Fault> {
        // A line stays a moment longer than it is spoken.
        let line = self.said.iter().rfind(|one| one.start <= time && time < one.end + 0.25);
        let sounds = self.heard.iter().filter(|one| one.start <= time && time < one.read);
        let mut sounds: Vec<String> = sounds.filter_map(|one| one.caption.clone()).collect();
        sounds.drain(..sounds.len().saturating_sub(SOUNDS));
        let words = Slate {
            line: line.map(|one| (named(&one.who), one.line.clone())),
            sounds,
            place: format!("{}, {shot}", self.name),
            clock: clock(film),
        };
        Ok(slate(&words, width)?)
    }
}

/// "1:04.2".
fn clock(time: f32) -> String {
    let minutes = (time / 60.0).floor();
    format!("{minutes:.0}:{:04.1}", (time - minutes * 60.0).max(0.0))
}

/// Films scenes and folders of scenes, one after the other, as one animatic.
pub(crate) fn animatic(paths: &[&str], to: &str, out: &mut impl io::Write) -> Result<(), Fault> {
    let mut scenes = Vec::new();
    for path in paths {
        let movie = Movie::open(Path::new(path))?;
        let folder = movie.shelf.root().to_owned();
        scenes.extend(movie.read()?.into_iter().map(|scene| (scene, folder.clone())));
    }
    let all: Vec<&Scene> = scenes.iter().map(|(scene, _)| scene).collect();
    if voice::missing(&all) {
        writeln!(
            out,
            "reading the lines aloud. The first time, this fetches a free voice model and what runs it, about 500 MB on disk"
        )?;
        out.flush()?;
        // A film without voices still has its captions and its sounds, and is worth more than none.
        if let Err(error) = voice::read(&all) {
            writeln!(out, "the animatic has no new voices: {error}")?;
        }
    }
    let mut sound = Stereo::default();
    let mut frames = 0;
    for (scene, folder) in &scenes {
        for file in lost(scene, folder) {
            writeln!(out, "{}: {file} is not there, so its sound is a made one", scene.id)?;
        }
        frames += scene.shots.iter().map(|shot| crate::film::frames(scene, shot)).sum::<usize>();
        sound.add(&track(scene, folder));
        // Every scene has a whole number of frames, and the sound must not run ahead of them.
        sound.last(seconds(frames, scene.fps));
    }
    let sound = sound.left.iter().any(|sample| *sample != 0.0).then(|| sound.wav());
    let video = Path::new(to).extension().is_some_and(|kind| kind == "mp4");
    let place = if video { spare("wav") } else { Path::new(to).join("sound.wav") };
    let scenes: Vec<Scene> = scenes.into_iter().map(|(scene, _)| scene).collect();
    if !video {
        fs::create_dir_all(to)?;
    }
    if let Some(sound) = &sound {
        fs::write(&place, sound)?;
    }
    let done = film(&scenes, to, For::Eyes, sound.as_ref().map(|_| place.as_path()).filter(|_| video));
    if video && sound.is_some() {
        fs::remove_file(&place)?;
    }
    writeln!(out, "{} frames in {to}", done?)?;
    Ok(())
}

fn seconds(frames: usize, fps: u16) -> f64 {
    f64::from(u32::try_from(frames).unwrap_or(u32::MAX)) / f64::from(fps.max(1))
}

/// A file of our own among those that the system throws away.
fn spare(kind: &str) -> PathBuf {
    env::temp_dir().join(format!("underpaint-{}.{kind}", process::id()))
}

/// The recordings that a scene names and that are not there.
fn lost<'a>(scene: &'a Scene, folder: &Path) -> Vec<&'a str> {
    let files = scene.sounds.iter().filter_map(|sound| sound.file.as_deref());
    files.filter(|file| !folder.join(file).is_file()).collect()
}

/// Everything that is heard in a scene. A line that was not read yet is silent.
pub(crate) fn track(scene: &Scene, folder: &Path) -> Stereo {
    let files = scene.sounds.iter().filter_map(|sound| sound.file.as_ref());
    let recordings: Recordings =
        files.filter_map(|file| Some((file.clone(), samples(&folder.join(file)).ok()?))).collect();
    mix(scene, &voice::spoken(scene), &recordings)
}

/// The samples of any file with sound that ffmpeg reads.
fn samples(file: &Path) -> Result<Vec<f32>, Fault> {
    let done = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(file)
        .args(["-vn", "-ac", "1", "-ar", &RATE.to_string(), "-f", "f32le", "-"])
        .stdin(Stdio::null())
        .output()?;
    if !done.status.success() {
        return Err(format!("{}: {}", file.display(), String::from_utf8_lossy(&done.stderr).trim()).into());
    }
    Ok(done.stdout.as_chunks::<4>().0.iter().map(|four| f32::from_le_bytes(*four)).collect())
}

/// Writes the sound small enough for a page on the internet. Without ffmpeg it stays a WAV file. The answer is its name.
pub(crate) fn save(sound: &Stereo, folder: &Path) -> Result<String, Fault> {
    let plain = folder.join("sound.wav");
    fs::write(&plain, sound.wav())?;
    let small = folder.join("sound.m4a");
    let done = Command::new("ffmpeg")
        .args(["-y", "-v", "error", "-i"])
        .arg(&plain)
        .args(["-c:a", "aac", "-b:a", "112k", "-movflags", "+faststart"])
        .arg(&small)
        .stdin(Stdio::null())
        .status();
    if !done.is_ok_and(|status| status.success()) {
        return Ok("sound.wav".to_owned());
    }
    fs::remove_file(&plain)?;
    Ok(small.file_name().and_then(OsStr::to_str).unwrap_or("sound.m4a").to_owned())
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Level, Noise, Scene, Sound, from_json};

    use super::{Captions, clock, lost, seconds};

    fn letter() -> Scene {
        from_json(&std::fs::read("../../../examples/letter.scene.json").unwrap()).unwrap()
    }

    #[test]
    fn a_clock_has_two_places_for_seconds() {
        assert_eq!((clock(4.25), clock(64.21)), ("0:04.2".to_owned(), "1:04.2".to_owned()));
        assert!((seconds(48, 24) - 2.0).abs() < 1e-9);
    }

    #[test]
    fn a_caption_comes_and_goes() {
        let mut scene = letter();
        let caption = Some("a door slams".to_owned());
        let sound = Sound {
            caption,
            start: scene.shots[0].from + 1.0,
            end: None,
            level: Level::Main,
            of: None,
            like: vec![Noise::Knock],
            file: Some("nowhere.mp3".to_owned()),
            how: None,
        };
        assert_eq!(lost(&scene, std::path::Path::new(".")).len(), 0);
        scene.sounds = vec![Sound { file: None, ..sound.clone() }];
        let captions = Captions::new(&scene, Some(2));
        let strip = |time: f32| captions.at(time, 0.0, "one", 640).unwrap().rgb;
        assert_ne!(strip(1.5), strip(0.5));
        assert_eq!(strip(30.0), strip(0.5));
        scene.sounds = vec![sound];
        assert_eq!(lost(&scene, std::path::Path::new(".")), ["nowhere.mp3"]);
    }
}
