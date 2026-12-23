//! The few places where a number changes its kind.

#[expect(clippy::cast_precision_loss, reason = "a picture is never as wide as the 16 million that f32 counts exactly")]
pub(crate) const fn real(count: usize) -> f32 {
    count as f32
}

/// A place in a picture. Anything below zero is zero.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the cast keeps to the range of usize")]
pub(crate) const fn whole(value: f32) -> usize {
    value.max(0.0) as usize
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the value is held between 0 and 255")]
pub(crate) const fn byte(share: f32) -> u8 {
    (share * 255.0 + 0.5).clamp(0.0, 255.0) as u8
}

/// The size of a side, for programs that count in 32 bits.
pub(crate) fn side(pixels: usize) -> u32 {
    u32::try_from(pixels).unwrap_or(u32::MAX)
}

/// The nearest whole number. `f32::round` is a slow library call on many processors.
#[expect(clippy::cast_possible_truncation, clippy::cast_precision_loss, reason = "it is used within a few metres")]
pub(crate) const fn nearest(value: f32) -> f32 {
    (value + 0.5_f32.copysign(value)) as i32 as f32
}
