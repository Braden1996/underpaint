//! How a value goes from one to another.

/// 0 before, 1 after, and a soft start and stop between.
pub fn smooth(share: f32) -> f32 {
    let x = share.clamp(0.0, 1.0);
    x * x * 2.0_f32.mul_add(-x, 3.0)
}

pub fn lerp(from: f32, to: f32, share: f32) -> f32 {
    (to - from).mul_add(share, from)
}
