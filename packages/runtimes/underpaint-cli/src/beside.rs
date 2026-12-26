//! One finished picture beside the frame of the plan that it was made from.

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use block_in_draw::{Beside, Board, Mark, Picture, compare};
use block_in_motion::Stage;
use block_in_schema::Scene;
use underpaint_pack::{Found, Judged, VERDICT, boxes, clock, cold, named, shape};

use crate::Fault;
use crate::film::aspect;
use crate::people;

/// The width at which a picture is measured and shown.
pub(crate) const WIDTH: usize = 1040;
/// The picture with a numbered box where the plan has each of its things.
pub(crate) const THINGS: &str = "things.png";

/// Writes `match.png`, `match.json`, and `questions.md` for somebody who has not read the script. The answer says whether
/// everything measured is as planned.
pub(crate) fn beside(
    scene: &Scene,
    seconds: f32,
    picture: &str,
    to: &str,
    json: bool,
    out: &mut impl io::Write,
) -> Result<bool, Fault> {
    let made = load(picture, WIDTH)?;
    let found = people::find(&[&made])?;
    let judged = judged(scene, seconds, &made, found.first().map_or(&[], Vec::as_slice))?;
    let to = Path::new(to);
    let answers = write(scene, seconds, picture, (&judged, made), to)?;
    if json {
        writeln!(out, "{answers}")?;
        return Ok(judged.wrong.is_empty());
    }
    tell(&judged, "", &mut Vec::new(), out)?;
    if judged.wrong.is_empty() {
        writeln!(out, "the people that could be measured are as planned")?;
    }
    if !judged.things.is_empty() {
        writeln!(
            out,
            "\nThe plan has these things. Nothing here looks for them. Hold the stranger's answers against them:"
        )?;
        for thing in &judged.things {
            writeln!(out, "  [ ] box {}: {}", thing.number, thing.look)?;
        }
    }
    writeln!(
        out,
        "\nOpen {}. Nothing here knows who is who, or whether it looks filmed. Give the picture and questions.md to an AI that \
         has not read the script, and hold its answers against the plan.",
        to.join("match.png").display()
    )?;
    Ok(judged.wrong.is_empty())
}

/// Everything that a machine can measure in a finished picture.
pub(crate) fn judged(scene: &Scene, seconds: f32, made: &Picture, found: &[Found]) -> Result<Judged, Fault> {
    let (index, time) = at(scene, seconds)?;
    let shot = &scene.shots[index];
    let stage = Stage::new(scene);
    let mut judged = Judged::best(&stage, shot, &[time], found).with_things(&stage, shot, time).with_room(
        &stage,
        shot,
        &[time],
        made,
    );
    judged.wrong.splice(0..0, shape(scene.picture, [made.width, made.height]));
    Ok(judged)
}

/// Writes what was measured: for a person, for a program, and for a stranger. The answer is the text for the program.
pub(crate) fn write(
    scene: &Scene,
    seconds: f32,
    picture: &str,
    (judged, made): (&Judged, Picture),
    to: &Path,
) -> Result<String, Fault> {
    let (index, time) = at(scene, seconds)?;
    let stage = Stage::new(scene);
    fs::create_dir_all(to)?;
    let label = format!("{} at {} s: the plan above, the picture below", scene.shots[index].id, clock(seconds));
    let pair = [Beside { shot: index, time, label, marks: marks(judged), made }];
    let board = Board { columns: 1, width: WIDTH, bare: false };
    fs::write(to.join("match.png"), compare(&stage, aspect(scene), board, &pair)?.png()?)?;
    let answers = serde_json::to_string_pretty(judged)?;
    fs::write(to.join("match.json"), format!("{answers}\n"))?;
    let name = Path::new(picture).file_name().map_or_else(|| picture.into(), |name| name.to_string_lossy());
    let mut questions = cold(&name, 1);
    if !judged.things.is_empty() {
        fs::write(to.join(THINGS), compare(&stage, aspect(scene), Board { bare: true, ..board }, &pair)?.png()?)?;
        questions.push_str(&boxes(THINGS));
    }
    questions.push_str(VERDICT);
    fs::write(to.join("questions.md"), questions)?;
    Ok(answers)
}

/// Each person in numbers, then what is wrong. How to repair it is said once for each kind of fault.
pub(crate) fn tell(
    judged: &Judged,
    before: &str,
    told: &mut Vec<&'static str>,
    out: &mut impl io::Write,
) -> io::Result<()> {
    for pair in &judged.people {
        let who = named(&pair.who);
        let planned = pair.planned.tall() * 100.0;
        match pair.found {
            Some(found) => writeln!(
                out,
                "{before}{who:<14}{:.0}% of the height, planned {planned:.0}%{}",
                found.tall() * 100.0,
                if judged.unsure.contains(&pair.who) { ", not judged" } else { "" }
            )?,
            None => writeln!(out, "{before}{who:<14}not found, planned {planned:.0}%")?,
        }
    }
    for wrong in &judged.wrong {
        writeln!(out, "{before}error {:<8}{}", wrong.kind, wrong.message)?;
        if !told.contains(&wrong.kind) {
            writeln!(out, "{before}      fix: {}", wrong.fix)?;
            told.push(wrong.kind);
        }
    }
    Ok(())
}

/// Round everybody who was found, and in broken lines where the plan has whoever is wrong.
pub(crate) fn marks(judged: &Judged) -> Vec<Mark> {
    let sides = |frame: &block_in_facts::Frame| [frame.left, frame.top, frame.right, frame.bottom];
    let wrong = |who: &String| judged.wrong.iter().any(|wrong| wrong.who.contains(who));
    let planned = judged.people.iter().filter(|pair| wrong(&pair.who)).map(|pair| (&pair.planned, true));
    let found = judged.people.iter().filter_map(|pair| pair.found.as_ref()).chain(&judged.extra);
    planned
        .chain(found.map(|frame| (frame, false)))
        .map(|(frame, planned)| Mark { sides: sides(frame), planned, number: None })
        .chain(judged.things.iter().map(|one| Mark {
            sides: sides(&one.planned),
            planned: true,
            number: Some(one.number),
        }))
        .collect()
}

/// The shot at a second of the film, and the second of the scene.
pub(crate) fn at(scene: &Scene, seconds: f32) -> Result<(usize, f32), Fault> {
    let mut left = seconds.max(0.0);
    for (index, shot) in scene.shots.iter().enumerate() {
        if left < shot.seconds {
            return Ok((index, shot.from + left));
        }
        left -= shot.seconds;
    }
    Err(format!("the film ends before {seconds} s").into())
}

/// A picture of any kind, or the first frame of a film, made this wide.
pub(crate) fn load(path: &str, width: usize) -> Result<Picture, Fault> {
    let done = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-i", path, "-frames:v", "1", "-vf", &format!("scale={width}:-1")])
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .output()
        .map_err(|error| format!("ffmpeg did not start ({error})"))?;
    let height = done.stdout.len() / (width * 3);
    if !done.status.success() || height == 0 {
        return Err(format!("{path}: ffmpeg could not read it").into());
    }
    Ok(Picture { width, height, rgb: done.stdout })
}
