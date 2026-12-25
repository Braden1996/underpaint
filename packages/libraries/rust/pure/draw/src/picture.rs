//! A finished picture, three bytes for each pixel.

use std::fmt;

use crate::num::side;
use crate::soft::blur;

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
    /// The same picture out of focus by so many pixels. A video model then has no edges to copy.
    #[must_use]
    pub fn blurred(self, pixels: usize) -> Self {
        if pixels == 0 || self.rgb.is_empty() {
            return self;
        }
        Self { rgb: blur(&self.rgb, self.width, self.height, pixels), ..self }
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

#[cfg(test)]
mod tests {
    use super::Picture;

    #[test]
    fn a_blur_spreads_a_spot_evenly_and_leaves_a_plain_wall_alone() {
        let wall = Picture { width: 31, height: 17, rgb: vec![90; 31 * 17 * 3] };
        assert_eq!(wall.clone().blurred(4), wall);
        let mut spot = Picture { width: 31, height: 17, rgb: vec![0; 31 * 17 * 3] };
        let at = |column: usize, row: usize| (row * 31 + column) * 3;
        spot.rgb[at(15, 8)] = 255;
        let soft = spot.clone().blurred(1).rgb;
        assert!(soft[at(15, 8)] > soft[at(16, 8)] && soft[at(16, 8)] > soft[at(17, 8)]);
        assert_eq!((soft[at(14, 8)], soft[at(15, 7)]), (soft[at(16, 8)], soft[at(15, 9)]));
        assert_eq!(spot.clone().blurred(0), spot);
    }
}
