//! What each shot word means, in numbers.

use glam::Vec3;
use underpaint_motion::Marks;
use underpaint_schema::{Angle, Side, Size};

/// How a size fills the picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    /// The part of a standing body that is framed, as a share of its height.
    pub body: f32,
    /// The share of the picture's height that this part fills.
    pub share: f32,
    /// The share for a thing, which is always framed whole.
    pub thing: f32,
}

pub const fn span(size: Size) -> Span {
    let (body, share, thing) = match size {
        Size::Establishing => (1.0, 0.15, 0.07),
        Size::Wide => (1.0, 0.42, 0.16),
        Size::Full => (1.0, 0.8, 0.28),
        Size::MediumFull => (0.63, 0.84, 0.36),
        Size::Medium => (0.40, 0.82, 0.44),
        Size::MediumClose => (0.28, 0.80, 0.58),
        Size::Close => (0.175, 0.74, 0.75),
        Size::ExtremeClose => (0.09, 0.72, 1.5),
    };
    Span { body, share, thing }
}

pub(crate) const fn ends(size: Size, marks: &Marks) -> (Vec3, Vec3) {
    match size {
        Size::Establishing | Size::Wide | Size::Full => (marks.feet, marks.crown),
        Size::MediumFull => (marks.thighs, marks.crown),
        Size::Medium => (marks.waist, marks.crown),
        Size::MediumClose => (marks.chest, marks.crown),
        Size::Close => (marks.shoulders, marks.crown),
        Size::ExtremeClose => (marks.chin, marks.brow),
    }
}

/// Degrees above the subject's middle, and degrees that the camera leans.
pub(crate) const fn angle(angle: Angle) -> (f32, f32) {
    match angle {
        Angle::GroundLevel => (-24.0, 0.0),
        Angle::LowAngle => (-14.0, 0.0),
        Angle::EyeLevel => (0.0, 0.0),
        Angle::HighAngle => (26.0, 0.0),
        Angle::Overhead => (78.0, 0.0),
        Angle::Dutch => (0.0, 12.0),
    }
}

/// Degrees clockwise from the subject's front.
pub(crate) const fn side(side: Side) -> f32 {
    match side {
        Side::Front => 0.0,
        Side::FrontRight => 38.0,
        Side::Right => 90.0,
        Side::BackRight => 142.0,
        Side::Behind => 180.0,
        Side::BackLeft => -142.0,
        Side::Left => -90.0,
        Side::FrontLeft => -38.0,
    }
}
