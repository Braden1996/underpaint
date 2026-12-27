//! What belongs to a whole movie and to no single scene: its style, its library, and where its scenes stand.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Detail, Preferences};

/// A movie: what `movie.ts` or `movie.json` holds, beside the scenes. Everything in it may be left out.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct Movie {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional directing preferences for all the scenes, before local choices.
    #[serde(rename = "filmLanguage", skip_serializing_if = "Option::is_none")]
    pub film_language: Option<Preferences>,
    /// How the whole movie is made and photographed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
    /// How much the guide film shows of whom, in every scene. What a scene says itself goes before what is as close here.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub guide: Vec<Detail>,
    /// Everybody and everything that the movie shows. Each is described and pictured once.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub library: Vec<Entry>,
    /// Scenes that share a place and a time, in the order of the movie.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sequences: Vec<Sequence>,
    /// Scenes that belong to no sequence. They stand after the sequences. Without this and without sequences, every scene of the
    /// folder is in the movie, in the order of the file names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scenes: Option<Vec<Placed>>,
}

/// How a movie is made and photographed, whatever it shows. Underpaint suggests none of it. Say what a camera crew would have to know, and
/// leave out what does not matter.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct Style {
    /// What the film is made of: "live action on 16 mm film", "stop motion with felt puppets".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub medium: Option<String>,
    /// The lenses and how the camera is held.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lens: Option<String>,
    /// Where the light comes from, and how hard it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light: Option<String>,
    /// The few colours, and how strong they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
    /// Grain, skin, cloth, dust: what surfaces look like up close.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub texture: Option<String>,
    /// What must never be in it. For whoever makes a picture. It does not go to a video model, which often films what it is told to leave out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avoid: Option<String>,
    /// Frames that show the style.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pictures: Vec<Reference>,
}

/// Where and when something happens.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct Setting {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The time of the day and of the year.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hour: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weather: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sky: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pictures: Vec<Reference>,
}

/// Scenes that follow each other and share a setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sequence {
    pub id: String,
    /// Only the directing preferences that change in this sequence.
    #[serde(default, rename = "filmLanguage", skip_serializing_if = "Option::is_none")]
    pub film_language: Option<Preferences>,
    pub scenes: Vec<Placed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setting: Option<Setting>,
    /// Only what differs from the style of the movie.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

/// A scene in its place in the movie: the name of its file, or the name with what only this scene has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Placed {
    File(String),
    Own(Box<Own>),
}

/// A scene with a setting or a style of its own. It says only what differs from its sequence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Own {
    pub file: String,
    /// The scene file itself can override each of these preferences.
    #[serde(default, rename = "filmLanguage", skip_serializing_if = "Option::is_none")]
    pub film_language: Option<Preferences>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setting: Option<Setting>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

/// What something in the library is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    /// Somebody whom the viewer has to know again.
    Character,
    /// A group of people whom nobody has to know again. Its versions are different faces and clothes.
    Extras,
    Prop,
    /// A place with everything that stands in it.
    Set,
}

/// Somebody or something in the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub kind: Kind,
    /// What is the same in every version. It goes into every request, word for word.
    pub look: String,
    /// What must be true in every picture: "the scar is on her left hand".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keep: Vec<String>,
    /// What went wrong before, or would be wrong.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub avoid: Vec<String>,
    /// Pictures that hold for every version, such as a face.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pictures: Vec<Reference>,
    /// Outfits and ages of a person, states of a prop, hours and weather of a set, by their names.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub versions: BTreeMap<String, Version>,
}

/// One way that somebody or something looks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Version {
    /// Only what this version adds: the clothes, the broken seal, the snow.
    pub look: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pictures: Vec<Reference>,
}

/// One picture, with one job. It shows one view: a model copies a page of several views as a grid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    /// Its path from the movie file.
    pub file: String,
    pub shows: Shows,
    /// Whether it goes to a video model. Without it, the picture is only a try.
    #[serde(default, skip_serializing_if = "is_false")]
    pub chosen: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made: Option<Made>,
}

/// The one job of a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Shows {
    /// Who it is.
    Face,
    /// All of it, from the front: the build and the clothes.
    Whole,
    Back,
    /// One part from close by.
    Detail,
    Place,
    Sky,
    /// A finished frame of the film, in the shape of the film.
    Frame,
}

/// How a picture was made, so that somebody can make the next one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct Made {
    /// The model and its settings, or the camera.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// The pictures that it was made from.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub from: Vec<String>,
    /// What it cost, with the unit: "2 credits".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<String>,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde passes every field by reference")]
const fn is_false(value: &bool) -> bool {
    !*value
}

impl Placed {
    /// The name of the file.
    pub const fn file(&self) -> &String {
        match self {
            Self::File(file) => file,
            Self::Own(own) => &own.file,
        }
    }

    pub const fn setting(&self) -> Option<&Setting> {
        match self {
            Self::File(_) => None,
            Self::Own(own) => own.setting.as_ref(),
        }
    }

    pub const fn style(&self) -> Option<&Style> {
        match self {
            Self::File(_) => None,
            Self::Own(own) => own.style.as_ref(),
        }
    }
}
