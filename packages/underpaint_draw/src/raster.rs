//! Which pixels a triangle covers.

use glam::{Vec2, Vec3};

use crate::num::{real, whole};

/// Calls `put` with each pixel inside the triangle and the weights of its three corners.
pub(crate) fn fill(width: usize, height: usize, [a, b, c]: [Vec2; 3], mut put: impl FnMut(usize, Vec3)) {
    let area = (b - a).perp_dot(c - a);
    if area.abs() < 1e-6 {
        return;
    }
    let low = a.min(b).min(c).max(Vec2::ZERO);
    let high = a.max(b).max(c).min(Vec2::new(real(width) - 1.0, real(height) - 1.0));
    if high.x < low.x || high.y < low.y {
        return;
    }
    // Each weight changes by the same amount from pixel to pixel, so a row needs only additions.
    let (second_step, third_step) = ((c.y - a.y) / area, -(b.y - a.y) / area);
    let columns = whole(low.x)..=whole(high.x);
    for y in whole(low.y)..=whole(high.y) {
        let start = Vec2::new(real(*columns.start()) + 0.5, real(y) + 0.5) - a;
        let second = start.perp_dot(c - a) / area;
        let third = (b - a).perp_dot(start) / area;
        for (count, x) in columns.clone().enumerate() {
            let second = second + second_step * real(count);
            let third = third + third_step * real(count);
            let first = 1.0 - second - third;
            if first >= 0.0 && second >= 0.0 && third >= 0.0 {
                put(y * width + x, Vec3::new(first, second, third));
            }
        }
    }
}
