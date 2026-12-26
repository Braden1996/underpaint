//! Listens to a sound for somebody who cannot: numbers, words about them, and a picture.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;
use underpaint_sounds::{Found, Kind, Measured, RATE, measure};

use super::store::{Store, read, write};
use super::web;
use crate::Fault;
use crate::local::reason;

/// What is measured of a long recording, in seconds.
const LONGEST: &str = "600";
/// Hits that are written one by one.
const HITS: usize = 24;

#[derive(Deserialize)]
struct Probed {
    streams: Vec<Stream>,
}

#[derive(Deserialize)]
struct Stream {
    channels: usize,
}

/// ffmpeg that opens this one file and nothing that the file names.
fn tool(name: &str) -> Command {
    let mut command = Command::new(name);
    command.args(["-v", "error", "-protocol_whitelist", "file,pipe"]).stdin(Stdio::null());
    command
}

fn run(command: &mut Command) -> Result<Vec<u8>, Fault> {
    let name = command.get_program().to_string_lossy().into_owned();
    let done = command.output().map_err(|error| format!("listening needs ffmpeg and ffprobe. {name}: {error}"))?;
    if done.status.success() { Ok(done.stdout) } else { Err(format!("{name} says: {}", reason(&done.stderr)).into()) }
}

/// Measures any file with sound.
pub(super) fn measured(file: &Path, kind: Kind) -> Result<Measured, Fault> {
    let probe = ["-select_streams", "a:0", "-show_entries", "stream=channels", "-of", "json"];
    let probed: Probed = serde_json::from_slice(&run(tool("ffprobe").args(probe).arg(file))?)?;
    let channels = probed.streams.first().ok_or("there is no sound in it")?.channels.clamp(1, 2);
    let mut decode = tool("ffmpeg");
    decode.arg("-i").arg(file).args(["-map", "0:a:0", "-t", LONGEST, "-ac", &channels.to_string()]);
    let bytes = run(decode.args(["-ar", &RATE.to_string(), "-f", "f32le", "-"]))?;
    let mut sides = vec![Vec::with_capacity(bytes.len() / 4 / channels); channels];
    for (index, four) in bytes.as_chunks::<4>().0.iter().enumerate() {
        sides[index % channels].push(f32::from_le_bytes(*four));
    }
    Ok(measure(&sides, kind == Kind::Music))
}

/// What a sound is like. It is fetched and measured once.
pub(super) fn heard(store: &Store, one: &Found) -> Result<(PathBuf, Measured), Fault> {
    let file = web::file(store, one)?;
    let known = store.place("heard", &one.id, "json");
    if let Some(measured) = read(&known)? {
        return Ok((file, measured));
    }
    // What is long has a tempo and a key, or none is found.
    let kind = if one.seconds.is_some_and(|seconds| seconds > 30.0) { Kind::Music } else { Kind::Effect };
    let measured = measured(&file, kind).inspect_err(|_| web::forget(store, one))?;
    write(&known, &serde_json::to_vec(&measured)?)?;
    Ok((file, measured))
}

/// A picture of a file: time from left to right, pitch from low to high, and how loud each is.
fn picture(store: &Store, id: &str, file: &Path) -> Result<PathBuf, Fault> {
    let place = store.place("heard", id, "png");
    if !place.is_file() {
        let part = place.with_extension("part.png");
        let draw = ["-t", LONGEST, "-lavfi", "showspectrumpic=s=960x320:scale=log:fscale=log", "-frames:v", "1", "-y"];
        run(tool("ffmpeg").arg("-i").arg(file).args(draw).arg(&part))?;
        fs::rename(part, &place)?;
    }
    Ok(place)
}

/// Writes what a sound is like, and gives the file of its picture.
pub(super) fn tell(store: &Store, id: &str, out: &mut impl io::Write) -> Result<PathBuf, Fault> {
    let one = store.found(id)?;
    let (file, measured) = heard(store, &one).map_err(|error| format!("{id}: {error}"))?;
    writeln!(out, "{}", super::line(&one))?;
    write!(out, "{}", numbers(&measured))?;
    picture(store, id, &file)
}

/// The numbers in words.
fn numbers(one: &Measured) -> String {
    let mut all = vec![
        ("length", format!("{:.2} s, {}", one.seconds, if one.channels == 1 { "mono" } else { "stereo" })),
        ("loudness", format!("{:.1} LUFS, peak {:.1} dB", one.loudness, one.peak)),
        ("background", format!("{:.0} dB, {}", one.floor, quiet(one))),
        ("evenness", format!("goes up and down by {:.1} dB, {}", one.uneven, even(one))),
    ];
    let hits: Vec<String> = one.hits.iter().take(HITS).map(|hit| format!("{:.2} ({:.0})", hit.at, hit.peak)).collect();
    let more = if one.hits.len() > HITS { format!(" and {} more", one.hits.len() - HITS) } else { String::new() };
    all.push(("hits", if hits.is_empty() { "none".to_owned() } else { format!("{}{more}", hits.join(", ")) }));
    if let Some(tail) = one.tail {
        all.push(("dies away", format!("in about {tail:.2} s, {}", room(tail))));
    }
    if let Some(round) = one.round {
        let (from, until) = (round.from, round.until);
        all.push(("loops", format!("from {from:.1} to {until:.1} s, {:.1} dB apart at the seam", round.apart)));
    }
    if let Some(tempo) = one.tempo {
        all.push(("tempo", format!("about {tempo:.0} beats a minute, or half or double that")));
    }
    if let Some(key) = &one.key {
        all.push(("key", format!("{}{}", key.name, if key.sure { "" } else { ", not sure" })));
    }
    let lines: Vec<String> = all.into_iter().map(|(name, value)| format!("    {name:<10} {value}")).collect();
    lines.join("\n") + "\n"
}

/// How far the background lies below the loudest moment.
fn quiet(one: &Measured) -> &'static str {
    match one.peak - one.floor {
        under if under > 55.0 => "clean",
        under if under > 35.0 => "some noise or room",
        _ => "the sound never stops, or it is noisy",
    }
}

fn even(one: &Measured) -> &'static str {
    match one.uneven {
        steady if steady < 3.0 => "steady enough for a background",
        _ if one.tempo.is_some() => "it swells and rests",
        _ => "it happens in moments",
    }
}

fn room(tail: f32) -> &'static str {
    match tail {
        long if long < 0.35 => "dry: it fits any room once that room's echo is laid on it",
        long if long < 0.9 => "a room, or a thing that rings on",
        _ => "a hall, or a thing that rings long. It will not fit a small room",
    }
}

#[cfg(test)]
mod tests {
    use underpaint_sounds::{Hit, Measured};

    use super::numbers;

    #[test]
    fn numbers_say_what_they_mean() {
        let hits = (0_u8..30).map(|index| Hit { at: f32::from(index), peak: -6.0 }).collect();
        let one = Measured { peak: -6.0, floor: -70.0, uneven: 9.0, tail: Some(0.2), hits, ..Measured::default() };
        let said = numbers(&one);
        assert!(said.contains("clean") && said.contains("dry") && said.contains("and 6 more"), "{said}");
        assert!(!said.contains("tempo") && !said.contains("loops"));
    }
}
