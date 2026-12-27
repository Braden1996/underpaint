//! What falls, swings, slides and hits.
//!
//! A run starts at second 0 and goes on in even steps, so the same world gives the same result to the bit on every
//! machine, and a longer run begins like a shorter one. Nothing here knows about scenes: a caller says what stands
//! still, what goes its own way and what is loose, and gets back where each loose thing was and what it touched.
//!
//! The solver is Rapier with `enhanced-determinism`. Every sine that this crate needs itself comes from `libm`.

mod convert;
mod form;
mod log;
mod motor;
mod own;
mod run;
mod slide;
#[cfg(test)]
mod tests;
mod world;

pub use form::Form;
pub use log::{Kind, Touch};
pub use motor::Motor;
pub use run::{Past, RATE, Sample, run};
pub use slide::slide;

use glam::{Quat, Vec3};

/// Another number whenever the same world gives another result. What was drawn before is then drawn again.
pub const VERSION: u32 = 1;

/// Where the middle of something is, and how it is turned.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub centre: Vec3,
    pub turn: Quat,
}

/// One solid piece. Its size is its width, its depth and its height before it is turned.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub place: Place,
    pub size: Vec3,
    pub form: Form,
}

/// Something that stands still for the whole run.
#[derive(Debug, Clone, PartialEq)]
pub struct Still {
    pub name: String,
    pub piece: Piece,
}

/// Something that goes its own way and pushes what it meets: a person, a cart with keys.
#[derive(Debug, Clone, PartialEq)]
pub struct Driven {
    pub name: String,
    pub size: Vec3,
    pub form: Form,
}

/// What keeps a loose thing from going where it likes. Places are on the stage, when the run starts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Link {
    /// It hangs from `hook` by a place on it. It tears off when it is pulled with `holds` times its own weight.
    Hang {
        hook: Vec3,
        holds: Option<f32>,
    },
    Rail {
        along: Vec3,
    },
    Hinge {
        edge: Vec3,
        axis: Vec3,
    },
}

/// A push: metres in a second that it gets, and who gave it.
#[derive(Debug, Clone, PartialEq)]
pub struct Push {
    pub time: f32,
    pub speed: Vec3,
    pub cause: String,
}

/// Something with a weight of its own.
#[derive(Debug, Clone, PartialEq)]
pub struct Loose {
    pub name: String,
    /// The first piece is the thing itself, and its middle is what the run writes down.
    pub pieces: Vec<Piece>,
    /// Kilograms of all of it.
    pub mass: f32,
    pub bounce: f32,
    pub grip: f32,
    pub link: Option<Link>,
    /// The second that sets it free, and the cause.
    pub freed: Option<(f32, String)>,
    pub pushes: Vec<Push>,
    /// Metres in a second at which it breaks.
    pub breaks: Option<f32>,
    /// The seconds in which somebody carries it, and who.
    pub carried: Vec<(f32, f32, String)>,
}

/// Which way things fall at one moment, in metres in a second in each second, and the cause that turned it last.
#[derive(Debug, Clone, PartialEq)]
pub struct Gravity {
    pub pull: Vec3,
    pub cause: Option<String>,
}

/// Everything that a run needs to know.
pub trait World {
    fn still(&self) -> Vec<Still>;
    fn driven(&self) -> Vec<Driven>;
    fn loose(&self) -> Vec<Loose>;
    /// Where each driven thing is, in the order of [`World::driven`], with its height now: somebody who crouches is lower.
    fn places(&self, time: f32) -> Vec<(Place, f32)>;
    /// Where a loose thing is while somebody carries it.
    fn carried(&self, loose: usize, time: f32) -> Option<Place>;
    fn gravity(&self, time: f32) -> Gravity;
    /// The height of the ground, when there is one.
    fn ground(&self) -> Option<f32>;
}
