//! How a value goes from one to another.

/// 0 before, 1 after, and a soft start and stop between.
pub fn smooth(share: f32) -> f32 {
    let x = share.clamp(0.0, 1.0);
    x * x * 2.0_f32.mul_add(-x, 3.0)
}

/// A value that goes softly through its keys, in order of their seconds. It rests at the first and at the last one, and
/// never goes past a key and back. Nothing comes back without a key.
pub fn glide<const N: usize>(keys: impl IntoIterator<Item = (f32, [f32; N])>, time: f32) -> Option<[f32; N]> {
    let mut keys = keys.into_iter();
    let (mut before, mut here) = (None, keys.next()?);
    if time <= here.0 {
        return Some(here.1);
    }
    while let Some(next) = keys.next() {
        if time < next.0 {
            let after = keys.next();
            return Some(std::array::from_fn(|part| {
                let one = |key: (f32, [f32; N])| (key.0, key.1[part]);
                curve([before.map(one), Some(one(here)), Some(one(next)), after.map(one)], time)
            }));
        }
        (before, here) = (Some(here), next);
    }
    Some(here.1)
}

/// The value between the second and the third of four keys.
fn curve(keys: [Option<(f32, f32)>; 4], time: f32) -> f32 {
    let rise = |from: Option<(f32, f32)>, to: Option<(f32, f32)>| {
        from.zip(to).map_or(0.0, |((start, low), (end, high))| (high - low) / (end - start).max(1e-4))
    };
    let [first, second, third] = [rise(keys[0], keys[1]), rise(keys[1], keys[2]), rise(keys[2], keys[3])];
    // Where the value turns round, or rests, it stops. This is what keeps it from going too far.
    let through = |a: f32, b: f32| if a * b > 0.0 { 2.0 * a * b / (a + b) } else { 0.0 };
    let (Some((start, low)), Some((end, high))) = (keys[1], keys[2]) else { return 0.0 };
    let long = (end - start).max(1e-4);
    let x = (time - start) / long;
    let (leaves, comes) = (through(first, second) * long, through(second, third) * long);
    let rest = x * x * 2.0_f32.mul_add(-x, 3.0);
    low + (high - low) * rest + x * (1.0 - x) * (leaves * (1.0 - x) - comes * x)
}

pub fn lerp(from: f32, to: f32, share: f32) -> f32 {
    (to - from).mul_add(share, from)
}
