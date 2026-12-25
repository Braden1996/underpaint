//! A finished film, read back and put beside its plan.

use std::fs;
use std::io::{self, Read as _};
use std::path::Path;
use std::process::{Command, Stdio};

use underpaint_draw::{FRAME, Picture, TIMES, compare};
use underpaint_motion::Stage;
use underpaint_pack::{Review, cuts};
use underpaint_schema::Scene;

use crate::Fault;
use crate::film::aspect;

/// Every so many pixels, one is compared with the frame before. That is enough to see a cut.
const SKIP: usize = 37;

/// Writes `review.png` and `review.json`. The answer says whether everything measured is right.
pub(crate) fn review(scene: &Scene, video: &str, to: &str, out: &mut impl io::Write) -> Result<bool, Fault> {
    let take = Take::read(scene, video)?;
    let fps = f32::from(scene.fps.max(1));
    let clock = |frame: usize| f32::from(u16::try_from(frame).unwrap_or(u16::MAX)) / fps;
    let found: Vec<f32> = cuts(&take.changes).into_iter().map(clock).collect();
    let review = underpaint_pack::review(scene, clock(take.changes.len()), &found);
    let to = Path::new(to);
    fs::create_dir_all(to)?;
    let sheet = compare(&Stage::new(scene), aspect(scene), &take.kept)?;
    fs::write(to.join("review.png"), sheet.png()?)?;
    fs::write(to.join("review.json"), serde_json::to_string_pretty(&review)? + "\n")?;
    report(&review, to, out)?;
    Ok(review.good())
}

/// Seconds beside a cut from which no frame is taken.
const CUT: f32 = 0.14;

/// What is kept of a film: three frames of each shot, and how much each frame differs from the last.
struct Take {
    kept: Vec<Picture>,
    changes: Vec<f32>,
}

impl Take {
    fn read(scene: &Scene, video: &str) -> Result<Self, Fault> {
        let mut wanted = Vec::new();
        let mut start = 0.0;
        for shot in &scene.shots {
            // A cut may come three frames late and still be right. The frame must not be from the shot before.
            let (first, last) = (start + CUT, start + (shot.seconds - CUT).max(CUT));
            wanted.extend(TIMES.map(|share| shot.seconds.mul_add(share, start).clamp(first, last)));
            start += shot.seconds;
        }
        let frame = 1.0 / f32::from(scene.fps.max(1));
        let (mut kept, mut changes, mut now) = (Vec::new(), Vec::new(), 0.0);
        let mut last: Option<Vec<u8>> = None;
        let [width, height] = size(scene);
        watch(scene, video, |rgb| {
            changes.push(last.as_ref().map_or(0.0, |last| change(last, rgb)));
            while wanted.get(kept.len()).is_some_and(|time| *time < now + frame) {
                kept.push(Picture { width, height, rgb: rgb.to_vec() });
            }
            last = Some(rgb.to_vec());
            now += frame;
        })?;
        Ok(Self { kept, changes })
    }
}

fn size(scene: &Scene) -> [usize; 2] {
    [FRAME, FRAME * usize::from(scene.picture[1]) / usize::from(scene.picture[0].max(1))]
}

/// Shows every frame of a video, small and at the pace of the scene. The answer is the size of a frame.
pub(crate) fn watch(scene: &Scene, video: &str, mut see: impl FnMut(&[u8])) -> Result<[usize; 2], Fault> {
    let [width, height] = size(scene);
    let mut child = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-i", video, "-an", "-r", &scene.fps.to_string()])
        // The whole frame stays visible, also when the model changed the shape a little.
        .args(["-vf", &format!("scale={width}:{height}"), "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("ffmpeg did not start ({error})"))?;
    let mut pipe = child.stdout.take().ok_or("ffmpeg gave no output")?;
    let mut rgb = vec![0; width * height * 3];
    let mut any = false;
    while pipe.read_exact(&mut rgb).is_ok() {
        see(&rgb);
        any = true;
    }
    if !child.wait()?.success() || !any {
        return Err(format!("{video}: ffmpeg could not read it").into());
    }
    Ok([width, height])
}

/// How much two frames differ, from 0 to 1.
fn change(from: &[u8], to: &[u8]) -> f32 {
    let pairs = from.iter().zip(to).step_by(SKIP);
    let (sum, count) = pairs.fold((0.0, 0.0), |(sum, count), (a, b)| (sum + f32::from(a.abs_diff(*b)), count + 1.0));
    if count > 0.0 { sum / count / 255.0 } else { 0.0 }
}

fn report(review: &Review, to: &Path, out: &mut impl io::Write) -> io::Result<()> {
    writeln!(out, "length {:.1} s, planned {:.1} s", review.seconds, review.planned_seconds)?;
    for cut in &review.cuts {
        let mark = if cut.good { "good " } else { "error" };
        let found = cut.found.map_or_else(|| "is missing".to_owned(), |found| format!("is at {found:.2} s"));
        writeln!(out, "{mark} the cut planned at {:.2} s {found}", cut.planned)?;
    }
    for time in &review.extra {
        writeln!(out, "error a cut at {time:.2} s that nobody planned")?;
    }
    writeln!(
        out,
        "\nOpen {}. The plan is above, the film is below. Say yes or no to each line:",
        to.join("review.png").display()
    )?;
    for shot in &review.questions {
        writeln!(out, "\n{}, {:.1} to {:.1} s", shot.shot, shot.film[0], shot.film[1])?;
        for line in &shot.lines {
            writeln!(out, "  [ ] {line}")?;
        }
    }
    Ok(())
}
