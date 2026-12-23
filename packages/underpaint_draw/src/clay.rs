//! Clay frames: the grey frame, with one plain colour for each person.
//!
//! A video model can be told that "the red figure is Mara", and then keeps people apart when
//! they cross or stand far away. Two greys cannot be named.

use underpaint_camera::View;
use underpaint_motion::Moment;

use crate::frame::{Detail, draw};
use crate::num::byte;
use crate::picture::Picture;

/// The colours in the order of the cast, by a name that everybody knows. Anybody after the last
/// one stays grey.
pub const COLOURS: [(&str, [f32; 3]); 6] = [
    ("red", [1.0, 0.24, 0.2]),
    ("blue", [0.2, 0.44, 1.0]),
    ("yellow", [1.0, 0.86, 0.12]),
    ("green", [0.16, 0.78, 0.34]),
    ("purple", [0.66, 0.3, 0.95]),
    ("orange", [1.0, 0.54, 0.1]),
];

/// Draws what this camera sees, one sample for each pixel.
pub fn clay(moment: &Moment, view: &View, width: usize, height: usize) -> Picture {
    let drawn = draw(moment, view, width, height, Detail::Quick);
    let pixels = drawn.light.iter().zip(&drawn.people);
    let rgb = pixels.flat_map(|(light, person)| {
        let colour = person.and_then(|index| COLOURS.get(index)).map_or([1.0; 3], |(_, colour)| *colour);
        colour.map(|share| byte((light * share).clamp(0.0, 1.0)))
    });
    Picture { width, height, rgb: rgb.collect() }
}
