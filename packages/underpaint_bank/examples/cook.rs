//! Makes `people.bank` from the files of the 100STYLE dataset.
//!
//! `cargo run --release -p underpaint_bank --example cook -- <folder 100STYLE> <people.bank>`

use std::error::Error;
use std::fs;
use std::path::Path;

use glam::{Mat3, Vec2, Vec3};
use underpaint_bank::{Bank, Clip, Frame, Pose, encode};

/// Frames in a second of the dataset, and how many of them make one of ours.
const RATE: usize = 60;
const EVERY: usize = 3;
/// The person of the dataset, in centimetres.
const TALL: f32 = 178.0;
/// The degrees by which the head of the dataset points down when the person looks straight ahead.
const NOD: f32 = 20.0;

/// A file, its first second, and how many seconds.
type Piece = (&'static str, usize, usize);

/// The styles of the dataset, in the order of the manners of Underpaint.
const PIECES: [(&str, &[Piece]); 9] = [
    ("Neutral", &[("ID", 1, 34), ("FW", 9, 66), ("TR1", 9, 50), ("FR", 6, 30)]),
    ("Heavyset", &[("ID", 1, 30), ("FW", 9, 36)]),
    ("Rushed", &[("ID", 1, 28), ("FW", 9, 36), ("FR", 8, 20)]),
    ("Old", &[("ID", 1, 34), ("FW", 12, 36), ("FR", 9, 20)]),
    ("Proud", &[("ID", 1, 25), ("FW", 9, 36)]),
    ("Depressed", &[("ID", 1, 34), ("FW", 9, 36)]),
    ("Angry", &[("ID", 1, 28), ("FW", 9, 36), ("FR", 8, 20)]),
    ("Drunk", &[("ID", 1, 30), ("FW", 9, 40)]),
    ("LimpLeft", &[("ID", 1, 28), ("FW", 9, 36)]),
];

/// Degrees by which a style is set upright. The dataset plays some of them for the back row.
const fn upright(style: &str) -> f32 {
    match style.as_bytes() {
        b"Old" => 32.0,
        b"Depressed" => 10.0,
        _ => 0.0,
    }
}

/// The joints that carry a point of a pose, in the order of the pose. `None` is worked out.
const POINTS: [Option<&str>; Pose::COUNT] = [
    Some("Hips"),
    Some("Chest"),
    Some("Chest3"),
    None,
    Some("Head"),
    None,
    None,
    None,
    Some("LeftShoulder"),
    Some("RightShoulder"),
    Some("LeftElbow"),
    Some("RightElbow"),
    Some("LeftWrist"),
    Some("RightWrist"),
    None,
    None,
    Some("LeftKnee"),
    Some("RightKnee"),
    Some("LeftAnkle"),
    Some("RightAnkle"),
    Some("LeftToe"),
    Some("RightToe"),
];

struct Bone {
    name: String,
    parent: Option<usize>,
    offset: Vec3,
    channels: Vec<String>,
}

/// The place and the turn of every bone at one moment.
type Body = Vec<(Vec3, Mat3)>;

fn main() -> Result<(), Box<dyn Error>> {
    let mut words = std::env::args().skip(1);
    let (Some(from), Some(to)) = (words.next(), words.next()) else {
        return Err("give the folder 100STYLE and the file to write".into());
    };
    let mut bank = Bank::default();
    for (manner, (style, pieces)) in (0_u8..).zip(PIECES) {
        for (kind, start, seconds) in pieces {
            let file = Path::new(&from).join(style).join(format!("{style}_{kind}.bvh"));
            let text = fs::read_to_string(&file)?;
            let (bones, rows) = split(&text).ok_or("this is not a BVH file")?;
            let rows: Vec<&str> = rows.lines().skip(start * RATE).take(seconds * RATE).collect();
            let bodies = rows.iter().map(|row| body(&bones, row)).collect::<Result<Vec<_>, _>>()?;
            for part in cut(&bones, &bodies) {
                let frames = frames(&bones, part, upright(style));
                bank.clips.push(Clip { manner, first: bank.frames.len(), count: frames.len() });
                bank.frames.extend(frames);
            }
        }
    }
    fs::write(to, encode(&bank))?;
    Ok(())
}

/// The bones of a file, and its rows of numbers.
fn split(text: &str) -> Option<(Vec<Bone>, &str)> {
    let (head, rows) = text.split_once("MOTION")?;
    let rows = rows.split_once("Frame Time:")?.1.split_once('\n')?.1;
    let mut bones: Vec<Bone> = Vec::new();
    // The end of a chain has a place but is no bone.
    let mut open: Vec<Option<usize>> = Vec::new();
    for line in head.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            ["ROOT" | "JOINT", name] => {
                let parent = open.last().copied().flatten();
                open.push(Some(bones.len()));
                bones.push(Bone { name: (*name).to_owned(), parent, offset: Vec3::ZERO, channels: Vec::new() });
            }
            ["End", ..] => open.push(None),
            ["}"] => drop(open.pop()),
            ["OFFSET", x, y, z] => {
                if let Some(Some(bone)) = open.last() {
                    bones[*bone].offset = Vec3::new(x.parse().ok()?, y.parse().ok()?, z.parse().ok()?);
                }
            }
            ["CHANNELS", _, channels @ ..] => {
                let bone = open.last().copied().flatten()?;
                bones[bone].channels = channels.iter().map(|name| (*name).to_owned()).collect();
            }
            _ => {}
        }
    }
    Some((bones, rows))
}

fn body(bones: &[Bone], row: &str) -> Result<Body, Box<dyn Error>> {
    let mut numbers = row.split_whitespace().map(str::parse::<f32>);
    let mut placed: Body = Vec::with_capacity(bones.len());
    for bone in bones {
        let (mut offset, mut turn) = (bone.offset, Mat3::IDENTITY);
        for channel in &bone.channels {
            let value = numbers.next().ok_or("a row is too short")??;
            let angle = value.to_radians();
            match channel.as_str() {
                "Xposition" => offset.x = value,
                "Yposition" => offset.y = value,
                "Zposition" => offset.z = value,
                "Xrotation" => turn *= Mat3::from_rotation_x(angle),
                "Yrotation" => turn *= Mat3::from_rotation_y(angle),
                _ => turn *= Mat3::from_rotation_z(angle),
            }
        }
        let (at, way) = bone.parent.map_or((Vec3::ZERO, Mat3::IDENTITY), |parent| placed[parent]);
        placed.push((at + way * offset, way * turn));
    }
    // East, north and up instead of left, up and ahead.
    let ours = Mat3::from_cols(Vec3::NEG_X, Vec3::Z, Vec3::Y);
    Ok(placed.into_iter().map(|(at, turn)| (ours * at / TALL, ours * turn)).collect())
}

fn find(bones: &[Bone], name: &str) -> usize {
    bones.iter().position(|bone| bone.name == name).unwrap_or(0)
}

/// Leaves out the seconds in which the person holds both arms out to mark the start.
fn cut<'a>(bones: &[Bone], bodies: &'a [Body]) -> Vec<&'a [Body]> {
    let hands = ["LeftWrist", "RightWrist"].map(|name| find(bones, name));
    let marks: Vec<bool> = bodies.iter().map(|body| body[hands[0]].0.distance(body[hands[1]].0) > 0.62).collect();
    let calm = |index: usize| {
        let near = index.saturating_sub(RATE / 2)..(index + RATE / 2).min(marks.len());
        !marks[near].contains(&true)
    };
    let mut parts = Vec::new();
    let mut start = 0;
    for index in 0..=bodies.len() {
        if index == bodies.len() || !calm(index) {
            if index - start > 2 * RATE {
                parts.push(&bodies[start..index]);
            }
            start = index + 1;
        }
    }
    parts
}

/// A count as a number to reckon with.
#[expect(clippy::cast_precision_loss, reason = "the counts here are far below the limit")]
const fn whole(count: usize) -> f32 {
    count as f32
}

/// A soft mean over about half a second, so that the way over the ground does not sway with each step.
fn soft<T>(values: &[T], add: impl Fn(T, T, f32) -> T, zero: T) -> Vec<T>
where
    T: Copy,
{
    const NEAR: usize = 24;
    let weight = |far: usize| (-0.5 * (whole(far) / 12.0).powi(2)).exp();
    let at = |index: usize| {
        let range = index.saturating_sub(NEAR)..(index + NEAR + 1).min(values.len());
        let sum: f32 = range.clone().map(|other| weight(other.abs_diff(index))).sum();
        range.fold(zero, |mean, other| add(mean, values[other], weight(other.abs_diff(index)) / sum))
    };
    (0..values.len()).map(at).collect()
}

fn frames(bones: &[Bone], bodies: &[Body], upright: f32) -> Vec<Frame> {
    let names = ["Hips", "LeftHip", "RightHip", "LeftShoulder", "RightShoulder", "Head", "LeftWrist", "RightWrist"];
    let [hips, hip_left, hip_right, left, right, head, hand_left, hand_right] = names.map(|name| find(bones, name));
    let mix = |sum: Vec2, value: Vec2, share: f32| sum + value * share;
    let grounds: Vec<Vec2> = bodies.iter().map(|body| body[hips].0.truncate()).collect();
    let grounds = soft(&grounds, mix, Vec2::ZERO);
    let across = |body: &Body| (body[hip_right].0 - body[hip_left].0) * 2.0 + (body[right].0 - body[left].0);
    // The way they face is square to the hips and the shoulders.
    let ways: Vec<Vec2> = bodies.iter().map(|body| across(body).truncate().perp().normalize_or(Vec2::Y)).collect();
    let ways: Vec<Vec2> = soft(&ways, mix, Vec2::ZERO).into_iter().map(|way| way.normalize_or(Vec2::Y)).collect();
    let down: Vec<[[bool; 2]; 2]> = (0..bodies.len()).map(|index| weights(bones, bodies, index)).collect();

    let frame = |index: usize| {
        let (body, way) = (&bodies[index], ways[index]);
        let level = body[head].1 * Mat3::from_rotation_x(-NOD.to_radians());
        let turned = |value: Vec3| {
            let flat = value.truncate();
            Vec3::new(-way.perp().dot(flat), way.dot(flat), value.z)
        };
        let place = |bone: usize| turned(body[bone].0 - grounds[index].extend(0.0));
        let mut points: [Vec3; Pose::COUNT] = std::array::from_fn(|point| match (POINTS[point], point) {
            (Some(name), _) => place(find(bones, name)),
            (None, 3) => place(left).midpoint(place(right)),
            (None, 5) => turned(level * Vec3::Z),
            (None, 6) => turned(level * Vec3::Y),
            (None, 7) => turned(body[hip_right].0 - body[hip_left].0).normalize_or(Vec3::X),
            // The hands of the dataset point along x when the arms are out.
            (None, 14) => turned(body[hand_left].1.x_axis),
            (None, _) => turned(-body[hand_right].1.x_axis),
        });
        // Everything above the hips goes back round them. The head goes back half as far.
        let hips = points[0];
        let back = |share: f32| Mat3::from_rotation_x((upright * share).to_radians());
        for (point, at) in points.iter_mut().enumerate() {
            match point {
                1..=4 | 8..=13 => *at = hips + back(1.0) * (*at - hips),
                5 | 6 => *at = back(0.5) * *at,
                _ => {}
            }
        }
        let next = (index + EVERY).min(bodies.len() - 1);
        let step = turned((grounds[next] - grounds[index]).extend(0.0)).truncate();
        let turn = -way.angle_to(ways[next]).to_degrees();
        Frame { pose: Pose(points), step, turn, down: down[index] }
    };
    (0..bodies.len()).step_by(EVERY).map(frame).collect()
}

/// Whether the heel and the ball of each foot carry weight: they are low, and they stay in place.
fn weights(bones: &[Bone], bodies: &[Body], index: usize) -> [[bool; 2]; 2] {
    let (before, after) = (index.saturating_sub(2), (index + 2).min(bodies.len() - 1));
    let seconds = whole((after - before).max(1)) / whole(RATE);
    let still = |name: &str, low: f32| {
        let bone = find(bones, name);
        let speed = bodies[after][bone].0.distance(bodies[before][bone].0) / seconds;
        bodies[index][bone].0.z < low && speed < 0.2
    };
    [[still("LeftAnkle", 0.075), still("LeftToe", 0.03)], [still("RightAnkle", 0.075), still("RightToe", 0.03)]]
}
