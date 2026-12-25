//! The contact sheet: every shot at its start, middle and end, on one page.

use glam::Vec2;
use rayon::prelude::*;
use underpaint_camera::view;
use underpaint_motion::Stage;
use underpaint_schema::Shot;

use crate::frame::{Detail, frame};
use crate::ink::{INK, MARK, Page, SOFT};
use crate::num::{real, whole};
use crate::picture::{DrawError, Picture};

/// The width of one frame.
pub const FRAME: usize = 520;
const GAP: usize = 16;
const EDGE: usize = 40;
const TEXT: usize = 58;
/// Where in a shot its three frames are taken. The ends are pulled in to miss the cuts.
pub const TIMES: [f32; 3] = [0.03, 0.5, 0.97];

/// Draws the sheet. `aspect` is width over height.
pub fn sheet(stage: &Stage<'_>, aspect: f32) -> Result<Picture, DrawError> {
    beside(stage, aspect, None)
}

/// The sheet with a second row under each shot, from a finished film: three frames for each shot.
pub fn compare(stage: &Stage<'_>, aspect: f32, take: &[Picture]) -> Result<Picture, DrawError> {
    beside(stage, aspect, Some(take))
}

fn beside(stage: &Stage<'_>, aspect: f32, take: Option<&[Picture]>) -> Result<Picture, DrawError> {
    let shots = &stage.scene().shots;
    let tall = whole(real(FRAME) / aspect);
    let row = TEXT + if take.is_some() { 2 * tall + 6 } else { tall };
    let mut page = Page::new(2 * EDGE + 3 * FRAME + 2 * GAP, 2 * EDGE + row * shots.len())?;
    let jobs: Vec<(usize, usize, f32)> = (0..shots.len())
        .flat_map(|index| TIMES.into_iter().enumerate().map(move |(column, share)| (index, column, share)))
        .collect();
    let frames: Vec<Option<Picture>> = jobs
        .par_iter()
        .map(|(index, _, share)| {
            let shot = &shots[*index];
            let time = shot.seconds.mul_add(*share, shot.from);
            let camera = view(stage, shot, time, aspect)?;
            Some(frame(stage.scene(), &stage.filmed(shot, time), &camera, FRAME, tall, Detail::Fine))
        })
        .collect();
    for ((index, column, _), picture) in jobs.iter().zip(&frames) {
        if let Some(picture) = picture {
            page.paste(picture, EDGE + column * (FRAME + GAP), EDGE + index * row + TEXT - 14);
        }
    }
    for (index, picture) in take.unwrap_or_default().iter().enumerate() {
        let (shot, column) = (index / TIMES.len(), index % TIMES.len());
        if shot < shots.len() && picture.height <= tall {
            page.paste(picture, EDGE + column * (FRAME + GAP), EDGE + shot * row + TEXT - 14 + tall + 6);
        }
    }
    for (index, shot) in shots.iter().enumerate() {
        let line = Vec2::new(real(EDGE), real(EDGE + index * row) + 26.0);
        let next = page.write(&format!("{}", index + 1), line, 26.0, MARK);
        let next = page.write(&shot.id, Vec2::new(next + 14.0, line.y), 26.0, INK);
        page.write(&caption(shot), Vec2::new(next + 18.0, line.y), 19.0, SOFT);
    }
    Ok(page.finish())
}

fn caption(shot: &Shot) -> String {
    let over = shot.over.as_ref().map_or_else(String::new, |name| format!(" over {name}"));
    let end = shot.from + shot.seconds;
    format!("{} of {}{over}, {:.0} mm, {:.1} to {end:.1} s", size(shot), shot.of, shot.lens, shot.from)
}

const fn size(shot: &Shot) -> &'static str {
    use underpaint_schema::Size;
    match shot.size {
        Size::Establishing => "Establishing",
        Size::Wide => "Wide",
        Size::Full => "Full",
        Size::MediumFull => "Medium full",
        Size::Medium => "Medium",
        Size::MediumClose => "Medium close",
        Size::Close => "Close",
        Size::ExtremeClose => "Extreme close",
    }
}
