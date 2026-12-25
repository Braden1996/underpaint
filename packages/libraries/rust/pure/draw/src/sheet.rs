//! The contact sheet: every shot at its start, middle and end, on one page.

use glam::Vec2;
use rayon::prelude::*;
use underpaint_camera::view;
use underpaint_motion::Stage;
use underpaint_schema::Shot;

use crate::frame::{Detail, frame};
use crate::ink::{INK, MARK, PAPER, Page, SOFT};
use crate::num::{real, whole};
use crate::picture::{DrawError, Picture};

/// The width of one frame.
pub const FRAME: usize = 520;
const GAP: usize = 16;
const EDGE: usize = 40;
const TEXT: usize = 58;
/// The height of the title of a shot, and of the line over a pair of frames.
const HEAD: usize = 44;
const LABEL: usize = 30;
/// Where in a shot its three frames are taken. The ends are pulled in to miss the cuts.
pub const TIMES: [f32; 3] = [0.03, 0.5, 0.97];

/// One frame of a plan, and the picture that was made from it.
#[derive(Debug, Clone)]
pub struct Beside {
    /// The place of the shot in the scene.
    pub shot: usize,
    /// The second of the scene.
    pub time: f32,
    pub label: String,
    /// As wide as the board's frames, and of any height.
    pub made: Picture,
    /// Rectangles on the made picture, from the left and from the top: where the plan has somebody, or who was found.
    pub marks: Vec<Mark>,
}

/// A rectangle on a picture. Its sides are left, top, right and bottom, as shares of the picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    pub sides: [f32; 4],
    /// Drawn in broken lines, because it is only planned.
    pub planned: bool,
    /// Written in its corner. Somebody who should not know what was meant sees these marks only.
    pub number: Option<usize>,
}

/// How a board is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Board {
    pub columns: usize,
    /// The width of one frame.
    pub width: usize,
    /// Without the plan and without words, for somebody who should not know what was meant.
    pub bare: bool,
}

/// Draws the sheet. `aspect` is width over height.
pub fn sheet(stage: &Stage<'_>, aspect: f32) -> Result<Picture, DrawError> {
    let shots = &stage.scene().shots;
    let tall = whole(real(FRAME) / aspect);
    let row = TEXT + tall;
    let mut page = Page::new(2 * EDGE + 3 * FRAME + 2 * GAP, 2 * EDGE + row * shots.len())?;
    let jobs: Vec<(usize, f32)> = (0..shots.len())
        .flat_map(|index| TIMES.map(|share| (index, shots[index].seconds.mul_add(share, shots[index].from))))
        .collect();
    let frames = drawn(stage, aspect, &jobs, [FRAME, tall]);
    for (at, picture) in frames.iter().enumerate() {
        let (index, column) = (at / TIMES.len(), at % TIMES.len());
        if let Some(picture) = picture {
            page.paste(picture, EDGE + column * (FRAME + GAP), EDGE + index * row + TEXT - 14);
        }
    }
    for (index, shot) in shots.iter().enumerate() {
        title(&mut page, index, shot, EDGE + index * row);
    }
    Ok(page.finish())
}

/// The frames of a plan with what was made from them, shot by shot. `all` is in the order of the film.
pub fn compare(stage: &Stage<'_>, aspect: f32, board: Board, all: &[Beside]) -> Result<Picture, DrawError> {
    let shots = &stage.scene().shots;
    let Board { columns, width, bare } = board;
    let plan = if bare { 0 } else { whole(real(width) / aspect) + 6 };
    let made = all.iter().map(|one| one.made.height).max().unwrap_or(0);
    let row = LABEL + plan + made + GAP;
    // A stranger gets one row of numbers after the other, and does not hear where a shot ends.
    let parts: Vec<(Option<usize>, Vec<&Beside>)> = if bare {
        vec![(None, all.iter().collect())]
    } else {
        let of = |index: usize| all.iter().filter(move |one| one.shot == index).collect::<Vec<_>>();
        (0..shots.len()).map(|index| (Some(index), of(index))).filter(|(_, part)| !part.is_empty()).collect()
    };
    let head = if bare { 0 } else { HEAD };
    let high: usize = parts.iter().map(|(_, part)| head + part.len().div_ceil(columns) * row).sum();
    let mut page = Page::new(2 * EDGE + columns * width + (columns - 1) * GAP, 2 * EDGE + high)?;
    let jobs: Vec<(usize, f32)> = all.iter().map(|one| (one.shot, one.time)).collect();
    let frames = if bare { vec![None; all.len()] } else { drawn(stage, aspect, &jobs, [width, plan - 6]) };
    let (mut top, mut number) = (EDGE, 0);
    for (shot, part) in parts {
        if let Some(index) = shot {
            title(&mut page, index, &shots[index], top);
        }
        top += head;
        for (at, one) in part.iter().enumerate() {
            let (left, top) = (EDGE + at % columns * (width + GAP), top + at / columns * row);
            let line = Vec2::new(real(left), real(top) + 20.0);
            let next = page.write(&format!("{}", number + 1), line, 20.0, MARK);
            if !bare {
                let room = real(left + width) - next - 10.0;
                let size = (17.0 * room / page.wide(&one.label, 17.0).max(1.0)).min(17.0);
                page.write(&one.label, Vec2::new(next + 10.0, line.y), size, SOFT);
            }
            if let Some(Some(picture)) = frames.get(number) {
                page.paste(picture, left, top + LABEL);
            }
            page.paste(&one.made, left, top + LABEL + plan);
            for mark in one.marks.iter().filter(|mark| bare == mark.number.is_some()) {
                outline(&mut page, mark, [left, top + LABEL + plan], &one.made);
            }
            number += 1;
        }
        top += part.len().div_ceil(columns) * row;
    }
    Ok(page.finish())
}

fn outline(page: &mut Page, mark: &Mark, [left, top]: [usize; 2], on: &Picture) {
    let [from, high, to, low] = mark.sides;
    let place = |x: f32, y: f32| {
        // Inside the picture by a pixel, so that a line along its edge is seen.
        let x = (x * real(on.width)).clamp(2.0, real(on.width) - 2.0);
        Vec2::new(real(left) + x, real(top) + (y * real(on.height)).clamp(2.0, real(on.height) - 2.0))
    };
    let corners = [place(from, high), place(to, high), place(to, low), place(from, low), place(from, high)];
    let (colour, dash) = if mark.planned { (PAPER, Some(7.0)) } else { (MARK, None) };
    page.line(&corners, colour, 2.5, dash);
    if let Some(number) = mark.number {
        page.write(&format!("{number}"), corners[0] + Vec2::new(5.0, 21.0), 22.0, colour);
    }
}

/// Frames of the plan. Nothing stands where a shot shows nobody.
fn drawn(stage: &Stage<'_>, aspect: f32, jobs: &[(usize, f32)], [width, tall]: [usize; 2]) -> Vec<Option<Picture>> {
    let one = |(index, time): &(usize, f32)| {
        let shot = &stage.scene().shots[*index];
        let camera = view(stage, shot, *time, aspect)?;
        Some(frame(stage.scene(), &stage.filmed(shot, *time), &camera, width, tall, Detail::Fine))
    };
    jobs.par_iter().map(one).collect()
}

fn title(page: &mut Page, index: usize, shot: &Shot, top: usize) {
    let line = Vec2::new(real(EDGE), real(top) + 26.0);
    let next = page.write(&format!("{}", index + 1), line, 26.0, MARK);
    let next = page.write(&shot.id, Vec2::new(next + 14.0, line.y), 26.0, INK);
    page.write(&caption(shot), Vec2::new(next + 18.0, line.y), 19.0, SOFT);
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
