//! A finished picture, three bytes for each pixel.

use std::fmt;

use crate::num::side;

/// Why a picture could not be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawError(pub(crate) String);

impl fmt::Display for DrawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for DrawError {}

/// Red, green and blue, row by row from the top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
}

impl Picture {
    /// The same picture out of focus, so that places and movement stay and bodies do not.
    /// Three passes of a plain average are close to the blur of a lens.
    #[must_use]
    pub fn blurred(mut self) -> Self {
        let reach = (self.height / 90).max(1);
        for _ in 0..3 {
            let rows = average(&self.rgb, self.width, self.height, reach);
            self.rgb = average(&rows, self.height, self.width, reach);
        }
        self
    }

    /// The picture as a PNG file.
    pub fn png(&self) -> Result<Vec<u8>, DrawError> {
        let mut file = Vec::new();
        let mut encoder = png::Encoder::new(&mut file, side(self.width), side(self.height));
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let written = encoder.write_header().and_then(|mut writer| writer.write_image_data(&self.rgb));
        written.map_err(|error| DrawError(error.to_string()))?;
        Ok(file)
    }
}

/// Averages each row over `reach` pixels to both sides, and turns the picture on its side.
fn average(rgb: &[u8], width: usize, height: usize, reach: usize) -> Vec<u8> {
    let mut turned = vec![0; rgb.len()];
    let count = 2 * reach + 1;
    for (row, line) in rgb.chunks_exact(width * 3).enumerate() {
        for colour in 0..3 {
            // The edge pixel stands for everything outside the picture.
            let at = |column: usize| usize::from(line[column.min(width - 1) * 3 + colour]);
            let mut sum = at(0) * (reach + 1) + (1..=reach).map(at).sum::<usize>();
            for column in 0..width {
                turned[(column * height + row) * 3 + colour] = u8::try_from(sum / count).unwrap_or(u8::MAX);
                sum = sum + at(column + reach + 1) - at(column.saturating_sub(reach));
            }
        }
    }
    turned
}

#[cfg(test)]
mod tests {
    use super::Picture;

    #[test]
    fn a_plain_picture_stays_as_it_is_and_an_edge_goes_soft() {
        let plain = Picture { width: 30, height: 20, rgb: vec![90; 1800] };
        assert_eq!(plain.clone().blurred(), plain);
        let edge = (0..600).flat_map(|pixel| if pixel % 30 < 15 { [0, 10, 20] } else { [200, 210, 220] }).collect();
        let soft = Picture { width: 30, height: 20, rgb: edge }.blurred();
        assert_eq!(soft.rgb[..3], [0, 10, 20]);
        assert!((50..150).contains(&soft.rgb[14 * 3]), "{}", soft.rgb[14 * 3]);
    }
}
