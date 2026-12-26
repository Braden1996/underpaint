//! What is heard: sounds, and who speaks with which voice.
//!
//! All of it is for people who judge the film. The guide for the video model stays silent.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One sound of the scene. The animatic plays it and writes its caption.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sound {
    /// What a reader is told, in a few words and without brackets: "hammer hits the shield". Without it the sound is only
    /// heard, as the second layer of one that has a caption.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// The scene's clock when it starts. Below 0 it goes on from the scene before.
    pub start: f32,
    /// When it ends. Without it a hit rings out, and a sound that goes on lasts to the end of the scene.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<f32>,
    #[serde(default)]
    pub level: Level,
    /// The person or prop that it comes from. It is then heard from their side of the picture, and softer from far away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
    /// What Underpaint makes for it, all at once: `["steps", "wind"]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub like: Vec<Noise>,
    /// A recording, as a path from the scene file. When it is there, it takes the place of `like`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// How the finished sound has to be, for whoever makes or looks for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
}

/// How much a sound matters. Every sound of one level is equally loud.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    /// The place itself, under everything else.
    Bed,
    /// Something that happens.
    #[default]
    Main,
    /// The loudest moment of the scene.
    Peak,
}

/// The sounds that Underpaint makes by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Noise {
    /// A wood fire that crackles.
    Fire,
    /// Many people who talk in a room.
    Crowd,
    Rain,
    Wind,
    /// Waves, or water in a harbour.
    Water,
    Birds,
    /// A fight of many, some way off.
    Battle,
    /// Lava, thunder far away, the ground itself.
    Rumble,
    /// The turning of a millstone or a pestle.
    Grind,
    Bubbles,
    /// Drops that fall in a wet place.
    Drip,
    /// A slow heartbeat.
    Pulse,
    /// Somebody walks.
    Steps,
    /// A small animal runs.
    Paws,
    /// A horse gallops.
    Hooves,
    /// Large wings that beat.
    Wings,
    /// Cloth or a banner in the wind.
    Cloth,
    /// Small wheels of a clockwork.
    Gears,
    /// An iron chain that moves.
    Chain,
    /// Rope or wood under load.
    Rope,
    /// Stone drags over stone.
    Scrape,
    /// Something turns slowly through the air.
    Whir,
    /// A low steady tone.
    Hum,
    /// A tone that climbs until the sound ends.
    Rise,
    /// A wide warm stream of air, as in a flight.
    Rush,
    /// Voices that hold a chord.
    Choir,
    /// A slow tone of glass.
    Glass,
    /// One soft clear note.
    Chime,
    /// A church bell.
    Bell,
    /// Coins that land.
    Coins,
    /// A latch, a button, a lock.
    Click,
    /// A fist on wood, or something heavy that is put down.
    Knock,
    /// A blade that leaves its sheath.
    Draw,
    /// Steel on steel.
    Clash,
    /// A heavy hit.
    Blow,
    /// A burst that rolls away.
    Blast,
    /// A gun.
    Shot,
    /// Glass or pottery that breaks.
    Shatter,
    /// A twig or a stem.
    Snap,
    /// Ice or stone that splits.
    Crack,
    /// A great beast.
    Roar,
    /// Somebody breathes out.
    Breath,
}

impl Noise {
    /// Whether it goes on for as long as it is asked to. The others happen once and ring out.
    pub const fn goes_on(self) -> bool {
        !matches!(
            self,
            Self::Chime
                | Self::Bell
                | Self::Coins
                | Self::Click
                | Self::Knock
                | Self::Draw
                | Self::Clash
                | Self::Blow
                | Self::Blast
                | Self::Shot
                | Self::Shatter
                | Self::Snap
                | Self::Crack
                | Self::Roar
                | Self::Breath
        )
    }
}

/// The voice of a person in the animatic. A model on this computer reads their lines with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Voice {
    /// The reader that comes closest.
    pub like: Reader,
    /// Below 1 the voice is deeper and comes from a larger body, above 1 it is higher and from a smaller one. From 0.7 to
    /// 1.4.
    #[serde(default = "plain")]
    pub pitch: f32,
    /// How the voice of the finished film has to be: "an old man, warm, sure of himself".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
}

const fn plain() -> f32 {
    1.0
}

/// The voices of the reading model. The names are the model's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Reader {
    /// British man.
    George,
    /// British man.
    Fable,
    /// British man.
    Lewis,
    /// British man.
    Daniel,
    /// American man.
    Michael,
    /// American man.
    Fenrir,
    /// American man.
    Puck,
    /// American man.
    Onyx,
    /// American man.
    Echo,
    /// American man.
    Eric,
    /// American man.
    Liam,
    /// American man.
    Adam,
    /// American man, old.
    Santa,
    /// British woman.
    Emma,
    /// British woman.
    Isabella,
    /// British woman.
    Alice,
    /// British woman.
    Lily,
    /// American woman.
    Heart,
    /// American woman.
    Bella,
    /// American woman.
    Nicole,
    /// American woman.
    Aoede,
    /// American woman.
    Kore,
    /// American woman.
    Sarah,
    /// American woman.
    Nova,
    /// American woman.
    Sky,
    /// American woman.
    Alloy,
    /// American woman.
    Jessica,
    /// American woman.
    River,
}

impl Reader {
    /// What the model calls it: the country, then woman or man, then the name.
    pub const fn code(self) -> &'static str {
        match self {
            Self::George => "bm_george",
            Self::Fable => "bm_fable",
            Self::Lewis => "bm_lewis",
            Self::Daniel => "bm_daniel",
            Self::Michael => "am_michael",
            Self::Fenrir => "am_fenrir",
            Self::Puck => "am_puck",
            Self::Onyx => "am_onyx",
            Self::Echo => "am_echo",
            Self::Eric => "am_eric",
            Self::Liam => "am_liam",
            Self::Adam => "am_adam",
            Self::Santa => "am_santa",
            Self::Emma => "bf_emma",
            Self::Isabella => "bf_isabella",
            Self::Alice => "bf_alice",
            Self::Lily => "bf_lily",
            Self::Heart => "af_heart",
            Self::Bella => "af_bella",
            Self::Nicole => "af_nicole",
            Self::Aoede => "af_aoede",
            Self::Kore => "af_kore",
            Self::Sarah => "af_sarah",
            Self::Nova => "af_nova",
            Self::Sky => "af_sky",
            Self::Alloy => "af_alloy",
            Self::Jessica => "af_jessica",
            Self::River => "af_river",
        }
    }
}
