//! The scene as something that can be asked where everything is.

use std::sync::Arc;

use block_in_schema::{Action, Grip, Hand, Pace, Pose, Scene, Shot};
use glam::{Vec2, Vec3};

use crate::act::{Contact, Goal, Keep, Touch, contacts, jolt, keeps, posture};
use crate::attend::{Attention, attend};
use crate::body::{self, Cue, Figure, trunk};
use crate::choose::whole;
use crate::course::{Beat, Course, beats};
use crate::falls::Falls;
use crate::haze::{Haze, hazes, room};
use crate::joint::{forward, right_of};
use crate::ride::keyed;
use crate::solid::{Solid, on_body};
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
    pub start: f32,
    pub end: f32,
}

/// A scene that can be asked where everything is.
#[derive(Debug, Clone)]
pub struct Stage<'a> {
    pub(crate) scene: &'a Scene,
    pub(crate) tracks: Vec<Track>,
    /// The recorded movement of each person.
    takes: Vec<Take>,
    pub(crate) keeps: Vec<Keep<'a>>,
    contacts: Vec<Vec<Contact<'a>>>,
    /// What has a weight, and where it goes because of it.
    pub(crate) falls: Option<Arc<Falls>>,
}

impl<'a> Stage<'a> {
    pub fn new(scene: &'a Scene) -> Self {
        let keeps = keeps(&scene.cast);
        let contacts = (0..scene.cast.len()).map(|index| contacts(&scene.cast, index, &keeps)).collect();
        let tracks = scene.cast.iter().map(Track::new).collect();
        let mut stage = Self { scene, tracks, takes: Vec::new(), keeps, contacts, falls: None };
        stage.takes = (0..scene.cast.len()).map(|index| stage.take(index)).collect();
        // People push things and are never pushed, so they are worked out first.
        stage.falls = Falls::of(&stage);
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
        Take::new(&course, person.manner as u8, index)
    }

    fn attention(&self, index: usize, time: f32) -> Attention {
        let person = &self.scene.cast[index];
        let track = &self.tracks[index];
        let look = track.gaze(time).and_then(|(name, since, left)| Some((self.eyes(name, time)?, since, left)));
        let look =
            self.raft(index, time).map_or(look, |raft| look.map(|(at, since, left)| (raft.into(at), since, left)));
        attend(person, track, time, &posture(person, time), look)
    }

    /// How far any recording is from the way that this person goes between two seconds, and when
    /// most. 0 is a way that people go, and from 1 on nobody goes like that.
    pub fn strain(&self, name: &str, start: f32, end: f32) -> Option<(f32, f32)> {
        let index = self.scene.cast.iter().position(|person| person.id == name)?;
        self.takes.get(index).map(|take| take.strain(start, end))
    }

    pub const fn scene(&self) -> &'a Scene {
        self.scene
    }

    /// The last second at which anything is filmed or done.
    pub fn end(&self) -> f32 {
        let shots = self.scene.shots.iter().map(|shot| shot.from + shot.seconds);
        shots.chain(self.tracks.iter().map(Track::end)).fold(0.0, f32::max)
    }

    /// Everything on the stage at one moment, without what is soft for one shot only.
    pub fn at(&self, time: f32) -> Moment {
        self.seen(time, None)
    }

    fn seen(&self, time: f32, shot: Option<&str>) -> Moment {
        // Hands go to other people, so everybody first stands as if nobody reached for anything.
        let mut people: Vec<Figure> = (0..self.tracks.len()).map(|index| self.figure(index, time, [None; 2])).collect();
        let reaching = |contact: &Contact<'_>| contact.share(time) != (0.0, 0.0);
        if self.contacts.iter().flatten().any(reaching) {
            let props = self.solids(time, &people);
            let settled = people.iter().enumerate().map(|(index, person)| {
                let touches = self.touches(index, time, &people, &props);
                if touches == [None; 2] { person.clone() } else { self.figure(index, time, touches) }
            });
            people = settled.collect();
        }
        let props = self.solids(time, &people);
        for (index, figure) in people.iter_mut().enumerate().filter(|(_, figure)| figure.loose.is_none()) {
            let at = |time: f32| self.figure(index, time, [None, None]);
            figure.loose = room(self.scene, figure, (time, shot), &at);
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
            start: keep.start,
            end: keep.end,
        })
    }

    /// Every contact that the scene asks for, measured at the second when it has to be there.
    pub fn meetings(&self) -> Vec<Meeting> {
        let mut found = Vec::new();
        for (index, contacts) in self.contacts.iter().enumerate() {
            for contact in contacts {
                let moment = self.at(contact.start);
                let person = &moment.people[index];
                let Some(place) = self.goal(contact, index, contact.start, &moment.people, &moment.props) else {
                    continue;
                };
                let what = match contact.goal {
                    Goal::Body(name, _) | Goal::Handle(name, _) | Goal::Between(name) | Goal::Lying(name) => name,
                };
                let side = usize::from(contact.hand == Hand::Right);
                found.push(Meeting {
                    who: person.id.clone(),
                    what: what.to_owned(),
                    hand: contact.hand,
                    time: contact.start,
                    gap: person.hands[side].distance(self.short(contact, index, person, place)),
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

    /// Somebody without the blurs of the scene.
    pub(crate) fn figure(&self, index: usize, time: f32, touches: [Option<Touch>; 2]) -> Figure {
        let person = &self.scene.cast[index];
        let track = &self.tracks[index];
        let hit = jolt(&self.scene.cast, &person.id, time);
        let tumble = track.tumble(time);
        let mut posture = posture(person, time);
        if let Some(tumble) = tumble {
            tumble.bend(&mut posture, time);
        }
        let cue = Cue {
            attention: self.attention(index, time),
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
            room: self.room(index, time),
            jolt: if hit > 0.0 { self.blow(index, time) * hit } else { Vec3::ZERO },
            index,
        };
        let figure = body::pose(person, track.place(time), &self.takes[index].at(time), time, &cue);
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
            };
            (*start..end + 1.0).contains(&time).then_some((on, back))
        })?;
        let prop = self.scene.props.iter().find(|prop| prop.id == *on)?;
        let track = &self.tracks[index];
        let behind = track.place(time).extend(0.0) - forward(track.heading(time)) * (back * trunk(person));
        let (prop, _) = keyed(prop, time);
        Some(behind.with_z(prop.lift + prop.size[2]))
    }

    fn touches(&self, index: usize, time: f32, people: &[Figure], props: &[Solid]) -> [Option<Touch>; 2] {
        [Hand::Left, Hand::Right].map(|hand| {
            // The contact that is nearest in time wins, so that one goes over into the next.
            let shares = self.contacts[index].iter().filter(|contact| contact.hand == hand).map(|contact| {
                let (share, back) = contact.share(time);
                (contact, share, back)
            });
            let (contact, share, back) = shares.max_by(|a, b| (a.1 + a.2).total_cmp(&(b.1 + b.2)))?;
            if share + back <= 0.0 {
                return None;
            }
            let place = self.goal(contact, index, time, people, props)?;
            let place = self.short(contact, index, &people[index], place);
            let place = self.raft(index, time).map_or(place, |raft| raft.into(place));
            Some(Touch { place, share, back, fist: contact.blow })
        })
    }

    /// Where a hand has to be, so that what it holds lands on the place.
    fn short(&self, contact: &Contact<'_>, index: usize, person: &Figure, place: Vec3) -> Vec3 {
        let held = self.keeps.iter().find(|keep| {
            keep.person == index
                && keep.hand == contact.hand
                && keep.grip == Grip::Point
                && (keep.start..keep.end).contains(&contact.start)
        });
        let prop =
            held.filter(|_| contact.blow).and_then(|keep| self.scene.props.iter().find(|prop| prop.id == keep.prop));
        prop.map_or(place, |prop| {
            let shoulder = person.marks.shoulders - Vec3::Z * (0.03 * person.trunk);
            place - (place - shoulder).normalize_or(Vec3::Y) * (prop.size[2] * 0.8)
        })
    }

    fn goal(&self, contact: &Contact<'_>, index: usize, time: f32, people: &[Figure], props: &[Solid]) -> Option<Vec3> {
        let me = &people[index];
        let side = if contact.hand == Hand::Right { 1.0 } else { -1.0 };
        let shoulder = me.marks.shoulders + right_of(me.facing) * (side * 0.106 * me.trunk);
        match contact.goal {
            Goal::Body(name, spot) => {
                if let Some(who) = people.iter().position(|person| person.id == name) {
                    // A blow goes to where it lands. The hand does not follow somebody who falls.
                    let landed = contact.blow && time > contact.start;
                    let hit = landed.then(|| self.figure(who, contact.start, [None; 2]));
                    return Some(on_body(hit.as_ref().unwrap_or(&people[who]), spot, shoulder));
                }
                let prop = props.iter().find(|prop| prop.id == name)?;
                // A wall is touched at the height of the chest, not at that of the shoulder.
                Some(prop.nearest(shoulder - Vec3::Z * (0.12 * me.trunk)))
            }
            Goal::Handle(name, hinge) => {
                let prop = props.iter().find(|prop| prop.id == name)?;
                let edge = if hinge == Hand::Left { 0.42 } else { -0.42 };
                let front = if prop.local(shoulder).y >= 0.0 { 0.5 } else { -0.5 };
                let place = prop.centre + prop.axes[0] * (edge * prop.size.x) + prop.axes[1] * (front * prop.size.y);
                let base = prop.centre.z - prop.size.z / 2.0;
                Some(place.with_z((0.58 * me.height).clamp(base, base + prop.size.z)))
            }
            Goal::Between(name) => {
                let other = people.iter().find(|person| person.id == name)?;
                // From where they stand, because their chests move when they lean to each other.
                let high = [index, self.scene.cast.iter().position(|person| person.id == name)?].map(|who| {
                    let person = &self.scene.cast[who];
                    let posture = posture(person, contact.start);
                    let low = posture.sit.max(posture.kneel).max(posture.crouch);
                    trunk(person) * 0.24_f32.mul_add(-low, 0.64)
                });
                Some(me.place.midpoint(other.place) + Vec3::Z * high[0].min(high[1]))
            }
            Goal::Lying(name) => {
                let prop = self.scene.props.iter().find(|prop| prop.id == name)?;
                // What hangs on somebody is drawn from there.
                let solid = if prop.on.is_some() {
                    self.unheld(prop, contact.start.min(time), people)
                } else {
                    self.lying(prop, contact.start.min(time))
                };
                Some(solid.centre + Vec3::Z * solid.size.z.mul_add(0.5, 0.02))
            }
        }
    }

    /// What somebody who looks at this name looks at.
    fn eyes(&self, name: &str, time: f32) -> Option<Vec3> {
        if let Some(person) = self.scene.cast.iter().find(|person| person.id == name) {
            let posture = posture(person, time);
            let low = posture.sit.max(posture.kneel).mul_add(0.3, posture.lie * 0.85);
            let index = self.scene.cast.iter().position(|one| one.id == name)?;
            let eyes = self.tracks[index].place(time).extend(person.height * (0.93 - low));
            return Some(self.raft(index, time).map_or(eyes, |raft| raft.out(eyes)));
        }
        let prop = self.scene.props.iter().find(|prop| prop.id == name)?;
        if let Some(on) = &prop.on {
            // What somebody wears is where they are.
            let person = self.scene.cast.iter().any(|person| person.id == *on);
            return if person { self.eyes(on, time) } else { Some(self.solid(prop, time, &[]).centre) };
        }
        let before = self.keeps.iter().filter(|keep| keep.prop == name && keep.start <= time);
        let Some(keep) = before.max_by(|a, b| a.start.total_cmp(&b.start)) else {
            return Some(self.lying(prop, time).centre);
        };
        // Where the hand is depends on this answer, so the answer is where the person is. A thing
        // that was dropped lies at their feet.
        let holder = self.tracks[keep.person].place(time.min(keep.end));
        let high = if time < keep.end { self.scene.cast[keep.person].height * 0.55 } else { prop.size[2] / 2.0 };
        Some(holder.extend(high))
    }
}
