//! Softer edges, from more samples or from the neighbours, and the glow round bright things.

use std::iter::Sum;
use std::ops::{Add, AddAssign, Div, Mul, Sub};

use glam::{Vec3, Vec4};

use crate::num::{byte, real};

/// A grey or a colour.
pub(crate) trait Tone: Copy + Add<Output = Self> + Sub<Output = Self> + Mul<f32, Output = Self> {
    fn bright(self) -> f32;
}

impl Tone for f32 {
    fn bright(self) -> f32 {
        self
    }
}

impl Tone for Vec3 {
    fn bright(self) -> f32 {
        self.dot(Self::new(0.25, 0.62, 0.13))
    }
}

/// The average of each four samples.
pub(crate) fn halve(light: &[Vec3], width: usize, height: usize) -> Vec<Vec3> {
    let mut out = Vec::with_capacity(width * height);
    for row in 0..height {
        for column in 0..width {
            let at = 2 * (row * 2 * width + column);
            // Very bright samples are held back, or a lamp has a hard edge.
            let four = [light[at], light[at + 1], light[at + 2 * width], light[at + 2 * width + 1]];
            out.push(four.into_iter().map(|one| one.min(Vec3::splat(6.0))).sum::<Vec3>() / 4.0);
        }
    }
    out
}

/// Blends each hard edge with its neighbours along the edge.
pub(crate) fn soften<T: Tone>(light: &[T], width: usize, height: usize) -> Vec<T> {
    let mut out = light.to_vec();
    let bright: Vec<f32> = light.iter().map(|tone| tone.bright()).collect();
    for row in 1..height.saturating_sub(1) {
        for column in 1..width.saturating_sub(1) {
            let at = row * width + column;
            let here = bright[at];
            let across = (bright[at - width] - here).abs().max((bright[at + width] - here).abs());
            let along = (bright[at - 1] - here).abs().max((bright[at + 1] - here).abs());
            if across.max(along) > 0.035 {
                let (a, b) = if across > along { (at - width, at + width) } else { (at - 1, at + 1) };
                out[at] = light[at] + ((light[a] + light[b]) * 0.5 - light[at]) * 0.42;
            }
        }
    }
    out
}

/// Light that is too bright for the film spreads a little, as it does in a lens.
pub(crate) fn bloom(mut light: Vec<Vec3>, width: usize, height: usize) -> Vec<Vec3> {
    const PART: usize = 8;
    let (w, h) = (width.div_ceil(PART), height.div_ceil(PART));
    let mut small = vec![Vec3::ZERO; w * h];
    for (index, value) in light.iter().enumerate() {
        let over = (*value - Vec3::splat(1.6)).max(Vec3::ZERO).min(Vec3::splat(4.0));
        small[index / width / PART * w + index % width / PART] += over / real(PART * PART);
    }
    if small.iter().all(|value| *value == Vec3::ZERO) {
        return light;
    }
    for reach in [1, 2, 3] {
        small = spread(&spread(&small, w, h, reach), h, w, reach);
    }
    for (index, value) in light.iter_mut().enumerate() {
        // Between four small pixels, so that no squares are seen.
        let at = |place: usize, last: usize| {
            let at = ((real(place) + 0.5) / real(PART) - 0.5).clamp(0.0, real(last - 1));
            let low = crate::num::whole(at);
            (low, (low + 1).min(last - 1), at - real(low))
        };
        let ((left, right, across), (top, foot, down)) = (at(index % width, w), at(index / width, h));
        let row = |row: usize| small[row * w + left].lerp(small[row * w + right], across);
        *value += row(top).lerp(row(foot), down) * 0.5;
    }
    light
}

/// The whole picture out of focus. Three averages in a row come near to what a lens does. `reach` is in pixels.
pub(crate) fn blur(rgb: &[u8], width: usize, height: usize, reach: usize) -> Vec<u8> {
    let mut light: Vec<Vec3> = rgb.as_chunks::<3>().0.iter().map(|one| Vec3::from(one.map(f32::from))).collect();
    for _ in 0..3 {
        light = across(&across(&light, width, reach), height, reach);
    }
    light.iter().flat_map(|one| one.to_array().map(|value| byte(value / 255.0))).collect()
}

/// Spreads a colour and how much of it there is, as `blur` does.
pub(crate) fn spread_mask(mask: &[Vec4], width: usize, height: usize, reach: usize) -> Vec<Vec4> {
    let mut soft = mask.to_vec();
    for _ in 0..3 {
        soft = across(&across(&soft, width, reach), height, reach);
    }
    soft
}

/// Averages each row of `width` pixels, and turns the picture on its side. A row goes on past its end with its last pixel.
fn across<T>(light: &[T], width: usize, reach: usize) -> Vec<T>
where
    T: Copy + Default + Sum + Sub<Output = T> + Div<f32, Output = T> + AddAssign,
{
    let height = light.len() / width.max(1);
    let mut turned = vec![T::default(); light.len()];
    let count = real(2 * reach + 1);
    for (row, line) in light.chunks_exact(width).enumerate() {
        let at = |column: usize| line[column.saturating_sub(reach).min(width - 1)];
        let mut sum: T = (0..=2 * reach).map(at).sum();
        for column in 0..width {
            turned[column * height + row] = sum / count;
            sum += at(column + 2 * reach + 1) - at(column);
        }
    }
    turned
}

/// Averages each row, and turns the picture on its side.
fn spread(light: &[Vec3], width: usize, height: usize, reach: usize) -> Vec<Vec3> {
    let mut turned = vec![Vec3::ZERO; light.len()];
    for (index, value) in turned.iter_mut().enumerate() {
        let (row, column) = (index % height, index / height);
        let part = &light
            [row * width + column.saturating_sub(reach)..(row * width + column + reach + 1).min((row + 1) * width)];
        *value = part.iter().copied().sum::<Vec3>() / real(2 * reach + 1);
    }
    turned
}
