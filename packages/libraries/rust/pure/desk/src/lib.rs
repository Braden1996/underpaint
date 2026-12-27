//! What a viewer needs of a scene.
//!
//! A viewer knows nothing about walking, cameras or prompts. It gets the key frames, and where everybody
//! and everything is all the time, as plain numbers. So it can never show another scene than the one that was
//! checked.

mod brief;
mod chance;
mod happening;
mod keys;
mod portrait;
mod sight;
mod track;
mod turning;

pub use brief::{brief, name_of};
pub use keys::{Key, Kind, keys};
pub use portrait::{Portrait, portrait, portrayed};
pub use sight::Sight;
pub use track::{Frame, RATE, Track, track};

use block_in_draw::{Air, COLOURS, usual_top};
use block_in_motion::Stage;
use block_in_schema::{Colour, Scene};
use block_in_sound::{Heard, heard};
use rayon::prelude::*;
use serde::Serialize;
use underpaint_pack::{Craft, deeds, handled};

use crate::sight::sights;

/// Everything about one scene that does not come from a finished film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Desk {
    /// Without what people do, how things move and what is heard, which `deeds`, `tracks` and `sounds` say.
    pub scene: Scene,
    pub shots: Vec<Shown>,
    pub keys: Vec<Key>,
    /// What is heard besides the lines, in the seconds of the film.
    pub sounds: Vec<Heard>,
    pub people: Vec<Person>,
    /// The props that play a part: somebody uses them or wears them, or they move. The others dress the set.
    pub handled: Vec<String>,
    pub air: Sky,
}

/// One shot, in the seconds of the finished film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Shown {
    pub id: String,
    /// Solved camera controls, shared with the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rig: Option<String>,
    pub start: f32,
    pub end: f32,
    pub deeds: Vec<Told>,
    /// Who and what is in the picture, and when.
    pub sights: Vec<Sight>,
}

/// What somebody does, in the seconds of the finished film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Told {
    pub who: String,
    pub does: String,
    pub craft: Craft,
    /// The words of a spoken line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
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

/// Where everybody and everything is, shot by shot. It is a hundred times larger than all the rest together.
pub fn tracks(scene: &Scene) -> Vec<Track> {
    let stage = Stage::new(scene);
    scene.shots.par_iter().map(|shot| track(scene, &stage, shot)).collect()
}

/// Everything that a viewer shows, without the movement.
pub fn desk(scene: &Scene) -> Desk {
    let stage = Stage::new(scene);
    let mut film = 0.0;
    let mut shots = Vec::new();
    for shot in &scene.shots {
        let last = shot.from + shot.seconds;
        // No earlier and no later than the shot.
        let at = |time: f32| time.clamp(shot.from, last) - shot.from + film;
        let told = deeds(&stage, shot).into_iter();
        let told = told.map(|deed| Told {
            who: deed.who,
            does: deed.does,
            craft: deed.craft,
            line: deed.line,
            start: at(deed.start),
            end: deed.end.map(at),
        });
        shots.push(Shown {
            id: shot.id.clone(),
            rig: shot.rig.as_ref().map(block_in_schema::CameraRig::summary),
            start: film,
            end: film + shot.seconds,
            deeds: told.collect(),
            sights: sights(&stage, shot, film),
        });
        film += shot.seconds;
    }
    let guide = |index: usize| COLOURS.get(index).map_or([0.6; 3], |(_, colour)| *colour);
    let people = scene.cast.iter().enumerate();
    let people = people
        .map(|(index, person)| Person { id: person.id.clone(), guide: guide(index), top: usual_top(index) })
        .collect();
    let handled = handled(scene).into_iter().map(str::to_owned).collect();
    let mut still = scene.clone();
    still.cast.iter_mut().for_each(|person| person.actions.clear());
    still.props.iter_mut().for_each(|prop| prop.moves.clear());
    still.sounds.clear();
    let sounds = heard(scene);
    Desk { scene: still, shots, keys: keys(&stage), sounds, people, handled, air: Air::new(&scene.light).into() }
}
