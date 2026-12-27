//! What touched what, when, where and how hard.

use glam::Vec3;

/// How two things touched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One blow.
    Hit,
    /// It goes over a surface without turning.
    Slide,
    /// It goes over a surface and turns as it goes.
    Roll,
    /// What it hung from gave way.
    Tear,
    /// It broke.
    Break,
}

impl Kind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Hit => "hit",
            Self::Slide => "slide",
            Self::Roll => "roll",
            Self::Tear => "tear",
            Self::Break => "break",
        }
    }
}

/// One time that a loose thing touched something. It says nothing about what a video model makes of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Touch {
    pub kind: Kind,
    pub start: f32,
    /// The same as `start` for a blow.
    pub end: f32,
    /// The place of the loose thing in the list, and what it touched.
    pub what: usize,
    pub with: String,
    pub at: Vec3,
    /// Metres in a second: how much a blow changed, and the fastest of a slide.
    pub speed: f32,
    /// Kilograms of what moves, and newton seconds of the blow.
    pub mass: f32,
    pub impulse: f32,
    /// For a hit, the opposite change in momentum in world coordinates (N s).
    /// As for the scalar impulse, simultaneous contacts are attributed to the strongest one.
    pub reaction: Vec3,
    /// What set it going in the first place: a cause, or whoever pushed it.
    pub cause: Option<String>,
    /// For a slide or a roll, its speed from time to time: second and metres in a second.
    pub speeds: Vec<[f32; 2]>,
}
