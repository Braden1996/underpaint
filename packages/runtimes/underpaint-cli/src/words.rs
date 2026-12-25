//! When each word of a recording is said. The Montreal Forced Aligner finds it on this computer, and no recording leaves it.
//!
//! The aligner and its English model are fetched once, into the cache folder of this user. Pixi puts them there, and is fetched
//! as well when this computer does not have it.

use std::env::consts::{ARCH, OS};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, id};
use std::{env, fs};

use serde::{Deserialize, Serialize};
use underpaint_sound::{Broken, Word, broken, parts, script, timed};

use crate::Fault;
use crate::voice::{cache, reason};

const PIXI: &str = "https://github.com/prefix-dev/pixi/releases/download/v0.87.0/pixi-";
const MODELS: &str = "https://github.com/MontrealCorpusTools/mfa-models/releases/download/";
/// A file of the model and where it lies among the releases.
const FILES: [(&str, &str); 2] =
    [("english_mfa.zip", "acoustic-english_mfa-v3.1.0"), ("english_us_mfa.dict", "dictionary-english_us_mfa-v3.1.0")];

/// What somebody asked for besides the words.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Options {
    cuts: Vec<f32>,
    json: bool,
}

impl Options {
    pub(crate) fn read(words: &[&str]) -> Result<Self, Fault> {
        match words {
            [] => Ok(Self::default()),
            ["--json", rest @ ..] => Ok(Self { json: true, ..Self::read(rest)? }),
            ["--cuts", cuts, rest @ ..] => {
                let cuts: Result<Vec<f32>, _> = cuts.split(',').map(|cut| cut.trim().parse()).collect();
                let cuts = cuts.map_err(|_error| "--cuts takes seconds with commas between them: 2.5,6.04")?;
                Ok(Self { cuts, ..Self::read(rest)? })
            }
            [word, ..] => Err(format!("\"{word}\" is not an option here: --cuts or --json").into()),
        }
    }
}

#[derive(Serialize)]
struct Report<'a> {
    words: &'a [Word],
    broken: &'a [Broken],
}

/// What the aligner writes.
#[derive(Deserialize)]
struct Aligned {
    tiers: Tiers,
}

#[derive(Deserialize)]
struct Tiers {
    words: Tier,
}

#[derive(Deserialize)]
struct Tier {
    entries: Vec<(f32, f32, String)>,
}

/// Writes when each word is said. The answer is whether no cut falls on one.
pub(crate) fn words(
    recording: &str,
    text: &str,
    Options { cuts, json }: Options,
    out: &mut impl io::Write,
) -> Result<bool, Fault> {
    let text = fs::read_to_string(text).map_err(|error| format!("{text}: {error}"))?;
    let text = script(&text);
    if let Some(number) = text.iter().find(|word| word.contains(|sign: char| sign.is_numeric())) {
        return Err(format!("write \"{number}\" as it is said, in letters").into());
    }
    if text.is_empty() {
        return Err("the script has no words".into());
    }
    let home = cache("words", "UNDERPAINT_WORDS")?;
    if !ready(&home) {
        // A program that reads the answer must not find this in it, so it is told beside it.
        writeln!(io::stderr(), "fetching the aligner and its model, once: about 2 GB on disk")?;
        prepare(&home)?;
    }
    let words = timed(&text, &align(&home, Path::new(recording), &text)?)
        .map_err(|word| format!("the recording does not follow the script from \"{word}\" on"))?;
    let broken = broken(&words, &cuts);
    if json {
        writeln!(out, "{}", serde_json::to_string_pretty(&Report { words: &words, broken: &broken })?)?;
    } else {
        write(&words, &broken, cuts.len(), out)?;
    }
    Ok(broken.is_empty())
}

fn write(words: &[Word], broken: &[Broken], cuts: usize, out: &mut impl io::Write) -> io::Result<()> {
    for Word { word, start, end, doubtful } in words {
        let doubt = if *doubtful { "  listen to this one: it is not in the dictionary, or was not said" } else { "" };
        writeln!(out, "{start:7.2} {end:7.2}  {word}{doubt}")?;
    }
    if cuts > 0 {
        writeln!(out)?;
    }
    for Broken { cut, word, start, end, free } in broken {
        writeln!(
            out,
            "error   cut-word       {cut:.2} s\n        the cut falls on \"{word}\", from {start:.2} to {end:.2} s"
        )?;
        writeln!(out, "        fix: cut at {free:.2} s, or let the voice go on over the cut\n")?;
    }
    if cuts > 0 {
        writeln!(out, "{} of {cuts} cuts fall on a word", broken.len())?;
    }
    Ok(())
}

fn ready(home: &Path) -> bool {
    home.join(".pixi/envs/default/conda-meta").is_dir() && FILES.iter().all(|(file, _)| home.join(file).is_file())
}

/// Puts the aligner and its model into the folder.
fn prepare(home: &Path) -> Result<(), Fault> {
    fs::create_dir_all(home)?;
    let system = match (OS, ARCH) {
        ("macos", "aarch64") => "osx-arm64",
        ("macos", _) => "osx-64",
        ("windows", _) => "win-64",
        (_, "aarch64") => "linux-aarch64",
        _ => "linux-64",
    };
    let needs = format!(
        "[workspace]\nname = \"underpaint-words\"\nchannels = [\"conda-forge\"]\nplatforms = [\"{system}\"]\n\n\
         [dependencies]\nmontreal-forced-aligner = \"3.4.5\"\n"
    );
    fs::write(home.join("pixi.toml"), needs)?;
    for (file, release) in FILES {
        if !home.join(file).is_file() {
            fetch(&format!("{MODELS}{release}/{file}"), &home.join(file))?;
        }
    }
    let known = Command::new("pixi").arg("--version").output().is_ok_and(|done| done.status.success());
    let pixi = if known { PathBuf::from("pixi") } else { pixi(home)? };
    let done = Command::new(pixi).args(["install", "--manifest-path"]).arg(home.join("pixi.toml")).output()?;
    good("the aligner could not be fetched", &done)
}

/// Fetches Pixi itself.
fn pixi(home: &Path) -> Result<PathBuf, Fault> {
    let system = match OS {
        "macos" => "apple-darwin.tar.gz",
        "windows" => "pc-windows-msvc.zip",
        _ => "unknown-linux-musl.tar.gz",
    };
    let pack = home.join("pixi.pack");
    fetch(&format!("{PIXI}{ARCH}-{system}"), &pack)?;
    // The tar of Windows and of macOS opens a zip as well.
    let done = Command::new("tar").arg("-xf").arg(&pack).arg("-C").arg(home).output()?;
    good("Pixi could not be unpacked", &done)?;
    fs::remove_file(pack)?;
    Ok(home.join(if OS == "windows" { "pixi.exe" } else { "pixi" }))
}

/// Fetches one file. A file that is only half there must not be taken for a whole one.
fn fetch(from: &str, to: &Path) -> Result<(), Fault> {
    let half = to.with_extension("half");
    let done = Command::new("curl").args(["-fsSL", "--retry", "3", "-o"]).arg(&half).arg(from).output();
    good(&format!("{from} could not be fetched"), &done.map_err(|error| format!("curl did not start: {error}"))?)?;
    Ok(fs::rename(half, to)?)
}

fn good(fault: &str, done: &Output) -> Result<(), Fault> {
    if done.status.success() { Ok(()) } else { Err(format!("{fault}: {}", reason(&done.stderr)).into()) }
}

/// The parts that the aligner finds in a recording, with their seconds.
fn align(home: &Path, recording: &Path, text: &[String]) -> Result<Vec<(f32, f32, String)>, Fault> {
    let work = env::temp_dir().join(format!("underpaint-words-{}", id()));
    fs::create_dir_all(&work)?;
    let found = aligned(home, recording, text, &work);
    fs::remove_dir_all(&work)?;
    found
}

fn aligned(home: &Path, recording: &Path, text: &[String], work: &Path) -> Result<Vec<(f32, f32, String)>, Fault> {
    let (sound, says, to) = (work.join("said.wav"), work.join("said.txt"), work.join("words.json"));
    let mut reader = Command::new("ffmpeg");
    reader.args(["-v", "error", "-nostdin", "-i"]).arg(recording);
    let done = reader.args(["-vn", "-ac", "1", "-ar", "16000"]).arg(&sound).output();
    let done = done.map_err(|error| format!("ffmpeg did not start ({error}). Install it"))?;
    good(&format!("{} has no sound to read", recording.display()), &done)?;
    let said: Vec<&str> = text.iter().flat_map(|word| parts(word)).collect();
    fs::write(&says, said.join(" "))?;
    let tools = home.join(".pixi/envs/default");
    let mut aligner = Command::new(tools.join(if OS == "windows" { "Scripts/mfa.exe" } else { "bin/mfa" }));
    // The aligner starts programs that lie beside it.
    let beside = ["bin", "Library/bin", "Scripts", ""].map(|folder| tools.join(folder));
    let known = env::var_os("PATH").unwrap_or_default();
    aligner.env("PATH", env::join_paths(beside.into_iter().chain(env::split_paths(&known)))?);
    aligner.env("MFA_ROOT_DIR", work.join("aligner")).arg("align_one").args([&sound, &says]);
    aligner.arg(home.join(FILES[1].0)).arg(home.join(FILES[0].0)).arg(&to);
    // A narrow search loses the first word after a pause.
    let done = aligner.args(["--output_format", "json", "--beam", "100", "--retry_beam", "400"]).output()?;
    good("the aligner stopped", &done)?;
    let read = fs::read(&to).map_err(|_error| "the aligner could not follow the script in this recording")?;
    let found: Aligned = serde_json::from_slice(&read)?;
    Ok(found.tiers.words.entries)
}

#[cfg(test)]
mod tests {
    use underpaint_sound::{Broken, Word};

    use super::{Options, write};

    #[test]
    fn cuts_and_json_can_stand_in_any_order() {
        let read = |words: &[&str]| Options::read(words).unwrap();
        assert_eq!(read(&["--cuts", "2.5, 6", "--json"]), read(&["--json", "--cuts", "2.5,6"]));
        assert!(Options::read(&["--cuts", "soon"]).is_err() && Options::read(&["--cut", "2"]).is_err());
    }

    #[test]
    fn a_cut_on_a_word_is_told_with_a_fix() {
        let word = Word { word: "wall".to_owned(), start: 1.0, end: 1.5, doubtful: false };
        let broken = Broken { cut: 1.2, word: word.word.clone(), start: 1.0, end: 1.5, free: 1.0 };
        let mut out = Vec::new();
        write(&[word], &[broken], 3, &mut out).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains("falls on \"wall\"") && out.contains("cut at 1.00 s"), "{out}");
        assert!(out.ends_with("1 of 3 cuts fall on a word\n"), "{out}");
    }
}
