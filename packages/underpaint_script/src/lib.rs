//! Scenes as TypeScript.
//!
//! The types are printed from the schema, so code that compiles is a scene that can be read. The
//! helpers work out what people and agents get wrong by hand: how long a walk takes, how long a
//! line takes to say, and where a wall ends when it has a door in it.

mod types;

pub use types::types;

/// The helpers, which stand after the types in one file.
const HELPERS: &str = include_str!("../ts/helpers.ts");

/// One file with every type and every helper. A scene imports it from beside itself, so nothing has to be installed.
pub fn library() -> String {
    format!("{}\n{}", types(), HELPERS.split_once("// ---\n").map_or(HELPERS, |(_, helpers)| helpers))
}

/// A first scene that has no faults.
pub const STARTER: &str = include_str!("../ts/starter.ts");
