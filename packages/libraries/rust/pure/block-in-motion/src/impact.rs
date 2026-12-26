//! What touches what: every blow, slide and break of a thing with a weight, and every step of the people.
//!
//! Sounds, cuts and the words for a video model all take their moments from here, so none of them invents one.

use block_in_physics::Kind;
use block_in_schema::Material;
use glam::Vec3;

use crate::stage::Stage;

/// One contact. It says what the plan holds. A finished film may show it a little earlier or later.
#[derive(Debug, Clone, PartialEq)]
pub struct Impact {
    pub kind: Kind,
    pub start: f32,
    pub end: f32,
    /// The prop that moves, and what it touches: a prop, a person, "ground" or "hook".
    pub what: String,
    pub with: String,
    pub material: Material,
    /// Nothing for a person or a hook.
    pub on: Option<Material>,
    pub at: Vec3,
    /// Metres in a second, kilograms, and newton seconds.
    pub speed: f32,
    pub mass: f32,
    pub impulse: f32,
    /// The cause that set it going, or the person who did.
    pub cause: Option<String>,
    /// For a slide or a roll, its speed from time to time: second and metres in a second.
    pub speeds: Vec<[f32; 2]>,
}

/// One foot that comes down.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub time: f32,
    pub who: String,
    pub at: Vec3,
    /// Metres in a second that the person goes.
    pub speed: f32,
    pub right: bool,
}

impl Stage<'_> {
    /// Every contact of a thing with a weight, in order of time.
    pub fn impacts(&self) -> Vec<Impact> {
        let Some(falls) = &self.falls else { return Vec::new() };
        let made = |name: &str| self.scene.props.iter().find(|prop| prop.id == name).map(|prop| prop.material);
        let all = falls.past.touches.iter().filter_map(|touch| {
            let what = falls.name(touch.what)?;
            Some(Impact {
                kind: touch.kind,
                start: touch.start,
                end: touch.end,
                what: what.to_owned(),
                material: made(what).unwrap_or_default(),
                on: if touch.with == "ground" { Some(self.scene.ground.material) } else { made(&touch.with) },
                with: touch.with.clone(),
                at: touch.at,
                speed: touch.speed,
                mass: touch.mass,
                impulse: touch.impulse,
                cause: touch.cause.clone(),
                speeds: touch.speeds.clone(),
            })
        });
        all.collect()
    }

    /// Which way things fall at one second, in metres in a second in each second.
    pub fn pull(&self, time: f32) -> Vec3 {
        crate::falls::pull(self.scene, time).0
    }

    /// The first second at which each thing with a weight moved though nothing had made it.
    pub fn uncaused(&self) -> Vec<(&str, f32)> {
        let Some(falls) = &self.falls else { return Vec::new() };
        let all = falls.past.uncaused.iter().enumerate();
        all.filter_map(|(index, time)| Some((falls.name(index)?, (*time)?))).collect()
    }

    /// Every step of everybody who walks or runs, in order of time.
    pub fn steps(&self) -> Vec<Step> {
        /// Looks in each second, and the height of the ball of a foot that is down, for each metre of the body.
        const LOOKS: f32 = 30.0;
        const DOWN: f32 = 0.022;
        let mut steps = Vec::new();
        for (index, person) in self.scene.cast.iter().enumerate() {
            let track = &self.tracks[index];
            let tall = crate::body::trunk(person);
            let mut up = [false; 2];
            let looks = (0_u16..).map(|look| f32::from(look) / LOOKS).take_while(|time| *time <= self.end());
            for time in looks {
                let speed = track.place(time + 0.05).distance(track.place(time - 0.05)) / 0.1;
                let feet = self.recorded(index, time);
                for (side, up) in up.iter_mut().enumerate() {
                    let down = feet[side].z < DOWN * tall;
                    if down && *up && speed > 0.3 {
                        let raft = self.raft(index, time);
                        let at = raft.map_or(feet[side], |raft| raft.out(feet[side]));
                        steps.push(Step { time, who: person.id.clone(), at, speed, right: side == 1 });
                    }
                    *up = !down;
                }
            }
        }
        steps.sort_by(|a, b| a.time.total_cmp(&b.time));
        steps
    }
}
