//! Which pixels a triangle covers.
//!
//! It counts in 64 bits. A lane of a hundred metres that begins under the camera is a million pixels long, and in 32 bits its
//! far end is several centimetres off, row by row: the ground then shows through it in stripes that flicker.

use glam::{DVec2, DVec3};

use crate::num::{fine, place};

/// Calls `put` with each pixel inside the triangle and the weights of its three corners.
pub(crate) fn fill(width: usize, height: usize, [a, b, c]: [DVec2; 3], mut put: impl FnMut(usize, DVec3)) {
    let area = (b - a).perp_dot(c - a);
    if area.abs() < 1e-9 {
        return;
    }
    let low = a.min(b).min(c).max(DVec2::ZERO);
    let high = a.max(b).max(c).min(DVec2::new(fine(width) - 1.0, fine(height) - 1.0));
    if high.x < low.x || high.y < low.y {
        return;
    }
    // Each weight changes by the same amount from pixel to pixel, so a row needs only additions.
    let (second_step, third_step) = ((c.y - a.y) / area, -(b.y - a.y) / area);
    let columns = place(low.x)..=place(high.x);
    for y in place(low.y)..=place(high.y) {
        let start = DVec2::new(fine(*columns.start()) + 0.5, fine(y) + 0.5) - a;
        let second = start.perp_dot(c - a) / area;
        let third = (b - a).perp_dot(start) / area;
        for (count, x) in columns.clone().enumerate() {
            let second = second + second_step * fine(count);
            let third = third + third_step * fine(count);
            let first = 1.0 - second - third;
            if first >= 0.0 && second >= 0.0 && third >= 0.0 {
                put(y * width + x, DVec3::new(first, second, third));
            }
        }
    }
}
