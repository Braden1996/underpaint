//! What every shot shows, in words for a reader with no eyes on the picture.

use std::io;

use underpaint_facts::{Seen, facts};
use underpaint_motion::Stage;
use underpaint_schema::Scene;

use crate::Fault;

/// Less than this share of the picture's height is not worth a line.
const SMALL: f32 = 0.04;

pub(crate) fn write(scene: &Scene, json: bool, out: &mut impl io::Write) -> Result<(), Fault> {
    let shots = facts(scene);
    if json {
        writeln!(out, "{}", serde_json::to_string_pretty(&shots)?)?;
        return Ok(());
    }
    for shot in &shots {
        let [start, end] = shot.film;
        writeln!(out, "{}, {start:.1} to {end:.1} s of the film", shot.id)?;
        let [first, last] = shot.camera_height;
        let tilt = match shot.camera_tilt {
            tilt if tilt.abs() < 1.0 => "level".to_owned(),
            tilt if tilt > 0.0 => format!("{tilt:.0} degrees up"),
            tilt => format!("{:.0} degrees down", -tilt),
        };
        writeln!(
            out,
            "  camera {first:.2} m high at the start and {last:.2} m at the end, {tilt}, travels {:.1} m",
            shot.camera_travels
        )?;
        for (when, looks) in [("first", &shot.first), ("last", &shot.last)] {
            writeln!(out, "  {when} frame, from left to right:")?;
            for seen in looks.iter().filter(|seen| seen.tall >= SMALL) {
                line(seen, out)?;
            }
        }
        writeln!(out)?;
    }
    Ok(())
}

fn line(seen: &Seen, out: &mut impl io::Write) -> io::Result<()> {
    let shown = seen.shown * 100.0;
    let tall = match seen.tall * 100.0 {
        tall if tall > 100.0 => "taller than the picture".to_owned(),
        tall => format!("{tall:.0}% of its height"),
    };
    writeln!(out, "    {:<14}{}, {tall}, {shown:.0}% visible", seen.name, seen.words())
}

/// The key frames, one line each, or as JSON.
pub(crate) fn keys(scene: &Scene, json: bool, out: &mut impl io::Write) -> Result<(), Fault> {
    let keys = underpaint_desk::keys(&Stage::new(scene));
    if json {
        writeln!(out, "{}", serde_json::to_string_pretty(&keys)?)?;
        return Ok(());
    }
    for key in &keys {
        writeln!(out, "{:>5.2} s  {:<12} {}", key.film, key.shot, key.why)?;
        if key.paint {
            writeln!(out, "         worth a picture: {}", key.fixes)?;
        }
    }
    let paint = keys.iter().filter(|key| key.paint).count();
    let shots = scene.shots.len();
    writeln!(out, "{} key frames in {shots} shots, {paint} of them worth a picture for the video model", keys.len())?;
    Ok(())
}
