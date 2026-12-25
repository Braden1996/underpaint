//! Pictures of a scene, written to files.

use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use rayon::prelude::*;
use underpaint_camera::{View, view};
use underpaint_draw::{Detail, Guide, Picture, clay, frame, slate_height};
use underpaint_motion::Stage;
use underpaint_schema::{Scene, Shot};

use crate::Fault;
use crate::animatic::Captions;

/// Frames drawn at once, so that a long film does not fill the memory.
const BATCH: usize = 96;

pub(crate) fn aspect(scene: &Scene) -> f32 {
    let [width, height] = scene.picture;
    f32::from(width) / f32::from(height.max(1))
}

pub(crate) fn sheet(scene: &Scene, to: &str) -> Result<(), Fault> {
    let picture = underpaint_draw::sheet(&Stage::new(scene), aspect(scene))?;
    Ok(fs::write(to, picture.png()?)?)
}

pub(crate) fn plan(scene: &Scene, to: &str) -> Result<(), Fault> {
    let picture = underpaint_draw::plan(&Stage::new(scene), aspect(scene))?;
    Ok(fs::write(to, picture.png()?)?)
}

/// One frame as a PNG, by its time in the film. With a guide it is the frame that the video model gets.
pub(crate) fn still(scene: &Scene, seconds: f32, guide: Option<Guide>) -> Result<Vec<u8>, Fault> {
    still_of(scene, seconds, usize::from(scene.picture[0]), guide)
}

/// The same, this many pixels wide. A small one is ready much sooner.
pub(crate) fn still_of(scene: &Scene, seconds: f32, width: usize, guide: Option<Guide>) -> Result<Vec<u8>, Fault> {
    let [wide, high] = scene.picture.map(usize::from);
    let width = width.clamp(16, wide.max(16));
    let height = (high * width).div_ceil(wide.max(1));
    let mut left = seconds.max(0.0);
    for shot in &scene.shots {
        if left < shot.seconds {
            let (stage, time) = (Stage::new(scene), shot.from + left);
            let view = camera(&stage, shot, time)?;
            let moment = stage.filmed(shot, time);
            let picture = match guide {
                Some(guide) => clay(&moment, &view, width, height, guide),
                None => frame(scene, &moment, &view, width, height, Detail::Fine),
            };
            return Ok(picture.png()?);
        }
        left -= shot.seconds;
    }
    Err(format!("the film ends before {seconds} s").into())
}

/// The place as each shot sees it in its middle, without people and what they hold: `<shot>.png`.
pub(crate) fn plates(scene: &Scene, to: &str) -> Result<(), Fault> {
    let stage = Stage::new(scene);
    let [width, height] = scene.picture.map(usize::from);
    fs::create_dir_all(to)?;
    scene.shots.par_iter().try_for_each(|shot| {
        let time = shot.seconds.mul_add(0.5, shot.from);
        let mut moment = stage.filmed(shot, time);
        moment.people.clear();
        moment.props.retain(|prop| stage.state(&prop.id, time).held.is_none());
        let picture = frame(scene, &moment, &camera(&stage, shot, time)?, width, height, Detail::Fine);
        Ok(fs::write(Path::new(to).join(format!("{}.png", shot.id)), picture.png()?)?)
    })
}

/// Who the film is for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum For {
    /// In colour and with captions, for a person who judges the plan.
    Eyes,
    /// One colour for each person, for a video model, and out of focus by so many pixels.
    Model(Guide, usize),
}

/// Draws the shots of one scene or more in the order they are cut together, over the sound in a file. The answer is the
/// number of frames.
pub(crate) fn film(scenes: &[Scene], to: &str, who: For, sound: Option<&Path>) -> Result<usize, Fault> {
    let first = scenes.first().ok_or("there is no scene to film")?;
    if let Some(other) = scenes.iter().find(|one| (one.fps, one.picture) != (first.fps, first.picture)) {
        return Err(format!("\"{}\" and \"{}\" need the same fps and the same picture", first.id, other.id).into());
    }
    let mut write = if Path::new(to).extension().is_some_and(|extension| extension == "mp4") {
        let [width, height] = first.picture.map(usize::from);
        let strip = if who == For::Eyes { slate_height(width) } else { 0 };
        Output::video([width, height + strip], first.fps, to, sound)?
    } else {
        fs::create_dir_all(to)?;
        Output::Folder(to.to_owned())
    };
    let mut done = 0;
    for (index, scene) in scenes.iter().enumerate() {
        let number = (scenes.len() > 1).then_some(index + 1);
        let captions = (who == For::Eyes).then(|| Captions::new(scene, number));
        done += shoot(scene, &mut write, done, who, captions.as_ref())?;
    }
    write.finish()?;
    Ok(done)
}

/// The seconds of a shot at which its frames are drawn.
fn times(scene: &Scene, shot: &Shot) -> impl Iterator<Item = f32> {
    let (fps, seconds) = (f32::from(scene.fps.max(1)), shot.seconds);
    (0_u16..).map(move |count| f32::from(count) / fps).take_while(move |time| time + 0.5 / fps < seconds)
}

pub(crate) fn frames(scene: &Scene, shot: &Shot) -> usize {
    times(scene, shot).count()
}

/// One frame that has to be drawn.
struct Due<'a> {
    shot: &'a Shot,
    /// The second of the shot, and of the scene's film at which the shot starts.
    time: f32,
    starts: f32,
}

/// Adds one scene to the film. `done` frames are there already.
fn shoot(
    scene: &Scene,
    write: &mut Output,
    done: usize,
    who: For,
    captions: Option<&Captions>,
) -> Result<usize, Fault> {
    let stage = Stage::new(scene);
    let mut due: Vec<Due<'_>> = Vec::new();
    let mut starts = 0.0;
    for shot in &scene.shots {
        due.extend(times(scene, shot).map(|time| Due { shot, time, starts }));
        starts += shot.seconds;
    }
    let before = f32::from(u16::try_from(done).unwrap_or(u16::MAX)) / f32::from(scene.fps.max(1));
    let draw = |Due { shot, time, starts }: &Due<'_>| -> Result<Picture, Fault> {
        let picture = film_frame(&stage, shot, shot.from + time, who)?;
        let Some(captions) = captions else { return Ok(picture) };
        let film = starts + time;
        let strip = captions.at(film, before + film, &shot.id, picture.width)?;
        Ok(picture.over(&strip))
    };
    for (batch, part) in due.chunks(BATCH).enumerate() {
        let drawn: Vec<Picture> = part.par_iter().map(draw).collect::<Result<_, _>>()?;
        write.add(done + batch * BATCH, &drawn)?;
    }
    Ok(due.len())
}

fn film_frame(stage: &Stage<'_>, shot: &Shot, time: f32, who: For) -> Result<Picture, Fault> {
    let [width, height] = stage.scene().picture.map(usize::from);
    let (moment, view) = (stage.filmed(shot, time), camera(stage, shot, time)?);
    Ok(match who {
        For::Eyes => frame(stage.scene(), &moment, &view, width, height, Detail::Quick),
        For::Model(guide, blur) => clay(&moment, &view, width, height, guide).blurred(blur),
    })
}

pub(crate) fn camera(stage: &Stage<'_>, shot: &Shot, time: f32) -> Result<View, Fault> {
    let found = view(stage, shot, time, aspect(stage.scene()));
    found.ok_or_else(|| format!("{}: nothing is named \"{}\"", shot.id, shot.of).into())
}

/// Where the frames go.
enum Output {
    Folder(String),
    Video(std::process::Child),
}

impl Output {
    /// ffmpeg writes the video, because every system has a trusted build of it.
    fn video([width, height]: [usize; 2], fps: u16, to: &str, sound: Option<&Path>) -> Result<Self, Fault> {
        let mut command = Command::new("ffmpeg");
        command.args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24"]).args([
            "-s",
            &format!("{width}x{height}"),
            "-r",
            &fps.to_string(),
            "-i",
            "-",
        ]);
        if let Some(sound) = sound {
            command.arg("-i").arg(sound).args(["-c:a", "aac", "-b:a", "192k"]);
        }
        let child = command
            .args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "14", "-pix_fmt", "yuv420p"])
            .args(["-movflags", "+faststart", to])
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|error| format!("ffmpeg did not start ({error}). Install it, or give a folder to get frames"))?;
        Ok(Self::Video(child))
    }

    fn add(&mut self, first: usize, frames: &[Picture]) -> Result<(), Fault> {
        match self {
            Self::Folder(to) => frames.par_iter().enumerate().try_for_each(|(index, frame)| {
                let name = format!("{:05}.png", first + index + 1);
                Ok(fs::write(Path::new(to).join(name), frame.png()?)?)
            }),
            Self::Video(child) => {
                let pipe = child.stdin.as_mut().ok_or("ffmpeg closed its input")?;
                frames.iter().try_for_each(|frame| Ok(pipe.write_all(&frame.rgb)?))
            }
        }
    }

    fn finish(self) -> Result<(), Fault> {
        if let Self::Video(mut child) = self {
            drop(child.stdin.take());
            if !child.wait()?.success() {
                return Err("ffmpeg could not write the video".into());
            }
        }
        Ok(())
    }
}
