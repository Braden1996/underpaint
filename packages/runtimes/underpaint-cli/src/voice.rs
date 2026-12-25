//! Spoken lines, read by a free model on this computer. No line leaves it.
//!
//! The model and the program that runs it are fetched once, on the first line that is ever read, into the cache folder of
//! this user. A line that was read stays there, and is read again only after its words, its voice or its length change.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::{env, io};

use serde::Serialize;
use underpaint_schema::{Action, Performer, Reader, Scene};
use underpaint_sound::{RATE, Spoken};

use crate::Fault;

const READ: &str = include_str!("read-lines.effect.mjs");
const NEEDS: &str = "{ \"private\": true, \"type\": \"module\", \"dependencies\": { \"kokoro-js\": \"1.2.1\" } }\n";
/// Another number after a change to how lines are read, so that old ones are not used.
const WAY: u8 = 1;
/// Samples in a second of what the model reads.
const READ_RATE: f32 = 24_000.0;

const MEN: [Reader; 6] = [Reader::George, Reader::Michael, Reader::Fenrir, Reader::Fable, Reader::Puck, Reader::Lewis];
const WOMEN: [Reader; 6] =
    [Reader::Emma, Reader::Heart, Reader::Bella, Reader::Isabella, Reader::Sarah, Reader::Nicole];

/// Only one program reads at a time: it uses every core, and the second would fetch the model again.
static READS: Mutex<()> = Mutex::new(());

/// One line of a scene and the file that it is read into.
#[derive(Debug, Clone, PartialEq, Serialize)]
struct Line {
    text: String,
    voice: &'static str,
    pitch: f32,
    seconds: f32,
    file: PathBuf,
    #[serde(skip)]
    who: String,
    #[serde(skip)]
    start: f32,
}

/// The voice of everybody in the cast: their own, or one that nobody else in the scene has.
fn voices(cast: &[Performer]) -> BTreeMap<&str, (Reader, f32)> {
    let mut taken: Vec<Reader> = cast.iter().filter_map(|person| Some(person.voice.as_ref()?.like)).collect();
    let mut found = BTreeMap::new();
    for person in cast {
        let voice = person.voice.as_ref().map_or_else(
            || {
                let all = if woman(person) { WOMEN } else { MEN };
                let free = all.into_iter().find(|reader| !taken.contains(reader)).unwrap_or(all[0]);
                taken.push(free);
                (free, 1.0)
            },
            |voice| (voice.like, voice.pitch.clamp(0.7, 1.4)),
        );
        found.insert(person.id.as_str(), voice);
    }
    found
}

/// Whether the words about somebody call them a woman.
fn woman(person: &Performer) -> bool {
    let words = person.look.iter().flat_map(|look| look.split(|sign: char| !sign.is_alphabetic()));
    let words: BTreeSet<String> = words.map(str::to_lowercase).collect();
    ["woman", "girl", "she", "her", "lady", "queen", "priestess", "mother", "daughter", "female"]
        .iter()
        .any(|word| words.contains(*word))
}

fn lines(scene: &Scene, home: &Path) -> Vec<Line> {
    let voices = voices(&scene.cast);
    let mut found = Vec::new();
    for person in &scene.cast {
        for action in &person.actions {
            let Action::Say { line, start, end, .. } = action else { continue };
            let Some((reader, pitch)) = voices.get(person.id.as_str()) else { continue };
            let seconds = (end - start).max(0.2);
            let mut sum = DefaultHasher::new();
            (WAY, line, reader.code(), pitch.to_bits(), seconds.to_bits()).hash(&mut sum);
            found.push(Line {
                text: line.clone(),
                voice: reader.code(),
                pitch: *pitch,
                seconds,
                file: home.join("lines").join(format!("{:016x}.f32", sum.finish())),
                who: person.id.clone(),
                start: *start,
            });
        }
    }
    found
}

/// The folder of the model and of the lines that were read. `UNDERPAINT_VOICE` names another.
fn home() -> Result<PathBuf, Fault> {
    cache("voice", "UNDERPAINT_VOICE")
}

/// A folder of ours in the cache of this user, or the one that a variable names.
pub(crate) fn cache(name: &str, variable: &str) -> Result<PathBuf, Fault> {
    if let Some(folder) = env::var_os(variable) {
        return Ok(PathBuf::from(folder));
    }
    let user = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")).map(PathBuf::from);
    let user = user.ok_or_else(|| format!("this user has no home folder. Name one in {variable}"))?;
    let cache = env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
    let usual = if cfg!(target_os = "macos") { "Library/Caches" } else { ".cache" };
    Ok(cache.unwrap_or_else(|| user.join(usual)).join("underpaint").join(name))
}

/// Every line of the scene that was read already. This is quick, and starts nothing.
pub(crate) fn spoken(scene: &Scene) -> Vec<Spoken> {
    let Ok(home) = home() else { return Vec::new() };
    let read = |line: Line| {
        let samples = higher(&fs::read(&line.file).ok()?, line.pitch);
        Some(Spoken { who: line.who, start: line.start, samples })
    };
    lines(scene, &home).into_iter().filter_map(read).collect()
}

/// Whether a line of these scenes was not read yet.
pub(crate) fn missing(scenes: &[&Scene]) -> bool {
    home().is_ok_and(|home| scenes.iter().any(|scene| lines(scene, &home).iter().any(|line| !line.file.is_file())))
}

/// Reads every line that was not read yet. The first time, this fetches the model.
pub(crate) fn read(scenes: &[&Scene]) -> Result<(), Fault> {
    if !missing(scenes) {
        return Ok(());
    }
    let _one = READS.lock().unwrap_or_else(PoisonError::into_inner);
    let home = home()?;
    let mut all: Vec<Line> = scenes.iter().flat_map(|scene| lines(scene, &home)).collect();
    all.retain(|line| !line.file.is_file());
    all.sort_by(|one, other| one.file.cmp(&other.file));
    all.dedup_by(|one, other| one.file == other.file);
    if all.is_empty() {
        return Ok(());
    }
    fs::create_dir_all(home.join("lines"))?;
    prepare(&home)?;
    let mut child = [["node", "--no-warnings"], ["bun", "run"]]
        .into_iter()
        .find_map(|[program, option]| {
            let mut command = Command::new(program);
            command.args([option, "read-lines.mjs"]).current_dir(&home);
            // Bun asks for a proxy by itself, and Node only when it is told to.
            command.env("NODE_USE_ENV_PROXY", "1");
            command.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().ok()
        })
        .ok_or("spoken lines need Node 22.18 or later, or Bun")?;
    if let Some(mut pipe) = child.stdin.take() {
        // A program that ended early says why itself.
        drop(pipe.write_all(&serde_json::to_vec(&all)?));
    }
    let done = child.wait_with_output()?;
    all_there(&all, &done.stderr)
}

/// Whether every line was read. On some Macs the model crashes as it closes, after it wrote them all, so how the program
/// ended says nothing.
fn all_there(lines: &[Line], said: &[u8]) -> Result<(), Fault> {
    if lines.iter().all(|line| line.file.is_file()) {
        return Ok(());
    }
    Err(format!("the voices could not be read: {}", reason(said)).into())
}

/// Puts the program that reads into the folder, with what it needs.
fn prepare(home: &Path) -> Result<(), Fault> {
    fs::write(home.join("read-lines.mjs"), READ)?;
    let known = fs::read_to_string(home.join("package.json")).is_ok_and(|text| text == NEEDS);
    if known && home.join("node_modules/kokoro-js").is_dir() {
        return Ok(());
    }
    fs::write(home.join("package.json"), NEEDS)?;
    let run = |program: &str| Command::new(program).arg("install").current_dir(home).output();
    let done = run("bun").or_else(|_error| run("npm"));
    let done = done.map_err(|error| format!("spoken lines need Bun or npm once, to fetch the reader: {error}"))?;
    if done.status.success() {
        return Ok(());
    }
    // The next run has to try again.
    drop::<io::Result<()>>(fs::remove_file(home.join("package.json")));
    Err(format!("the reader could not be fetched: {}", reason(&done.stderr)).into())
}

/// The first line of a report that names a fault.
pub(crate) fn reason(said: &[u8]) -> String {
    let said = String::from_utf8_lossy(said);
    // A program may print a page of its own packed code first, in one line.
    let mut lines = said.lines().map(str::trim).filter(|line| !line.is_empty() && line.len() < 400);
    let first = lines.clone().find(|line| line.to_lowercase().contains("error"));
    first.or_else(|| lines.next()).unwrap_or("it gave no reason").to_owned()
}

/// The samples of a file at the rate of the film. A pitch above 1 plays them faster, and the body that speaks is then
/// smaller too.
fn higher(file: &[u8], pitch: f32) -> Vec<f32> {
    let samples: Vec<f32> = file.as_chunks::<4>().0.iter().map(|four| f32::from_le_bytes(*four)).collect();
    #[expect(clippy::cast_precision_loss, reason = "48000 is exact")]
    let step = f64::from(pitch * READ_RATE / RATE as f32);
    let at = |index: usize| samples.get(index).copied().unwrap_or(0.0);
    (0_u32..)
        .map(|count| f64::from(count) * step)
        .map_while(|place| {
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a line has a few samples")]
            let index = place as usize;
            #[expect(clippy::cast_possible_truncation, reason = "a share needs no more")]
            let share = place.fract() as f32;
            let (before, one, next, after) =
                (at(index.saturating_sub(1)), samples.get(index)?, at(index + 1), at(index + 2));
            // A smooth curve through four samples. A straight line would hiss.
            let bend = (before - after + 3.0 * (next - one)) * share + 2.0 * before - 5.0 * one + 4.0 * next - after;
            Some(one + 0.5 * share * (next - before + share * bend))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Reader, Scene, Voice, from_json};

    use super::{all_there, higher, lines, reason, voices};

    fn letter() -> Scene {
        from_json(&std::fs::read("../../../examples/letter.scene.json").unwrap()).unwrap()
    }

    #[test]
    fn nobody_shares_a_voice_unless_the_script_says_so() {
        let mut scene = letter();
        scene.cast[0].look = Some("A young woman in a green coat".to_owned());
        scene.cast[1].voice = Some(Voice { like: Reader::Emma, pitch: 9.0, how: None });
        let found = voices(&scene.cast);
        assert_eq!(found[scene.cast[1].id.as_str()], (Reader::Emma, 1.4));
        assert_eq!(found[scene.cast[0].id.as_str()], (Reader::Heart, 1.0));
    }

    #[test]
    fn a_line_is_read_again_only_when_it_sounds_different() {
        let mut scene = letter();
        let home = std::path::Path::new("voice");
        let before = lines(&scene, home);
        assert_ne!(before, []);
        for person in &mut scene.cast {
            person.at[0] += 1.0;
        }
        assert_eq!(lines(&scene, home), before);
        let who = scene.cast.iter_mut().find(|person| person.id == before[0].who).unwrap();
        who.voice = Some(Voice { like: Reader::Santa, pitch: 0.9, how: None });
        assert_ne!(lines(&scene, home)[0].file, before[0].file);
    }

    #[test]
    fn a_higher_voice_is_shorter() {
        let file: Vec<u8> = (0..2400_u16).flat_map(|at| (f32::from(at) / 2400.0).to_le_bytes()).collect();
        let (plain, high) = (higher(&file, 1.0), higher(&file, 1.25));
        assert_eq!((plain.len(), high.len()), (4800, 3840));
        assert!((plain[2401] - 1200.5 / 2400.0).abs() < 1e-4);
    }

    #[test]
    fn lines_that_are_there_count_however_the_reader_ended() {
        let home = std::env::temp_dir().join(format!("underpaint-lines-{}", std::process::id()));
        std::fs::create_dir_all(home.join("lines")).unwrap();
        let all = lines(&letter(), &home);
        let crash = b"libc++abi: terminating due to an error: mutex lock failed";
        assert!(all_there(&all, crash).unwrap_err().to_string().contains("mutex lock failed"));
        for line in &all {
            std::fs::write(&line.file, [0; 4]).unwrap();
        }
        all_there(&all, crash).unwrap();
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_fault_is_told_in_one_line() {
        assert_eq!(reason(b"at run.js\n\n  Error: no network\n at x"), "Error: no network");
        assert_eq!(reason(b""), "it gave no reason");
    }
}
