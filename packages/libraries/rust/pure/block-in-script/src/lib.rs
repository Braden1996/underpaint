//! Scenes as TypeScript.
//!
//! The types are printed from the schema, so code that compiles is a scene that can be read. The
//! helpers work out what people and agents get wrong by hand: how long a walk takes, how long a
//! line takes to say, and where a wall ends when it has a door in it.

mod reference;
mod types;

pub use reference::{reference, symbol};
pub use types::{modules, types};

/// Everything that a scene in TypeScript needs, by file name. The files stand beside the scene, so
/// nothing has to be installed.
pub const LIBRARY: [(&str, &str); 17] = [
    ("schema.ts", include_str!("ts/schema.ts")),
    ("schema-cast.ts", include_str!("ts/schema-cast.ts")),
    ("schema-language.ts", include_str!("ts/schema-language.ts")),
    ("schema-look.ts", include_str!("ts/schema-look.ts")),
    ("schema-movie.ts", include_str!("ts/schema-movie.ts")),
    ("schema-rig.ts", include_str!("ts/schema-rig.ts")),
    ("schema-scene.ts", include_str!("ts/schema-scene.ts")),
    ("schema-shots.ts", include_str!("ts/schema-shots.ts")),
    ("schema-sound.ts", include_str!("ts/schema-sound.ts")),
    ("schema-stage.ts", include_str!("ts/schema-stage.ts")),
    ("camera.ts", include_str!("ts/camera.ts")),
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
    use super::{LIBRARY, modules};

    /// Refresh with `cargo run -p block_in_script --example types -- --write`, then `sgt fix`.
    #[test]
    fn the_types_in_the_repository_are_those_of_the_schema() {
        // The formatter moves lines and signs, and never a word.
        let words = |text: &str| text.chars().filter(|sign| sign.is_alphanumeric()).collect::<String>();
        let files = modules();
        assert_eq!(files.len(), LIBRARY.iter().filter(|(path, _)| path.starts_with("schema")).count());
        for (name, generated) in files {
            let (_, actual) = LIBRARY.iter().find(|(path, _)| *path == name).expect("register the module in LIBRARY");
            assert_eq!(words(actual), words(&generated), "{name}");
        }
        for (name, text) in LIBRARY {
            assert!(!text.contains("export default"), "the desk would treat {name} as a scene");
            assert!(text.lines().count() <= 400, "split {name} into shorter topics");
        }
    }
}
