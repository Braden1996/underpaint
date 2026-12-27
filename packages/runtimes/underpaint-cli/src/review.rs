//! A finished film, read back and put beside its plan.

use std::fs;
use std::io::{self, Read as _};
use std::path::Path;
use std::process::{Command, Stdio};

use block_in_draw::{Beside, Board, FRAME, Picture, compare};
use block_in_motion::Stage;
use block_in_schema::Scene;
use underpaint_pack::{Judged, Look, Review, VERDICT, boxes, clock, closely, cold, flow, shape};

use crate::Fault;
use crate::beside::{THINGS, load, marks, tell};
use crate::closely::sheets;
use crate::film::aspect;
use crate::people;

/// Every so many pixels, one is compared with the frame before. That is enough to see a cut.
const SKIP: usize = 37;
/// Seconds beside a cut from which no frame is taken. A cut may come three frames late and still be right.
const CUT: f32 = 0.14;
/// No more seconds than this go by without a look.
const GAP: f32 = 1.5;
/// Two looks are never closer than this.
const CLOSE: f32 = 0.3;
/// Somebody may do a thing so many seconds early or late.
const LATE: [f32; 3] = [0.0, -0.2, 0.2];

/// Writes `review.png`, `review.json`, and `film.png` with `questions.md` for somebody who has not read the script. The answer
/// says whether everything measured is right.
pub(crate) fn review(scene: &Scene, video: &str, to: &str, out: &mut impl io::Write) -> Result<bool, Fault> {
    let stage = Stage::new(scene);
    let whens = moments(&stage);
    let take = Take::read(scene, video, &whens)?;
    let fps = f32::from(scene.fps.max(1));
    let clock = |frame: usize| f32::from(u16::try_from(frame).unwrap_or(u16::MAX)) / fps;
    let clocks = |frames: Vec<usize>| frames.into_iter().map(clock).collect::<Vec<f32>>();
    let flow = flow(&take.changes);
    let mut review = underpaint_pack::review(scene, clock(take.changes.len()), &clocks(flow.cuts));
    (review.jumps, review.repeats) = (clocks(flow.leaps), clocks(flow.repeats));
    let own = load(video, FRAME)?;
    review.shape = shape(scene.picture, [own.width, own.height]);
    let unseen = match people::find(&take.kept.iter().collect::<Vec<_>>()) {
        Ok(found) => {
            review.looks = whens
                .iter()
                .zip(&found)
                .zip(&take.kept)
                .enumerate()
                .map(|(at, ((when, found), made))| when.judge(&stage, at, found, made))
                .collect();
            None
        }
        Err(error) => Some(error.to_string()),
    };

    let to = Path::new(to);
    fs::create_dir_all(to)?;
    // Where the take is really cut, or else where it should be.
    let cuts: Vec<f32> = review.cuts.iter().map(|cut| cut.found.unwrap_or(cut.planned)).collect();
    let sheets = sheets(scene, video, &cuts, to)?;
    let pairs = whens.iter().zip(take.kept).enumerate().map(|(at, (when, made))| Beside {
        shot: when.shot,
        time: when.time,
        label: format!("{} s  {}", underpaint_pack::clock(when.film), when.why),
        made,
        marks: review.looks.get(at).map_or_else(Vec::new, |look| marks(&look.judged)),
    });
    let pairs: Vec<Beside> = pairs.collect();
    let mut plainly = pairs.clone();
    for one in &mut plainly {
        one.marks.clear();
    }
    for (name, bare, pairs) in [("review.png", false, &pairs), ("film.png", true, &plainly), (THINGS, true, &pairs)] {
        let board = Board { columns: 3, width: FRAME, bare };
        fs::write(to.join(name), compare(&stage, aspect(scene), board, pairs)?.png()?)?;
    }
    fs::write(
        to.join("questions.md"),
        cold("film.png", pairs.len()) + &boxes(THINGS) + &closely(&sheets.every, sheets.cuts.as_deref()) + VERDICT,
    )?;
    let mut measured = serde_json::to_value(&review)?;
    measured["good"] = review.good().into();
    fs::write(to.join("review.json"), serde_json::to_string_pretty(&measured)? + "\n")?;
    report(&review, unseen.as_deref(), to, out)?;
    Ok(review.good())
}

/// A moment at which a take is looked at.
#[derive(Debug, Clone, PartialEq)]
struct When {
    /// The place of the shot in the scene.
    shot: usize,
    /// The second of the scene, and of the film.
    time: f32,
    film: f32,
    why: String,
}

impl When {
    fn judge(&self, stage: &Stage<'_>, at: usize, found: &[underpaint_pack::Found], made: &Picture) -> Look {
        let shot = &stage.scene().shots[self.shot];
        let last = shot.from + shot.seconds;
        let times = LATE.map(|late| (self.time + late).clamp(shot.from, last));
        let judged = Judged::best(stage, shot, &times, found)
            .with_things(stage, shot, self.time)
            .with_room(stage, shot, &times, made);
        Look { number: at + 1, shot: shot.id.clone(), film: self.film, why: self.why.clone(), judged }
    }
}

/// The start and the end of every shot, its key moments, and enough between them that nothing goes by unseen.
fn moments(stage: &Stage<'_>) -> Vec<When> {
    let keys = underpaint_desk::keys(stage);
    let mut all = Vec::new();
    let mut start = 0.0;
    for (index, shot) in stage.scene().shots.iter().enumerate() {
        let (first, last) = (start + CUT, start + (shot.seconds - CUT).max(CUT));
        let mut own = vec![(first, "the start".to_owned()), (last, "the end".to_owned())];
        for key in keys.iter().filter(|key| key.shot == shot.id && key.film > first && key.film < last) {
            // What the plan names is worth more than an end without a name.
            if let Some(near) = own.iter_mut().find(|(film, _)| (film - key.film).abs() < CLOSE) {
                near.1.clone_from(&key.why);
            } else {
                own.push((key.film, key.why.clone()));
            }
        }
        own.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut between = Vec::new();
        for pair in own.windows(2) {
            let (from, gap) = (pair[0].0, pair[1].0 - pair[0].0);
            let steps = (gap / GAP).ceil();
            let inside = (1_u16..).map(f32::from).take_while(|step| *step < steps);
            between.extend(inside.map(|step| (gap.mul_add(step / steps, from), "in between".to_owned())));
        }
        own.extend(between);
        own.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.extend(own.into_iter().map(|(film, why)| When { shot: index, time: shot.from + film - start, film, why }));
        start += shot.seconds;
    }
    all
}

/// What is kept of a film: a frame for each moment, and how much each frame differs from the last.
struct Take {
    kept: Vec<Picture>,
    changes: Vec<f32>,
}

impl Take {
    fn read(scene: &Scene, video: &str, whens: &[When]) -> Result<Self, Fault> {
        let frame = 1.0 / f32::from(scene.fps.max(1));
        let (mut kept, mut changes, mut now) = (Vec::new(), Vec::new(), 0.0);
        let mut last: Option<Vec<u8>> = None;
        let [width, height] = size(scene);
        watch(scene, video, |rgb| {
            changes.push(last.as_ref().map_or(0.0, |last| change(last, rgb)));
            while whens.get(kept.len()).is_some_and(|when| when.film < now + frame) {
                kept.push(Picture { width, height, rgb: rgb.to_vec() });
            }
            last = Some(rgb.to_vec());
            now += frame;
        })?;
        Ok(Self { kept, changes })
    }
}

pub(crate) fn size(scene: &Scene) -> [usize; 2] {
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
pub(crate) fn change(from: &[u8], to: &[u8]) -> f32 {
    let pairs = from.iter().zip(to).step_by(SKIP);
    let (sum, count) = pairs.fold((0.0, 0.0), |(sum, count), (a, b)| (sum + f32::from(a.abs_diff(*b)), count + 1.0));
    if count > 0.0 { sum / count / 255.0 } else { 0.0 }
}

fn report(review: &Review, unseen: Option<&str>, to: &Path, out: &mut impl io::Write) -> io::Result<()> {
    writeln!(out, "length {:.1} s, planned {:.1} s", review.seconds, review.planned_seconds)?;
    for cut in &review.cuts {
        let mark = if cut.good { "good " } else { "error" };
        let found = cut.found.map_or_else(|| "is missing".to_owned(), |found| format!("is at {found:.2} s"));
        writeln!(out, "{mark} the cut planned at {:.2} s {found}", cut.planned)?;
    }
    for time in &review.extra {
        writeln!(out, "error a cut at {time:.2} s that nobody planned")?;
    }
    smooth(review, out)?;
    if let Some(shape) = &review.shape {
        writeln!(out, "error {}\n      fix: {}", shape.message, shape.fix)?;
    }
    let wrong = review.looks.iter().filter(|look| !look.judged.wrong.is_empty());
    match unseen {
        Some(reason) => writeln!(out, "the people were NOT measured: {reason}")?,
        None => writeln!(
            out,
            "people measured in {} frames, {} of them not as planned",
            review.looks.len(),
            wrong.clone().count()
        )?,
    }
    let mut told = Vec::new();
    for look in wrong {
        writeln!(out, "\n  frame {}, {} s, {}: {}", look.number, clock(look.film), look.shot, look.why)?;
        tell(&look.judged, "    ", &mut told, out)?;
    }
    writeln!(
        out,
        "\nFirst give film.png, things.png, every-*.png, cuts.png and questions.md, and nothing else, to an AI that has not read the \
         script, and save what it says as answers.md. You know what was meant, and see it even where it is not. Tell the person \
         the faults first, and say so when no take is good enough."
    )?;
    writeln!(
        out,
        "\nOpen {}. The plan is above, the film is below. Say yes or no to each line,\nand where the stranger saw something else, the stranger is right:",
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

/// Where the film leaps inside a shot or stands still for a frame.
fn smooth(review: &Review, out: &mut impl io::Write) -> io::Result<()> {
    let list = |all: &[f32]| all.iter().map(|time| format!("{time:.2}")).collect::<Vec<_>>().join(", ");
    if !review.jumps.is_empty() {
        writeln!(
            out,
            "error the picture leaps inside a shot at {} s\n      fix: look at the two frames there. If the camera or the \
             room changes, a key frame near it has another camera than the plan: hold it against the plan with `match`. If \
             clothes or a place change, that change needs a start, a middle and an end of its own",
            list(&review.jumps)
        )?;
    }
    if !review.repeats.is_empty() {
        writeln!(
            out,
            "error a frame stands twice at {} s, and the movement stutters\n      fix: film it again, or make one frame of the \
             two beside it when you finish the film",
            list(&review.repeats)
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::from_json;

    use super::{CLOSE, CUT, GAP, moments};

    #[test]
    fn a_take_is_looked_at_from_start_to_end() {
        let scene = from_json(&std::fs::read("../../../examples/letter.scene.json").unwrap()).unwrap();
        let whens = moments(&Stage::new(&scene));
        for (index, _) in scene.shots.iter().enumerate() {
            assert!(whens.iter().filter(|when| when.shot == index).count() >= 2);
        }
        for pair in whens.windows(2) {
            let gap = pair[1].film - pair[0].film;
            assert!(gap > 0.0 && gap <= GAP.max(2.0 * CUT) + 1e-3, "{pair:?}");
            assert!(pair[0].shot != pair[1].shot || gap >= CLOSE - 1e-3, "{pair:?}");
        }
        assert!(whens.iter().any(|when| when.why.contains("Wren")), "{whens:?}");
    }
}
