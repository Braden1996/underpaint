//! How much of somebody the guide film shows: a shape, and apart from it how soft that shape is.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Scene;

/// The shape that stands for somebody in the guide film. A video model copies what it sees, so each shape shows only what
/// has to come out exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Likeness {
    /// An upright box in their colour: where they are, how big and how high. For a fight, a fall or a rescue. It has no
    /// front, so the words have to say which way they face.
    Box,
    /// One solid with a head on it, which shows which way they look. For talk, looks and calm moves.
    Blob,
    /// A body with arms and legs. The model copies its pose, stiffness and all, so it is for a pose that has to be exact.
    Body,
}

/// How much the guide film shows of some people. Whatever nobody says, Underpaint chooses by itself. The closest one counts,
/// for the shape and for the blur alone: somebody in one shot, then somebody, then a shot, then the whole scene. Of two that are as
/// close, the later one counts.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct Detail {
    /// The people that it is about. Without any name it is everybody. A prop may stand here for its blur.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub of: Vec<String>,
    /// The one shot that it is for, by its name. Without it, every shot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<Likeness>,
    /// How soft the edges are, from 0 to 1, all the time. It does not change the shape. 0 keeps them sharp also where Underpaint
    /// would blur them. For a few seconds of a shot, use `blurs`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blur: Option<f32>,
    /// Why it is so. For people, and not for the video model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl Detail {
    /// How close it is to somebody in a shot, or nothing when it is not about them.
    fn close(&self, name: &str, everybody: bool, shot: Option<&str>) -> Option<u8> {
        let named = self.of.iter().any(|one| one == name);
        let here = self.shot.is_none() || self.shot.as_deref() == shot;
        ((named || self.of.is_empty() && everybody) && here)
            .then(|| u8::from(named) * 2 + u8::from(self.shot.is_some()))
    }
}

impl Scene {
    /// The entry of `guide` that says something about somebody, or about a prop by its name, in one shot. `says` picks what is
    /// asked for.
    pub fn told<What>(
        &self,
        name: &str,
        shot: Option<&str>,
        says: impl Fn(&Detail) -> Option<What>,
    ) -> Option<(What, &Detail)> {
        let person = self.cast.iter().any(|person| person.id == name);
        let all = self.guide.iter().filter_map(|one| Some((one.close(name, person, shot)?, says(one)?, one)));
        all.max_by_key(|(close, ..)| *close).map(|(_, what, one)| (what, one))
    }

    /// The shape that the scene asks for. Nothing is Underpaint's own choice.
    pub fn likeness(&self, name: &str, shot: Option<&str>) -> Option<Likeness> {
        self.told(name, shot, |one| one.shape).map(|(shape, _)| shape)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Likeness, from_json};

    #[test]
    fn the_closest_entry_counts_for_each_of_the_two() {
        let text = r#"{ "version": 1, "id": "yard", "fps": 24,
            "props": [ { "id": "cart", "at": [3, 3], "size": [1, 1, 1] } ],
            "cast": [ { "id": "red", "height": 1.7, "at": [0, 0], "facing": 0 }, { "id": "blue", "height": 1.8, "at": [1, 0], "facing": 0 } ],
            "guide": [ { "of": ["red"], "shot": "talk", "shape": "blob" }, { "of": ["red"], "blur": 0.4 },
                { "shot": "talk", "shape": "body" }, { "shape": "box", "blur": 0.1 }, { "shape": "box", "blur": 0.2 } ] }"#;
        let scene = from_json(text.as_bytes()).unwrap();
        let blur = |name: &str, shot: &str| scene.told(name, Some(shot), |one| one.blur).map(|(blur, _)| blur);
        assert_eq!(scene.likeness("red", Some("talk")), Some(Likeness::Blob));
        assert_eq!(scene.likeness("blue", Some("talk")), Some(Likeness::Body));
        assert_eq!(scene.likeness("red", Some("run")), Some(Likeness::Box));
        // The blur of somebody goes on where only their shape is told.
        assert_eq!(blur("red", "talk"), Some(0.4));
        assert_eq!(blur("blue", "run"), Some(0.2));
        // What is said of everybody is not said of a cart.
        assert_eq!(blur("cart", "run"), None);
    }
}
