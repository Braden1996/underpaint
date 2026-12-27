//! The scene as something that can be asked where everything is.

use std::sync::Arc;

use block_in_schema::{Action, Grip, Hand, Likeness, Pace, Pose, Scene, Shot};
use glam::{Vec2, Vec3};

use crate::act::{Contact, Goal, Keep, Touch, contacts, jolt, keeps, posture};
use crate::attend::{Attention, HEAD_MOST, attend};
use crate::body::{self, Cue, Figure, trunk};
use crate::choose::whole;
use crate::course::{Beat, Course, beats};
use crate::falls::Falls;
use crate::haze::{Haze, hazes, room};
use crate::joint::{forward, turn_between};
use crate::ride::keyed;
use crate::solid::Solid;
use crate::take::Take;
use crate::track::Track;

/// Everything on the stage at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Moment {
    pub people: Vec<Figure>,
    pub props: Vec<Solid>,
    /// What the guide film shows out of focus.
    pub hazes: Vec<Haze>,
}

/// One contact that the scene asks for, and how near it comes.
#[derive(Debug, Clone, PartialEq)]
pub struct Meeting {
    pub who: String,
    pub what: String,
    pub hand: Hand,
    pub time: f32,
    /// Metres between the palm, or the tip of what it holds, and the place it goes to.
    pub gap: f32,
    /// Where the person stands, and the place on the ground under what they reach for.
    pub from: Vec2,
    pub to: Vec2,
}

/// Who has a prop, in which hand and when. A gift ends one and starts the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Held<'a> {
    pub prop: &'a str,
    pub who: &'a str,
    pub hand: Hand,
    pub grip: Grip,
    pub start: f32,
    pub end: f32,
}

/// A scene that can be asked where everything is.
#[derive(Debug, Clone)]
pub struct Stage<'a> {
    pub(crate) scene: &'a Scene,
    pub(crate) tracks: Vec<Track>,
    /// The recorded movement of each person.
    pub(crate) takes: Vec<Take>,
    pub(crate) beasts: Vec<crate::paws::Gait>,
    pub(crate) keeps: Vec<Keep<'a>>,
    pub(crate) flights: Vec<crate::things::Flight<'a>>,
    pub(crate) contacts: Vec<Vec<Contact<'a>>>,
    /// What has a weight, and where it goes because of it.
    pub(crate) falls: Option<Arc<Falls>>,
    pub(crate) active: crate::active::Motion,
}

impl<'a> Stage<'a> {
    pub fn new(scene: &'a Scene) -> Self {
        let keeps = keeps(&scene.cast);
        let contacts = (0..scene.cast.len()).map(|index| contacts(&scene.cast, index, &keeps)).collect();
        let tracks = scene
            .cast
            .iter()
            .map(|person| {
                let mut track = Track::new(person, &scene.cast);
                for intent in &scene.direction {
                    if let block_in_schema::Direction::RunThrough { who, cause } = intent
                        && *who == person.id
                        && let Some(event) = scene.causes.iter().find(|event| event.id == *cause)
                    {
                        track.through(event.at);
                    }
                }
                track
            })
            .collect();
        let mut stage = Self {
            scene,
            tracks,
            takes: Vec::new(),
            beasts: crate::paws::gaits(scene),
            keeps,
            flights: Vec::new(),
            contacts,
            falls: None,
            active: crate::active::Motion::default(),
        };
        stage.takes = (0..scene.cast.len()).map(|index| stage.take(index)).collect();
        for (index, person) in scene.cast.iter().enumerate() {
            if scene.motion.feet.contains(&person.id) {
                stage.fit_steps(index);
            }
        }
        stage.bind_wrists();
        stage.pulls();
        // The authored paths drive the prop pass. Its impulses then feed the pose motors.
        stage.falls = Falls::of(&stage);
        stage.active = crate::active::Motion::of(&stage);
        stage.launch();
        stage
    }

    /// Finds the recordings that go the way of one person.
    fn take(&self, index: usize) -> Take {
        let person = &self.scene.cast[index];
        let beat = |beat: usize| {
            let time = whole(beat) / block_in_bank::RATE;
            let track = &self.tracks[index];
            let walk = track.walk(time).filter(|walk| time < walk.end);
            let [runs, sprints] =
                [walk.is_some_and(|walk| walk.pace.runs()), walk.is_some_and(|walk| walk.pace == Pace::Sprint)];
            Beat { place: track.place(time), facing: self.attention(index, time).facing, runs, sprints }
        };
        let course = Course { beats: (0..=beats(self.end() + 1.0)).map(beat).collect(), tall: trunk(person) };
        Take::new(
            &course,
            person.manner as u8,
            index,
            self.scene.motion.stride.contains(&person.id),
            &self.tracks[index],
            &self.scene.motion.protect,
        )
    }

    fn attention(&self, index: usize, time: f32) -> Attention {
        let person = &self.scene.cast[index];
        let track = &self.tracks[index];
        let look = track.gaze(time).and_then(|(name, since, left)| Some((self.eyes(name, time)?, since, left)));
        let look =
            self.raft(index, time).map_or(look, |raft| look.map(|(at, since, left)| (raft.into(at), since, left)));
        let posture = posture(person, time);
        let lower = self.low_eyes(index, time, (posture.prone, posture.hang));
        attend(person, track, time, &posture, look, lower)
    }

    pub const fn scene(&self) -> &'a Scene {
        self.scene
    }

    /// The last second at which anything is filmed or done.
    pub fn end(&self) -> f32 {
        let shots = self.scene.shots.iter().map(|shot| {
            // A sliced rig can still aim at the original midpoint or look ahead beyond the cut.
            let end = shot.from + shot.seconds;
            let clock = shot.rig.as_ref().and_then(|rig| rig.clock);
            clock.map_or(end, |[from, seconds]| end.max(from + seconds))
        });
        shots.chain(self.tracks.iter().map(Track::end)).fold(0.0, f32::max)
    }

    /// Everything on the stage at one moment, without what is soft for one shot only.
    pub fn at(&self, time: f32) -> Moment {
        self.seen(time, None)
    }

    fn seen(&self, time: f32, shot: Option<&str>) -> Moment {
        let mut people = self.people(time);
        let mut props = self.solids(time, &people);
        self.settle_paws(time, &mut props);
        for (index, figure) in people.iter_mut().enumerate() {
            let at = |time: f32| self.figure(index, time, self.clings(index, time));
            figure.loose = room(self.scene, figure, (time, shot), &at);
            figure.bare = self.scene.likeness(&figure.id, shot) == Some(Likeness::Body);
        }
        Moment { people, props, hazes: hazes(self, time, shot) }
    }

    /// Everything on the stage as one shot films it.
    pub fn filmed(&self, shot: &Shot, time: f32) -> Moment {
        let mut moment = self.seen(time, Some(&shot.id));
        for prop in &mut moment.props {
            prop.away = shot.without.contains(&prop.id);
        }
        moment
    }

    /// Every time that somebody has a prop.
    pub fn held(&self) -> impl Iterator<Item = Held<'a>> + '_ {
        self.keeps.iter().map(|keep| Held {
            prop: keep.prop,
            who: &self.scene.cast[keep.person].id,
            hand: keep.hand,
            grip: keep.grip,
            start: keep.start,
            end: keep.end,
        })
    }

    /// Every contact that the scene asks for, measured at the second when it has to be there.
    pub fn meetings(&self) -> Vec<Meeting> {
        let mut found = Vec::new();
        for (index, contacts) in self.contacts.iter().enumerate() {
            // Whoever hangs is put where the hands reach the edge.
            for contact in contacts.iter().filter(|contact| !matches!(contact.goal, Goal::Edge(_))) {
                let moment = self.at(contact.start);
                let person = &moment.people[index];
                let Some(place) = self.goal(contact, index, contact.start, &moment.people, &moment.props) else {
                    continue;
                };
                let what = match contact.goal {
                    Goal::Body(name, _)
                    | Goal::Handle(name, _)
                    | Goal::Between(name)
                    | Goal::Lying(name)
                    | Goal::Edge(name) => name,
                };
                let side = usize::from(contact.hand == Hand::Right);
                // Reciprocal wrists move during a solve. Test the actual grip instead of its steering proxy.
                let actual = (self.scene.motion.hands || self.mutual(contact.start))
                    .then(|| self.hand_contacts(&moment, contact.start))
                    .and_then(|grips| {
                        grips.into_iter().find(|grip| {
                            !contact.blow
                                && grip.who == person.id
                                && grip.hand == contact.hand
                                && grip.what == what
                                && grip.kind != "edge"
                        })
                    });
                let gap = actual.map_or_else(
                    || person.hands[side].distance(self.short(contact, index, person, place)),
                    |grip| grip.gap,
                );
                found.push(Meeting {
                    who: person.id.clone(),
                    what: what.to_owned(),
                    hand: contact.hand,
                    time: contact.start,
                    gap,
                    from: person.place.truncate(),
                    to: place.truncate(),
                });
            }
        }
        found
    }

    /// The balls of both feet of somebody, before anything carries them. The left one is first.
    pub(crate) fn recorded(&self, index: usize, time: f32) -> [Vec3; 2] {
        self.takes[index].at(time).feet.balls
    }

    /// The local pose before contact correction, tumbling or travel on a platform.
    pub(crate) fn uncarried(&self, index: usize, time: f32, touches: [Option<Touch>; 2]) -> Figure {
        let person = &self.scene.cast[index];
        let track = &self.tracks[index];
        let hit = jolt(&self.scene.cast, &person.id, time);
        let tumble = track.tumble(time);
        let mut posture = posture(person, time);
        posture.crouch = posture.crouch.max(track.drag.bend(time));
        self.brace(index, time, &mut posture.prone);
        if posture.brace > 0.0 {
            posture.step = (1.0 - track.stands(time)) * (1.0 - crate::smooth(posture.prone / 0.2));
        }
        if let Some(tumble) = tumble {
            tumble.bend(&mut posture, time);
        }
        let edge = if posture.over > 0.0 { self.edge(index, time, Pose::Hang) } else { None };
        let mut attention = self.attention(index, time);
        if let Some(edge) = edge {
            // They face the wall, and look no further round than a neck goes.
            attention.facing += turn_between(attention.facing, edge.facing()) * posture.over;
            let gaze = turn_between(attention.facing, attention.gaze).clamp(-HEAD_MOST, HEAD_MOST);
            attention.gaze = attention.facing + gaze;
        }
        let cue = Cue {
            attention,
            response: self.response(index, time),
            lifted: track.drag.lift(time),
            grips: [Hand::Left, Hand::Right].map(|hand| {
                let kept = self
                    .keeps
                    .iter()
                    .find(|keep| keep.person == index && keep.hand == hand && (keep.start..keep.end).contains(&time));
                kept.map(|keep| keep.grip)
            }),
            touches,
            posture,
            seat: self.seat(index, time),
            edge,
            brink: if posture.prone > 0.0 { self.edge(index, time, Pose::Prone) } else { None },
            room: self.room(index, time),
            jolt: if hit > 0.0 { self.blow(index, time) * hit } else { Vec3::ZERO },
            index,
        };
        body::pose(person, track.place(time), &self.takes[index].at(time), time, &cue)
    }

    /// Somebody without the blurs of the scene.
    pub(crate) fn figure(&self, index: usize, time: f32, touches: [Option<Touch>; 2]) -> Figure {
        let mut figure = self.uncarried(index, time, touches);
        let tumble = self.tracks[index].tumble(time);
        if self.scene.motion.feet.contains(&figure.id) {
            self.plant_feet(index, time, &mut figure);
        }
        let figure = match tumble {
            Some(tumble) => tumble.turn(figure, time),
            None => figure,
        };
        let mut figure = figure;
        figure.loose = tumble.and_then(|tumble| tumble.loose(&figure, time));
        match self.raft(index, time) {
            Some(raft) => raft.carry(figure),
            None => figure,
        }
    }

    /// The free metres in front of somebody's chest, when another person stands there.
    fn room(&self, index: usize, time: f32) -> Option<f32> {
        /// Half the depth of a body, and of what is held.
        const BODY: f32 = 0.3;
        let track = &self.tracks[index];
        let (here, ahead) = (track.place(time), forward(track.heading(time)).truncate());
        let others = self.tracks.iter().enumerate().filter(|(other, _)| *other != index && self.beside(index, *other));
        let gaps = others.map(|(_, other)| other.place(time) - here).filter(|gap| gap.perp_dot(ahead).abs() < 0.35);
        gaps.map(|gap| gap.dot(ahead)).filter(|far| (0.0..1.2).contains(far)).reduce(f32::min).map(|far| far - BODY)
    }

    /// The way in which the last blow drives somebody.
    fn blow(&self, index: usize, time: f32) -> Vec3 {
        let name = &self.scene.cast[index].id;
        let from = self.scene.cast.iter().zip(&self.tracks).find(|(person, _)| {
            let strikes = |action: &Action| {
                matches!(action, Action::Strike { at, start, .. } if at == name && (0.0..1.0).contains(&(time - start)))
            };
            person.actions.iter().any(strikes)
        });
        let here = self.tracks[index].place(time);
        from.map_or(Vec3::ZERO, |(_, track)| (here - track.place(time)).normalize_or(Vec2::ZERO).extend(0.0))
    }

    /// The top of what somebody sits or lies on, under their hips.
    fn seat(&self, index: usize, time: f32) -> Option<Vec3> {
        let person = &self.scene.cast[index];
        let (on, back) = person.actions.iter().find_map(|action| {
            let Action::Pose { pose, on: Some(on), start, end, .. } = action else { return None };
            let back = match pose {
                Pose::Lie => 0.47,
                Pose::Ride => 0.0,
                Pose::Bow | Pose::Crouch | Pose::Kneel | Pose::Sit => 0.25,
                Pose::Prone => -0.47,
                Pose::Hang => return None,
            };
            (*start..end + 1.0).contains(&time).then_some((on, back))
        })?;
        let prop = self.scene.props.iter().find(|prop| prop.id == *on)?;
        let track = &self.tracks[index];
        let behind = track.place(time).extend(0.0) - forward(track.heading(time)) * (back * trunk(person));
        let height = if prop.on == person.on {
            let (prop, _) = keyed(prop, time);
            prop.lift + prop.size[2] - person.lift
        } else {
            let surface = self.solid(prop, time, &[]);
            let top = surface.centre + surface.axes[2] * (surface.size.z * 0.5);
            self.raft(index, time).map_or(top.z, |base| base.into(top).z)
        };
        Some(behind.with_z(height))
    }

    /// What somebody who looks at this name looks at.
    fn eyes(&self, name: &str, time: f32) -> Option<Vec3> {
        if let Some(person) = self.scene.cast.iter().find(|person| person.id == name) {
            let posture = posture(person, time);
            let low = posture.sit.max(posture.kneel).mul_add(0.3, posture.lie * 0.85);
            let index = self.scene.cast.iter().position(|one| one.id == name)?;
            let eyes = self.tracks[index].place(time).extend(person.height * (0.93 - low));
            let lower = self.low_eyes(index, time, (posture.prone, posture.hang));
            let eyes = lower.map_or(eyes, |(low, share)| eyes.lerp(low, share));
            return Some(self.raft(index, time).map_or(eyes, |raft| raft.out(eyes)));
        }
        let prop = self.scene.props.iter().find(|prop| prop.id == name)?;
        if let Some(on) = &prop.on {
            // What somebody wears is where they are.
            let person = self.scene.cast.iter().any(|person| person.id == *on);
            return if person { self.eyes(on, time) } else { Some(self.solid(prop, time, &[]).centre) };
        }
        Some(self.prop_target(prop, time))
    }
}
