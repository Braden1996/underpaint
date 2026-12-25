//! Lines, shapes and words on paper, for the sheet and the plan.

use std::sync::LazyLock;

use fontdue::{Font, FontSettings};
use glam::Vec2;
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Stroke, StrokeDash, Transform};

use crate::num::{real, side, whole};
use crate::picture::{DrawError, Picture};

pub(crate) const PAPER: [u8; 3] = [244, 241, 234];
pub(crate) const INK: [u8; 3] = [23, 24, 26];
pub(crate) const SOFT: [u8; 3] = [120, 118, 112];
pub(crate) const MARK: [u8; 3] = [228, 80, 43];

static LETTERS: &[u8] = include_bytes!("font/InstrumentSans-Medium.ttf");

/// Read once. A film writes on every one of its frames.
static FONT: LazyLock<Result<Font, &str>> = LazyLock::new(|| Font::from_bytes(LETTERS, FontSettings::default()));

pub(crate) struct Page {
    map: Pixmap,
    font: &'static Font,
}

fn paint(colour: [u8; 3], strength: f32) -> Paint<'static> {
    let mut paint = Paint { anti_alias: true, ..Paint::default() };
    let [r, g, b] = colour.map(|part| f32::from(part) / 255.0);
    paint.set_color(Color::from_rgba(r, g, b, strength.clamp(0.0, 1.0)).unwrap_or(Color::BLACK));
    paint
}

impl Page {
    pub(crate) fn new(width: usize, height: usize) -> Result<Self, DrawError> {
        Self::on(PAPER, width, height)
    }

    /// A page of another colour.
    pub(crate) fn on(colour: [u8; 3], width: usize, height: usize) -> Result<Self, DrawError> {
        let no = |why: &str| DrawError(why.to_owned());
        let mut map = Pixmap::new(side(width), side(height)).ok_or_else(|| no("the picture is too large"))?;
        let [r, g, b] = colour;
        map.fill(Color::from_rgba8(r, g, b, 255));
        let font = FONT.as_ref().map_err(|why| no(why))?;
        Ok(Self { map, font })
    }

    pub(crate) fn shape(&mut self, points: &[Vec2], colour: [u8; 3], strength: f32) {
        if let Some(path) = path(points, true) {
            let paint = paint(colour, strength);
            self.map.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    pub(crate) fn line(&mut self, points: &[Vec2], colour: [u8; 3], width: f32, dash: Option<f32>) {
        if let Some(path) = path(points, false) {
            let dash = dash.and_then(|length| StrokeDash::new(vec![length, length], 0.0));
            let stroke = Stroke { width, dash, ..Stroke::default() };
            self.map.stroke_path(&path, &paint(colour, 1.0), &stroke, Transform::identity(), None);
        }
    }

    pub(crate) fn dot(&mut self, at: Vec2, radius: f32, colour: [u8; 3]) {
        if let Some(path) = PathBuilder::from_circle(at.x, at.y, radius) {
            self.map.fill_path(&path, &paint(colour, 1.0), FillRule::Winding, Transform::identity(), None);
        }
    }

    /// Writes one line. `at` is where the line of writing starts. The answer is where it ends.
    pub(crate) fn write(&mut self, words: &str, at: Vec2, size: f32, colour: [u8; 3]) -> f32 {
        let mut x = at.x;
        for letter in words.chars() {
            let (shape, ink) = self.font.rasterize(letter, size);
            #[expect(clippy::cast_precision_loss, reason = "a letter is a few pixels wide")]
            let (left, low) = (x + shape.xmin as f32, at.y - shape.ymin as f32 - real(shape.height));
            for (index, cover) in ink.iter().enumerate() {
                let (row, column) = (index / shape.width, index % shape.width);
                self.blend(left + real(column), low + real(row), colour, *cover);
            }
            x += shape.advance_width;
        }
        x
    }

    /// The pixels that one line takes.
    pub(crate) fn wide(&self, words: &str, size: f32) -> f32 {
        words.chars().map(|letter| self.font.metrics(letter, size).advance_width).sum()
    }

    /// Writes in the middle of a place.
    pub(crate) fn label(&mut self, words: &str, at: Vec2, size: f32, colour: [u8; 3]) {
        let wide = self.wide(words, size);
        self.write(words, at + Vec2::new(-wide / 2.0, size * 0.35), size, colour);
    }

    pub(crate) fn paste(&mut self, picture: &Picture, left: usize, top: usize) {
        for (row, line) in picture.rgb.chunks_exact(picture.width * 3).enumerate() {
            for (column, colour) in line.as_chunks::<3>().0.iter().enumerate() {
                self.blend(real(left + column), real(top + row), *colour, 255);
            }
        }
    }

    fn blend(&mut self, x: f32, y: f32, colour: [u8; 3], cover: u8) {
        let (width, height) = (self.map.width() as usize, self.map.height() as usize);
        if x < 0.0 || y < 0.0 || whole(x) >= width || whole(y) >= height || cover == 0 {
            return;
        }
        let at = (whole(y) * width + whole(x)) * 4;
        if let Some(pixel) = self.map.data_mut().get_mut(at..at + 3) {
            for (under, over) in pixel.iter_mut().zip(colour) {
                let mixed = u16::from(over) * u16::from(cover) + u16::from(*under) * u16::from(255 - cover);
                *under = u8::try_from((mixed + 127) / 255).unwrap_or(u8::MAX);
            }
        }
    }

    pub(crate) fn finish(self) -> Picture {
        let (width, height) = (self.map.width() as usize, self.map.height() as usize);
        let rgb = self.map.data().as_chunks::<4>().0.iter().flat_map(|[r, g, b, _]| [*r, *g, *b]).collect();
        Picture { width, height, rgb }
    }
}

fn path(points: &[Vec2], close: bool) -> Option<tiny_skia::Path> {
    let (first, rest) = points.split_first()?;
    let mut path = PathBuilder::new();
    path.move_to(first.x, first.y);
    for point in rest {
        path.line_to(point.x, point.y);
    }
    if close {
        path.close();
    }
    path.finish()
}
