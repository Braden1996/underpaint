//! What a viewer needs of a scene.
//!
//! A viewer knows nothing about walking, cameras or prompts. It gets the key frames, and where everybody
//! and everything is all the time, as plain numbers. So it can never show another scene than the one that was
//! checked.

mod chance;
mod keys;
mod track;

pub use keys::{Key, Kind, keys};
pub use track::{Frame, RATE, Track, track};

use serde::Serialize;
use underpaint_draw::{Air, COLOURS, usual_top};
use underpaint_motion::Stage;
use underpaint_pack::deeds;
use underpaint_schema::{Colour, Scene};

/// Everything about one scene that does not come from a finished film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Desk<'a> {
    pub scene: &'a Scene,
    pub shots: Vec<Shown>,
    pub keys: Vec<Key>,
    pub people: Vec<Person>,
    pub air: Sky,
}

/// One shot, in the seconds of the finished film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Shown {
    pub id: String,
    pub start: f32,
    pub end: f32,
    pub deeds: Vec<Told>,
    pub track: Track,
}

/// What somebody does, in the seconds of the finished film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Told {
    pub who: String,
    pub does: String,
    pub start: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Person {
    pub id: String,
    /// Their colour in the guide, from 0 to 1 for red, green and blue.
    pub guide: [f32; 3],
    /// The colour of their top when the scene names none.
    pub top: Colour,
}

/// The light of the scene, as the film has it. Colours are linear.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Sky {
    /// The way to the sun.
    pub sun: [f32; 3],
    pub beam: [f32; 3],
    /// The sky overhead, and at the horizon.
    pub top: [f32; 3],
    pub low: [f32; 3],
    /// Light on what faces up, and on what faces down.
    pub above: [f32; 3],
    pub below: [f32; 3],
    /// The share of light that a metre of air scatters.
    pub haze: f32,
    pub exposure: f32,
}

impl From<Air> for Sky {
    fn from(air: Air) -> Self {
        Self {
            sun: air.sun.into(),
            beam: air.sun_light.into(),
            top: air.top.into(),
            low: air.low.into(),
            above: air.above.into(),
            below: air.below.into(),
            haze: air.haze,
            exposure: air.exposure,
        }
    }
}

/// Everything that a viewer shows.
pub fn desk(scene: &Scene) -> Desk<'_> {
    let stage = Stage::new(scene);
    let mut film = 0.0;
    let mut shots = Vec::new();
    for shot in &scene.shots {
        let last = shot.from + shot.seconds;
        // No earlier and no later than the shot.
        let at = |time: f32| time.clamp(shot.from, last) - shot.from + film;
        let told = deeds(&stage, shot).into_iter();
        let told =
            told.map(|deed| Told { who: deed.who, does: deed.does, start: at(deed.start), end: deed.end.map(at) });
        shots.push(Shown {
            id: shot.id.clone(),
            start: film,
            end: film + shot.seconds,
            deeds: told.collect(),
            track: track(scene, &stage, shot),
        });
        film += shot.seconds;
    }
    let guide = |index: usize| COLOURS.get(index).map_or([0.6; 3], |(_, colour)| *colour);
    let people = scene.cast.iter().enumerate();
    let people = people
        .map(|(index, person)| Person { id: person.id.clone(), guide: guide(index), top: usual_top(index) })
        .collect();
    Desk { scene, shots, keys: keys(&stage), people, air: Air::new(&scene.light).into() }
}
