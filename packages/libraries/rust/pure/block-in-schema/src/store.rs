//! Reading and writing a scene. JSON is for people and diffs. `MessagePack` is for programs.

use std::fmt;

use crate::Scene;

/// Why a file is not a scene. The text names the field and what was expected there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadError(String);

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ReadError {}

/// Reads a scene from JSON.
pub fn from_json(bytes: &[u8]) -> Result<Scene, ReadError> {
    serde_json::from_slice(bytes).map_err(|error| ReadError(error.to_string()))
}

/// Reads a scene from `MessagePack`.
pub fn from_msgpack(bytes: &[u8]) -> Result<Scene, ReadError> {
    rmp_serde::from_slice(bytes).map_err(|error| ReadError(error.to_string()))
}

/// Writes a scene as JSON with one field on each line, so that a diff shows what changed.
pub fn to_json(scene: &Scene) -> Result<Vec<u8>, ReadError> {
    serde_json::to_vec_pretty(scene).map_err(|error| ReadError(error.to_string()))
}

/// Writes a scene as `MessagePack`. Fields keep their names, so a newer reader can still read it.
pub fn to_msgpack(scene: &Scene) -> Result<Vec<u8>, ReadError> {
    rmp_serde::to_vec_named(scene).map_err(|error| ReadError(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::{from_json, from_msgpack, to_json, to_msgpack};

    /// Tests start in the folder of their crate.
    const GATE: &str = "../../../../../examples/gate.scene.json";

    #[test]
    fn a_scene_survives_both_formats() {
        let scene = from_json(&std::fs::read(GATE).unwrap()).unwrap();
        assert_eq!(from_msgpack(&to_msgpack(&scene).unwrap()).unwrap(), scene);
        assert_eq!(from_json(&to_json(&scene).unwrap()).unwrap(), scene);
    }

    #[test]
    fn a_lift_survives_both_formats_and_stays_out_of_ground_level_scenes() {
        let mut scene = from_json(&std::fs::read(GATE).unwrap()).unwrap();
        assert_eq!(scene.cast[0].lift, 0.0);
        assert!(serde_json::to_value(&scene.cast[0]).unwrap().get("lift").is_none());
        scene.cast[0].lift = 1.25;
        assert_eq!(from_json(&to_json(&scene).unwrap()).unwrap(), scene);
        assert_eq!(from_msgpack(&to_msgpack(&scene).unwrap()).unwrap(), scene);
    }

    #[test]
    fn a_misspelt_field_is_named() {
        let text = std::fs::read_to_string(GATE).unwrap().replacen("\"seconds\"", "\"secnods\"", 1);
        let error = from_json(text.as_bytes()).unwrap_err().to_string();
        assert!(error.contains("secnods"), "{error}");
    }
}
