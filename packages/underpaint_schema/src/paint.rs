//! Colour, material and light. People judge a scene by these. The video model never sees them,
//! because it copies a painted surface instead of making a real one.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

/// A colour, written as `#rrggbb`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Colour(pub [u8; 3]);

impl TryFrom<String> for Colour {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let wrong = || format!("\"{text}\" is not a colour. Write it as \"#8a6f4e\"");
        let digits =
            text.strip_prefix('#').filter(|digits| digits.len() == 6 && digits.is_ascii()).ok_or_else(wrong)?;
        let part = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok().ok_or_else(wrong);
        Ok(Self([part(0)?, part(2)?, part(4)?]))
    }
}

impl From<Colour> for String {
    fn from(Colour([red, green, blue]): Colour) -> Self {
        format!("#{red:02x}{green:02x}{blue:02x}")
    }
}

impl JsonSchema for Colour {
    fn schema_name() -> Cow<'static, str> {
        "Colour".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "string", "pattern": "^#[0-9a-fA-F]{6}$", "description": "A colour, as `#rrggbb`." })
    }
}

/// What a surface is made of. Each has a pattern in its real size, and a colour of its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Material {
    /// Smooth and plain.
    #[default]
    Plaster,
    /// Rough blocks in rows.
    Stone,
    Brick,
    /// Planks that stand up.
    Wood,
    /// Round stones in the ground.
    Cobbles,
    Earth,
    Grass,
    Snow,
    Sand,
    Water,
    /// Leaves and needles, seen as a mass.
    Leaves,
    /// Rows of tiles on a roof.
    Tiles,
    Metal,
    Cloth,
}

/// The form of a prop inside its size.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    #[default]
    Block,
    /// Stands on its round end.
    Cylinder,
    Ball,
    /// Stands on its round end, with the point up.
    Cone,
    /// A round tube that lies flat. Its height is how thick the tube is.
    Ring,
    /// Two slopes that meet in a ridge along its width.
    Roof,
}

/// Light that a prop gives off. It moves with the prop.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Glow {
    #[serde(alias = "color")]
    pub colour: Colour,
    /// The distance in metres at which it is as bright as a lit room. A candle is 0.5, a lantern
    /// 1.5, a bonfire 5. At 0 it shines and lights nothing, which costs no time to draw.
    pub reach: f32,
}

/// The sky, and the light that comes from it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Sky {
    #[default]
    Day,
    /// A low, warm sun with long shadows.
    Golden,
    /// Soft light without shadows.
    Overcast,
    /// The blue hour, after the sun is gone.
    Dusk,
    /// The moon.
    Night,
}

/// The light on the whole stage.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Light {
    #[serde(default)]
    pub sky: Sky,
    /// Where the sun or the moon stands: its bearing, and its height in degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sun: Option<[f32; 2]>,
    /// How thick the air is, from 0 for clear to 1 for fog.
    #[serde(default)]
    pub haze: f32,
}

/// What the ground is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Floor {
    pub material: Material,
    #[serde(default, alias = "color", skip_serializing_if = "Option::is_none")]
    pub colour: Option<Colour>,
}

impl Default for Floor {
    fn default() -> Self {
        Self { material: Material::Earth, colour: None }
    }
}

/// The outline of somebody's clothes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Cut {
    /// A shirt and trousers.
    #[default]
    Plain,
    /// Open at the front, down to the knee.
    Coat,
    /// Closed, down to the ankle.
    Robe,
}

/// What is on somebody's head.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Head {
    #[default]
    Short,
    Long,
    Bald,
    Hood,
    Helmet,
}

/// How somebody looks in the film for people.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Wears {
    #[serde(default)]
    pub cut: Cut,
    #[serde(default)]
    pub head: Head,
    /// Shirt, coat or robe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<Colour>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legs: Option<Colour>,
    /// Hair, hood or helmet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hair: Option<Colour>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skin: Option<Colour>,
}
