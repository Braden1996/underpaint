//! How a bank is kept in a file: whole numbers of two bytes, low byte first.

use glam::{Vec2, Vec3};

use crate::{Bank, Clip, Frame, Pose};

/// Steps in one height of a person, and in one degree.
const FINE: f32 = 12_000.0;
const DEGREE: f32 = 500.0;
/// The numbers of one frame.
const NUMBERS: usize = Pose::COUNT * 3 + 4;

#[expect(clippy::cast_possible_truncation, reason = "a cast from a float stops at the ends of the range")]
fn whole(value: f32, scale: f32) -> [u8; 2] {
    ((value * scale).round() as i16).to_le_bytes()
}

/// The bytes of a bank: the number of clips, each clip, and then each frame.
pub fn encode(bank: &Bank) -> Vec<u8> {
    let short = |count: usize| u16::try_from(count).unwrap_or(u16::MAX).to_le_bytes();
    let mut bytes = short(bank.clips.len()).to_vec();
    for clip in &bank.clips {
        bytes.extend(short(usize::from(clip.manner)));
        bytes.extend(short(clip.count));
    }
    for frame in &bank.frames {
        for point in frame.pose.0 {
            bytes.extend(point.to_array().into_iter().flat_map(|part| whole(part, FINE)));
        }
        bytes.extend([frame.step.x, frame.step.y].into_iter().flat_map(|part| whole(part, FINE)));
        bytes.extend(whole(frame.turn, DEGREE));
        let down = frame.down.as_flattened().iter().fold(0_usize, |bits, down| bits * 2 + usize::from(*down));
        bytes.extend(short(down));
    }
    bytes
}

/// Reads what [`encode`] wrote. What is cut off at the end is left out.
pub fn decode(bytes: &[u8]) -> Bank {
    let (pairs, _) = bytes.as_chunks::<2>();
    let mut numbers = pairs.iter().map(|pair| i16::from_le_bytes(*pair));
    let mut count = || numbers.next().map_or(0, |number| usize::from(number.cast_unsigned()));
    let mut bank = Bank::default();
    let mut first = 0;
    for _ in 0..count() {
        let (manner, frames) = (count(), count());
        bank.clips.push(Clip { manner: u8::try_from(manner).unwrap_or(0), first, count: frames });
        first += frames;
    }
    let rest: Vec<i16> = numbers.collect();
    bank.frames = rest.as_chunks::<NUMBERS>().0.iter().map(frame).collect();
    bank.clips.retain(|clip| clip.first + clip.count <= bank.frames.len());
    bank
}

fn frame(numbers: &[i16; NUMBERS]) -> Frame {
    let size = |index: usize| f32::from(numbers[index]) / FINE;
    let after = Pose::COUNT * 3;
    let down = |bit: i16| numbers[after + 3] & (1 << bit) != 0;
    Frame {
        pose: Pose(std::array::from_fn(|point| {
            Vec3::new(size(point * 3), size(point * 3 + 1), size(point * 3 + 2))
        })),
        step: Vec2::new(size(after), size(after + 1)),
        turn: f32::from(numbers[after + 2]) / DEGREE,
        down: [[down(3), down(2)], [down(1), down(0)]],
    }
}
