//! What makes one thing a little unlike the next. Ten equal tables that fall in step look like a machine.

use glam::Vec3;

/// Three numbers between -1 and 1 that belong to a name, the same on every machine.
pub(crate) fn unlike(name: &str) -> Vec3 {
    let hash = name.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    let part = |shift: u32| f32::from(u8::try_from((hash >> shift) & 255).unwrap_or(0)) / 127.5 - 1.0;
    Vec3::new(part(0), part(9), part(18))
}
