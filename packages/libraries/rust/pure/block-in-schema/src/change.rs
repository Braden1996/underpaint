//! What changes while the camera runs: other clothes on somebody, and another place round them.
//!
//! A video model that only reads "then she wears a gown" puts it on her from one frame to the next, or from the first second
//! on. A change that has a start, a middle and an end can be painted half done, asked for by the second, and looked for in
//! the take.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::paint::Wears;
use crate::{Performer, Scene};

/// Other clothes that somebody comes to wear while the scene goes on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Outfit {
    /// The person in this version in the movie's library: "ada/gown". The look and the pictures then come from there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is: Option<String>,
    /// Face, hair, build and clothes once the change is done, in the words of `look`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// A finished picture of them in these clothes, as a path from the scene file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// How they look in the film for people from the middle of the change on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wears: Option<Wears>,
    /// When the first thread changes, and when the last one has. A viewer needs most of a second to follow it.
    pub start: f32,
    pub end: f32,
    /// What a viewer sees of it: where it starts, what moves over what, where it ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
}

/// One of several places that a scene goes through without a cut.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scenery {
    /// The set in the movie's library, and its version: "hotel/night". The look and the pictures then come from there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is: Option<String>,
    /// The place and its light: walls, floor, what stands about, where the light comes from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// A finished picture of the place, as a path from the scene file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sky: Option<String>,
    /// When the first of it is there, and when nothing is left of the place before. Both are 0 for the first place.
    pub start: f32,
    pub end: f32,
    /// How the one becomes the other: through a door, round a corner, or before our eyes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
}

/// What somebody wears at one time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Worn<'a> {
    /// 0 for what they start in, and then the number of the outfit.
    pub number: usize,
    pub look: Option<&'a str>,
    pub image: Option<&'a str>,
    pub wears: Wears,
}

/// Something that turns into something else, seen at one second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turning<'a, T> {
    pub from: Option<T>,
    pub to: T,
    /// How much of it is done, from 0 to 1.
    pub share: f32,
    pub how: Option<&'a str>,
}

/// How much of a change is done at a second.
fn share(start: f32, end: f32, time: f32) -> f32 {
    if time >= end { 1.0 } else { ((time - start) / (end - start).max(1e-3)).clamp(0.0, 1.0) }
}

impl Performer {
    /// What they start in, and then every outfit in order.
    pub fn worn(&self) -> impl Iterator<Item = Worn<'_>> {
        let first = Worn { number: 0, look: self.look.as_deref(), image: self.image.as_deref(), wears: self.wears };
        let others = self.outfits.iter().enumerate().map(|(index, one)| Worn {
            number: index + 1,
            look: one.look.as_deref(),
            image: one.image.as_deref(),
            wears: one.wears.unwrap_or(self.wears),
        });
        std::iter::once(first).chain(others)
    }

    /// The clothes at a second. A change counts from its middle on.
    pub fn worn_at(&self, time: f32) -> Worn<'_> {
        let done = self.outfits.iter().filter(|one| share(one.start, one.end, time) >= 0.5).count();
        let first = Worn { number: 0, look: self.look.as_deref(), image: self.image.as_deref(), wears: self.wears };
        self.worn().nth(done).unwrap_or(first)
    }

    /// The change that goes on at a second, if one does.
    pub fn changing(&self, time: f32) -> Option<Turning<'_, Worn<'_>>> {
        let (index, one) = self.outfits.iter().enumerate().find(|(_, one)| one.start < time && time < one.end)?;
        let (from, to) = (self.worn().nth(index), self.worn().nth(index + 1)?);
        Some(Turning { from, to, share: share(one.start, one.end, time), how: one.how.as_deref() })
    }
}

impl Scene {
    /// The place at a second. A change counts from its middle on.
    pub fn scenery_at(&self, time: f32) -> Option<&Scenery> {
        self.scenery.iter().rev().find(|one| share(one.start, one.end, time) >= 0.5).or_else(|| self.scenery.first())
    }

    /// The change of place that goes on at a second, if one does.
    pub fn moving_on(&self, time: f32) -> Option<Turning<'_, &Scenery>> {
        let (index, to) = self.scenery.iter().enumerate().find(|(_, one)| one.start < time && time < one.end)?;
        let from = index.checked_sub(1).and_then(|before| self.scenery.get(before));
        Some(Turning { from, to, share: share(to.start, to.end, time), how: to.how.as_deref() })
    }
}

#[cfg(test)]
mod tests {
    use crate::{Scene, from_json};

    fn run() -> Scene {
        from_json(
            br#"{ "version": 1, "id": "run", "fps": 24,
              "scenery": [{ "look": "a station", "start": 0, "end": 0 }, { "look": "a hotel", "start": 4, "end": 6 }],
              "cast": [{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "look": "a suit",
                "outfits": [{ "look": "a gown", "start": 4.5, "end": 5.5, "how": "from the shoulders down" }] }] }"#,
        )
        .unwrap()
    }

    #[test]
    fn clothes_change_in_the_middle_and_both_are_known_there() {
        let scene = run();
        let red = &scene.cast[0];
        assert_eq!(
            [4.0, 4.9, 5.1, 9.0].map(|time| red.worn_at(time).look),
            ["a suit", "a suit", "a gown", "a gown"].map(Some)
        );
        let half = red.changing(5.0).unwrap();
        assert_eq!(
            (half.from.and_then(|one| one.look), half.to.look, half.share),
            (Some("a suit"), Some("a gown"), 0.5)
        );
        assert!(red.changing(4.0).is_none() && red.changing(6.0).is_none());
    }

    #[test]
    fn a_place_goes_over_into_the_next() {
        let scene = run();
        let look = |time: f32| scene.scenery_at(time).and_then(|one| one.look.as_deref());
        assert_eq!([0.0, 4.5, 5.5].map(look), [Some("a station"), Some("a station"), Some("a hotel")]);
        assert!(scene.moving_on(5.0).is_some_and(|one| one.from.is_some() && (one.share - 0.5).abs() < 0.01));
        assert!(scene.moving_on(0.0).is_none());
    }
}
