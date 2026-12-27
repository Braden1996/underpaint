//! Authorial intentions. A production promise belongs in direction or expect.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

macro_rules! terms {
    ($name:ident, $words:literal, $($choice:ident),+ $(,)?) => {
        #[doc = $words]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
        #[serde(rename_all = "lowercase")]
        pub enum $name { $($choice),+ }

        impl $name {
            /// In catalogue order.
            pub const ALL: &'static [Self] = &[$(Self::$choice),+];
        }
    };
}

terms!(
    Profile,
    "A broad directing preference. A local intention takes priority.",
    Intimate,
    Observational,
    Contemplative,
    Melancholic,
    Classical,
    Theatrical,
    Naturalistic,
    Documentary,
    Formalistic,
    Expressionistic,
    Dreamlike,
    Surreal,
    Kinetic,
    Immersive,
    Epic,
    Heroic,
    Suspenseful,
    Paranoid,
    Claustrophobic,
    Visceral,
    Deadpan,
    Playful,
    Romantic,
    Frenetic
);
terms!(
    Genre,
    "Break a tie between otherwise equal treatments. Omit when unknown.",
    Drama,
    Comedy,
    Thriller,
    Horror,
    Action,
    Adventure,
    Romance,
    Fantasy,
    Documentary,
    Western,
    Mystery,
    Scifi
);
terms!(
    Purpose,
    "What the viewer should have time to understand.",
    Reaction,
    Reveal,
    Exchange,
    Pursuit,
    Action,
    Settling
);
terms!(
    Rhythm,
    "Hold asks for one continuous view. Fragment welcomes an interruption.",
    Hold,
    Fragment,
    Accelerate,
    Settle,
    Steady
);
terms!(CameraMotion, "The desired movement of the camera, independent of the actors.", Still, Drift, Follow, Surge);
terms!(
    Attention,
    "What should draw the eye. Withhold keeps the subject back until the end of the interval.",
    Face,
    Detail,
    Action,
    Space,
    Withhold
);
terms!(
    Viewpoint,
    "Whose experience should shape the shot. For a shared view name the listener too.",
    Single,
    Shared,
    Subjective,
    Observer
);
terms!(Variation, "Ask for contrast with the previous beat or preserve a repeated motif.", Vary, Repeat);

/// Relative influence within a blend. A missing weight counts as one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Blend {
    pub name: Profile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<f32>,
}

/// A local value replaces the same field inherited from the movie, sequence or placement.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct Preferences {
    /// Pass [] to clear an inherited blend. No genre or profile is required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub styles: Option<Vec<Blend>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genre: Option<Genre>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rhythm: Option<Rhythm>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motion: Option<CameraMotion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attention: Option<Attention>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewpoint: Option<Viewpoint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variation: Option<Variation>,
}

/// Seconds on the performance clock. A cut exactly at either end leaves a hold intact.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Beat {
    pub id: String,
    /// First second of the performance to consider.
    pub from: f32,
    /// First second outside this beat. Use an actor's clock so it follows the performance.
    pub until: f32,
    /// The person or prop whose part of the story matters here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// The person responding in an exchange or sharing the view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listener: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<Purpose>,
    /// A private note for the director. Never parsed or sent to a video model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(flatten)]
    pub preferences: Preferences,
}

/// What a viewer should experience. Beats may overlap and need no corresponding cut.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmLanguage {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub beats: Vec<Beat>,
    #[serde(flatten)]
    pub preferences: Preferences,
    /// Field provenance after movie dressing. Never a scene input.
    #[serde(skip)]
    pub origins: BTreeMap<String, String>,
}

impl Preferences {
    /// Layer a more local choice over defaults, recording where each explicit field came from.
    pub fn overlay(&mut self, other: &Self, source: &str, origins: &mut BTreeMap<String, String>) {
        macro_rules! field {
            ($name:ident) => {
                if other.$name.is_some() {
                    self.$name.clone_from(&other.$name);
                    origins.insert(stringify!($name).to_owned(), source.to_owned());
                }
            };
        }
        field!(styles);
        field!(genre);
        field!(rhythm);
        field!(motion);
        field!(attention);
        field!(viewpoint);
        field!(variation);
    }
}

#[cfg(test)]
mod tests {
    use crate::{Movie, from_json, from_msgpack, to_json, to_msgpack};

    #[test]
    fn only_a_scene_can_hold_beats() {
        let data = r#"{"version":1,"id":"news","fps":24,"filmLanguage":{"styles":[{"name":"deadpan"}],
            "beats":[{"id":"change","from":0,"until":2,"rhythm":"hold","styles":[]}]}}"#;
        let scene = from_json(data.as_bytes()).unwrap();
        assert_eq!(from_msgpack(&to_msgpack(&scene).unwrap()).unwrap(), scene);
        assert_eq!(from_json(&to_json(&scene).unwrap()).unwrap(), scene);
        from_json(data.replace("rhythm", "rythm").as_bytes()).unwrap_err();
        serde_json::from_str::<Movie>(r#"{"filmLanguage":{"beats":[]}}"#).unwrap_err();
        let old = from_json(br#"{"version":1,"id":"old","fps":24}"#).unwrap();
        assert!(!String::from_utf8(to_json(&old).unwrap()).unwrap().contains("filmLanguage"));
    }
}
