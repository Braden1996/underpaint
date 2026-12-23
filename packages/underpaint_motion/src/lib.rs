//! Where everybody is, and how they stand, at any second.
//!
//! Everything here is a pure function of the scene and the time. Any frame can be asked for
//! first, and the answer never depends on the frames before it.
//!
//! The walk is computed and not recorded. Feet stay where they land and legs reach them, so
//! nobody slides. It is meant for planning a shot, and recorded movement will replace it.

mod body;
mod gait;
mod joint;
mod time;
mod track;

pub use body::{Bone, Figure, Marks, Part};
pub use joint::{bearing_of, forward, right_of, turn_between};
pub use time::{lerp, smooth};

use glam::{Vec2, Vec3};
use underpaint_schema::{Action, Hand, Performer, Prop, Scene, Shape};

use track::Track;

/// A prop at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Solid {
    pub id: String,
    pub centre: Vec3,
    pub size: Vec3,
    pub shape: Shape,
    /// The bearing its depth points along.
    pub facing: f32,
}

/// Everything on the stage at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Moment {
    pub people: Vec<Figure>,
    pub props: Vec<Solid>,
}

/// A scene that can be asked where everything is.
#[derive(Debug, Clone)]
pub struct Stage<'a> {
    scene: &'a Scene,
    tracks: Vec<Track>,
}

impl<'a> Stage<'a> {
    pub fn new(scene: &'a Scene) -> Self {
        Self { scene, tracks: scene.cast.iter().map(Track::new).collect() }
    }

    pub const fn scene(&self) -> &'a Scene {
        self.scene
    }

    /// The last second at which anything is filmed or done.
    pub fn end(&self) -> f32 {
        let shots = self.scene.shots.iter().map(|shot| shot.from + shot.seconds);
        shots.chain(self.tracks.iter().map(Track::end)).fold(0.0, f32::max)
    }

    /// Everything on the stage at one moment.
    pub fn at(&self, time: f32) -> Moment {
        let cast = self.scene.cast.iter().zip(&self.tracks).enumerate();
        let people: Vec<Figure> = cast
            .map(|(index, (person, track))| {
                let gaze = track.gaze(time).and_then(|(name, since)| Some((self.eyes(name, time)?, since)));
                body::pose(person, track, time, gaze, carries(person, time), index)
            })
            .collect();
        let props = self.scene.props.iter().map(|prop| self.solid(prop, time, &people)).collect();
        Moment { people, props }
    }

    /// Where a person stands on the ground, without working out the body.
    pub fn place(&self, name: &str, time: f32) -> Option<Vec2> {
        let index = self.scene.cast.iter().position(|person| person.id == name)?;
        self.tracks.get(index).map(|track| track.place(time))
    }

    /// What somebody who looks at this name looks at.
    fn eyes(&self, name: &str, time: f32) -> Option<Vec3> {
        if let Some(person) = self.scene.cast.iter().find(|person| person.id == name) {
            return self.place(name, time).map(|place| place.extend(person.height * 0.93));
        }
        let prop = self.scene.props.iter().find(|prop| prop.id == name)?;
        let holder = self.scene.cast.iter().find(|person| holds(person, name, time).is_some());
        holder.map_or_else(
            || Some(resting(prop).centre),
            |person| self.place(&person.id, time).map(|place| place.extend(person.height * 0.55)),
        )
    }

    fn solid(&self, prop: &Prop, time: f32, people: &[Figure]) -> Solid {
        let mut solid = resting(prop);
        for (person, figure) in self.scene.cast.iter().zip(people) {
            if let Some(hand) = holds(person, &prop.id, time) {
                let grip = figure.hands[usize::from(hand == Hand::Right)];
                solid.centre = grip - Vec3::Z * solid.size.z.mul_add(0.5, 0.03);
                solid.facing = figure.facing + prop.facing;
                return solid;
            }
        }
        // A thing that was put down stays under the place where the hand let go of it.
        let dropped = self.scene.cast.iter().filter_map(|person| Some((person, let_go(person, &prop.id, time)?)));
        if let Some((person, when)) = dropped.max_by(|a, b| a.1.total_cmp(&b.1))
            && let Some(place) = self.place(&person.id, when)
        {
            solid.centre = place.extend(solid.size.z / 2.0);
        }
        solid
    }
}

fn resting(prop: &Prop) -> Solid {
    let size = Vec3::from(prop.size);
    let centre = Vec2::from(prop.at).extend(size.z.mul_add(0.5, prop.lift));
    Solid { id: prop.id.clone(), centre, size, shape: prop.shape, facing: prop.facing }
}

fn carries(person: &Performer, time: f32) -> [bool; 2] {
    let mut hands = [false; 2];
    for action in &person.actions {
        if let Action::Hold { hand, start, end, .. } = action
            && (*start..*end).contains(&time)
        {
            hands[usize::from(*hand == Hand::Right)] = true;
        }
    }
    hands
}

fn holds(person: &Performer, name: &str, time: f32) -> Option<Hand> {
    person.actions.iter().find_map(|action| match action {
        Action::Hold { prop, hand, start, end } if prop == name && (*start..*end).contains(&time) => Some(*hand),
        Action::Hold { .. } | Action::Walk { .. } | Action::Look { .. } => None,
    })
}

fn let_go(person: &Performer, name: &str, time: f32) -> Option<f32> {
    let ends = person.actions.iter().filter_map(|action| match action {
        Action::Hold { prop, end, .. } if prop == name && *end <= time => Some(*end),
        Action::Hold { .. } | Action::Walk { .. } | Action::Look { .. } => None,
    });
    ends.max_by(f32::total_cmp)
}
