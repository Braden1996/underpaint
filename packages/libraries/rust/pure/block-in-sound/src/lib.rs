//! What is heard in the animatic: made sounds, recordings and voices, in one mix.
//!
//! Every sound runs on the scene's clock, as the people do, and is then cut together shot by shot like the pictures. So a
//! shot that shows a second again is also heard again.

mod heard;
mod make;
mod mix;
mod room;
mod tool;
mod wav;
mod words;

pub use heard::{Heard, Said, heard, said};
pub use mix::{Recordings, Spoken, Stereo, mix};
pub use tool::RATE;
pub use words::{Broken, Word, broken, parts, script, timed};
