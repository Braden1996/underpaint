//! Scenes as TypeScript.
//!
//! The types are printed from the schema, so code that compiles is a scene that can be read. The
//! helpers work out what people and agents get wrong by hand: how long a walk takes, how long a
//! line takes to say, and where a wall ends when it has a door in it.

mod types;

pub use types::types;

/// Everything that a scene in TypeScript needs, by file name. The files stand beside the scene, so
/// nothing has to be installed.
pub const LIBRARY: [(&str, &str); 7] = [
    ("schema.ts", include_str!("ts/schema.ts")),
    ("stage.ts", include_str!("ts/stage.ts")),
    ("moving.ts", include_str!("ts/moving.ts")),
    ("causes.ts", include_str!("ts/causes.ts")),
    ("actor.ts", include_str!("ts/actor.ts")),
    ("library.ts", include_str!("ts/library.ts")),
    ("underpaint.ts", include_str!("ts/underpaint.ts")),
];

/// A first scene that has no faults.
pub const STARTER: &str = include_str!("ts/scene.effect.ts");

#[cfg(test)]
mod tests {
    use super::{LIBRARY, types};

    /// `cargo run -p block_in_script --example types > packages/libraries/rust/pure/block-in-script/src/ts/schema.ts`
    /// and then `sgt fix` prints them again.
    #[test]
    fn the_types_in_the_repository_are_those_of_the_schema() {
        // The formatter moves lines and signs, and never a word.
        let words = |text: &str| text.chars().filter(|sign| sign.is_alphanumeric()).collect::<String>();
        assert_eq!(words(LIBRARY[0].1), words(&types()));
    }
}
