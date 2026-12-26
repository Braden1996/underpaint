//! The film and the words that are about to be paid for, held against their scene.

use std::fs;
use std::io;
use std::path::Path;

use block_in_camera::view;
use block_in_draw::{Guide, Picture, clay};
use block_in_lint::guided;
use block_in_motion::Stage;
use block_in_schema::Scene;
use rayon::prelude::*;
use serde::Deserialize;
use underpaint_pack::{SEEDANCE_2_5, Video};

use crate::Fault;
use crate::film::aspect;
use crate::gate;
use crate::review::watch;
use crate::stretch::split;

/// Frames of the film that are looked at.
const LOOKS: u16 = 12;
/// How far a film may be from what the scene draws, from 0 to 1. A small file is a little off everywhere.
const NEAR: f32 = 0.02;
/// Seconds that the film may be longer or shorter than its scene.
const SPARE: f32 = 0.15;

const KINDS: [(Guide, &str); 3] =
    [(Guide::Plain, "the plain guide"), (Guide::Jointed, "the jointed guide"), (Guide::Empty, "the empty guide")];

/// Holds the key frames that go along against the plan, and refuses those that nobody has measured or looked at. A request that
/// is written by hand passes no other gate, and a take copies what is wrong in a key frame.
pub(crate) fn pictures(scene: &Scene, path: &str, how: &[&str], out: &mut impl io::Write) -> Result<(), Fault> {
    gate::pass(scene, path)?;
    let whole;
    let scene = if let (file, Some(_)) = split(path) {
        whole = crate::read(file)?;
        &whole
    } else {
        scene
    };
    match how {
        ["--frames", folder] => {
            let good = gate::finished(scene, path, folder, &[], out)?;
            Ok(writeln!(out, "{} key frames are measured, looked at and as planned", good.len())?)
        }
        ["--no-frames"] => gate::pictured(scene, path),
        _ => Err("say which key frames go along, with --frames <folder>, or that none does, with --no-frames. Each has to be \
                  measured and looked at before anybody pays: a take copies what is wrong in it"
            .into()),
    }
}

/// Says what the film is and what is wrong with it or with its words. The answer is whether both can be sent.
pub(crate) fn ready(scene: &Scene, video: &str, words: &str, out: &mut impl io::Write) -> Result<bool, Fault> {
    let scene = &guided(scene);
    let model = model(Path::new(words))?;
    let words = fs::read_to_string(words).map_err(|error| format!("{words}: {error}"))?;
    let planned: f32 = scene.shots.iter().map(|shot| shot.seconds).sum();
    let fps = f32::from(scene.fps.max(1));
    let wanted: Vec<f32> = (0..LOOKS).map(|look| planned * (f32::from(look) + 0.5) / f32::from(LOOKS)).collect();
    let (mut kept, mut count) = (Vec::new(), 0_u16);
    let size = watch(scene, video, |rgb| {
        let now = f32::from(count) / fps;
        if wanted.get(kept.len()).is_some_and(|time| *time < now + 1.0 / fps) {
            kept.push((now, rgb.to_vec()));
        }
        count = count.saturating_add(1);
    })?;
    let seconds = f32::from(count) / fps;
    let mut wrong = Vec::new();
    if (seconds - planned).abs() > SPARE {
        wrong.push(format!("the film is {seconds:.1} s, and the scene is {planned:.1} s"));
    }
    let known = kind(scene, size, &kept)?;
    match known {
        Some((_, name)) => writeln!(out, "{video} is {name}")?,
        None => wrong.push(format!(
            "{video} is no guide of this scene as it is now. Pack it again, and send the film in the pack: \
             the animatic is for people, and a video model copies the bodies in it"
        )),
    }
    wrong.extend(underpaint_pack::ready(&words, known.map(|(guide, _)| guide), &model));
    for line in &wrong {
        writeln!(out, "error {line}")?;
    }
    writeln!(out, "{}", if wrong.is_empty() { "ready to send" } else { "do not send this yet" })?;
    Ok(wrong.is_empty())
}

/// The model of the request beside the words. Words without a request are for the model that is taken when nobody names one.
fn model(words: &Path) -> Result<Video, Fault> {
    #[derive(Deserialize)]
    struct Request {
        model: String,
    }
    let Ok(request) = fs::read(words.with_file_name("request.json")) else { return Ok(SEEDANCE_2_5) };
    Ok(Video::named(&serde_json::from_slice::<Request>(&request)?.model)?)
}

/// The guide that the frames look most like, when they look like any.
fn kind(scene: &Scene, size: [usize; 2], kept: &[(f32, Vec<u8>)]) -> Result<Option<(Guide, &'static str)>, Fault> {
    let stage = Stage::new(scene);
    let far = KINDS.par_iter().map(|kind| {
        let all = kept.iter().map(|(time, rgb)| Ok(apart(rgb, &drawn(&stage, *time, size, kind.0)?.rgb)));
        let sum: f32 = all.collect::<Result<Vec<f32>, Fault>>()?.iter().sum();
        Ok((*kind, sum / f32::from(u16::try_from(kept.len().max(1))?)))
    });
    let far: Vec<((Guide, &'static str), f32)> = far.collect::<Result<_, Fault>>()?;
    let best = far.into_iter().min_by(|a, b| a.1.total_cmp(&b.1));
    Ok(best.filter(|(_, far)| *far < NEAR && !kept.is_empty()).map(|(kind, _)| kind))
}

fn drawn(stage: &Stage<'_>, film: f32, [width, height]: [usize; 2], guide: Guide) -> Result<Picture, Fault> {
    let mut left = film;
    let mut shots = stage.scene().shots.iter();
    let shot = shots.find(|shot| {
        let here = left < shot.seconds;
        left -= if here { 0.0 } else { shot.seconds };
        here
    });
    let shot = shot.ok_or("the film is longer than its scene")?;
    let time = shot.from + left;
    let view = view(stage, shot, time, aspect(stage.scene())).ok_or("a shot shows nobody")?;
    let moment = stage.filmed(shot, time);
    // Drawn large and made small, as the film was.
    let (wide, high) = (width * 2, height * 2);
    let large = clay(&moment, &view, wide, high, guide);
    Ok(halved(&large))
}

fn halved(large: &Picture) -> Picture {
    let (width, height) = (large.width / 2, large.height / 2);
    let mut rgb = Vec::with_capacity(width * height * 3);
    let at = |x: usize, y: usize, band: usize| u16::from(large.rgb[(y * large.width + x) * 3 + band]);
    for y in 0..height {
        for x in 0..width {
            for band in 0..3 {
                let (x, y) = (x * 2, y * 2);
                let sum = at(x, y, band) + at(x + 1, y, band) + at(x, y + 1, band) + at(x + 1, y + 1, band);
                rgb.push(u8::try_from(sum / 4).unwrap_or(u8::MAX));
            }
        }
    }
    Picture { width, height, rgb }
}

/// How far two pictures are apart, from 0 to 1.
fn apart(one: &[u8], other: &[u8]) -> f32 {
    let (sum, count) = one
        .iter()
        .zip(other)
        .fold((0.0_f32, 0.0_f32), |(sum, count), (a, b)| (sum + f32::from(a.abs_diff(*b)), count + 1.0));
    sum / count.max(1.0) / 255.0
}
