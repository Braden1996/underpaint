//! The strip under every picture of the animatic: who says what, what is heard, and which shot this is.
//!
//! It stands under the picture and not in it, so that nothing of the frame is hidden from whoever judges it.

use glam::Vec2;

use crate::ink::Page;
use crate::num::real;
use crate::picture::{DrawError, Picture};

const GROUND: [u8; 3] = [16, 17, 19];
const BRIGHT: [u8; 3] = [240, 240, 238];
const CALM: [u8; 3] = [168, 170, 174];
const DIM: [u8; 3] = [104, 107, 113];

/// What the strip says at one moment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Slate {
    /// Who speaks, and the line.
    pub line: Option<(String, String)>,
    /// What is heard, the newest last.
    pub sounds: Vec<String>,
    /// "3. Warp, the-dive".
    pub place: String,
    /// "1:04.2".
    pub clock: String,
}

/// How tall the strip is under a picture of this width. It is even, as a film needs it.
pub const fn slate_height(width: usize) -> usize {
    width.div_ceil(24) * 2
}

/// Draws the strip for a picture of this width.
pub fn slate(slate: &Slate, width: usize) -> Result<Picture, DrawError> {
    let height = slate_height(width);
    let mut page = Page::on(GROUND, width, height)?;
    let (wide, tall) = (real(width), real(height));
    let (large, small, edge) = (tall * 0.25, tall * 0.165, tall * 0.24);
    let (first, second) = (tall * 0.4, tall * 0.8);

    if let Some((who, line)) = &slate.line {
        let who = format!("{who}:  ");
        // A line that is too long for the strip is written smaller.
        let long = page.wide(&who, large) + page.wide(line, large);
        let size = large * ((wide - 2.0 * edge) / long).min(1.0);
        let left = (wide - long * size / large) / 2.0;
        let next = page.write(&who, Vec2::new(left, first), size, CALM);
        page.write(line, Vec2::new(next, first), size, BRIGHT);
    }

    let place = page.write(&slate.place, Vec2::new(edge, second), small, DIM);
    let clock = wide - edge - page.wide(&slate.clock, small);
    page.write(&slate.clock, Vec2::new(clock, second), small, DIM);

    // The words keep to the middle of the picture, and never run into the ends of the strip.
    let room = 2.0 * (wide / 2.0 - place.max(wide - clock) - edge);
    let mut sounds: Vec<String> = slate.sounds.iter().map(|sound| format!("[{sound}]")).collect();
    while sounds.len() > 1 && page.wide(&sounds.join("   "), small) > room {
        sounds.remove(0);
    }
    let words = sounds.join("   ");
    let long = page.wide(&words, small);
    let size = small * (room / long.max(1.0)).clamp(0.0, 1.0);
    page.write(&words, Vec2::new((wide - long * size / small) / 2.0, second), size, CALM);
    Ok(page.finish())
}

impl Picture {
    /// The same picture with another one of the same width under it.
    #[must_use]
    pub fn over(mut self, under: &Self) -> Self {
        if under.width == self.width {
            self.rgb.extend(&under.rgb);
            self.height += under.height;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{GROUND, Slate, slate, slate_height};

    fn ink(one: &Slate) -> usize {
        slate(one, 640).unwrap().rgb.as_chunks::<3>().0.iter().filter(|pixel| **pixel != GROUND).count()
    }

    #[test]
    fn an_empty_strip_is_plain_and_words_leave_ink() {
        assert_eq!(ink(&Slate::default()), 0);
        let line = Some(("Osric".to_owned(), "I have no brother.".to_owned()));
        let said = Slate { line, ..Slate::default() };
        let both = Slate { sounds: vec!["a door slams".to_owned()], ..said.clone() };
        assert!(ink(&said) > 100 && ink(&both) > ink(&said) + 100);
    }

    #[test]
    fn long_words_stay_inside() {
        let long = "word ".repeat(80);
        let one = Slate { line: Some(("A".to_owned(), long.clone())), sounds: vec![long; 3], ..Slate::default() };
        let picture = slate(&one, 640).unwrap();
        let column = |at: usize| (0..picture.height).all(|row| picture.rgb[(row * 640 + at) * 3] == GROUND[0]);
        assert!(column(2) && column(637));
    }

    #[test]
    fn a_strip_is_even() {
        assert!((100..2000).all(|width| slate_height(width).is_multiple_of(2)));
    }
}
