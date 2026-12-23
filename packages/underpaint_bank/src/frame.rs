//! One moment of a recording.

use glam::{Vec2, Vec3};

/// The places and directions that a frame holds. Of a pair, the left one is first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Joint {
    Hips,
    Waist,
    Chest,
    /// Between the shoulders.
    Neck,
    /// The base of the skull.
    Skull,
    /// The way that the face points. A direction.
    Face,
    /// From the base of the skull to the crown. A direction.
    Crown,
    /// From the left hip to the right hip. A direction.
    Pelvis,
    Shoulder,
    Elbow = 10,
    Wrist = 12,
    /// From the wrist to the fingertips. A direction.
    Fingers = 14,
    Knee = 16,
    Ankle = 18,
    /// The ball of the foot.
    Ball = 20,
}

/// Where the whole body is at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose(pub [Vec3; Self::COUNT]);

impl Pose {
    pub const COUNT: usize = 22;

    pub const fn at(&self, joint: Joint) -> Vec3 {
        self.0[joint as usize]
    }

    /// The left or the right one of a pair: 0 or 1.
    pub const fn pair(&self, joint: Joint, side: usize) -> Vec3 {
        self.0[joint as usize + side]
    }

    /// The same pose with left and right changed.
    #[must_use]
    pub fn mirrored(&self) -> Self {
        let mut other = *self;
        let first = Joint::Shoulder as usize;
        for (index, point) in self.0.iter().enumerate() {
            let to = if index < first { index } else { first + ((index - first) ^ 1) };
            other.0[to] = Vec3::new(-point.x, point.y, point.z);
        }
        // It still goes from left to right.
        other.0[Joint::Pelvis as usize] = self.at(Joint::Pelvis) * Vec3::new(1.0, -1.0, -1.0);
        other
    }
}

/// One moment of a recording, and how the body got there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub pose: Pose,
    /// The way over the ground from this frame to the next: right and ahead, as a share of the height.
    pub step: Vec2,
    /// Degrees clockwise from this frame to the next.
    pub turn: f32,
    /// Whether the heel and the ball of each foot carry weight.
    pub down: [[bool; 2]; 2],
}

/// A part of the row of frames that was recorded in one go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clip {
    /// The manner of moving, as its place in the list of manners.
    pub manner: u8,
    pub first: usize,
    pub count: usize,
}
