//! Free sounds and music for a film.
//!
//! [`sources`] knows how to ask each place and how to read its answer. [`Licence`] says what a film may do with a sound, and
//! nothing that it may not use is ever shown. [`measure()`] listens to a recording and says in numbers what somebody who
//! cannot hear needs. [`Book`] is the list beside a movie of every sound that it took, and writes the credits.
//!
//! Nothing here opens a file or asks a network. The command does.

mod book;
mod find;
mod licence;
mod measure;
pub mod sources;

pub use book::{Book, Kept, Played, Wrong};
pub use find::{Found, Kind, Query, best};
pub use licence::{Licence, Terms, Use};
pub use measure::{Hit, Key, Loop, Measured, RATE, measure};
