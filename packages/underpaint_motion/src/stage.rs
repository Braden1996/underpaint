//! The scene as something that can be asked where everything is.

use glam::{Vec2, Vec3};
use underpaint_schema::{Action, Grip, Hand, Pose, Prop, Scene, Shape, Shot, Spot};

use crate::act::{Contact, Goal, Keep, Touch, contacts, jolt, keeps, posture};
use crate::body::{self, Cue, Figure};
use crate::joint::{forward, right_of};
use crate::time::smooth;
use crate::track::Track;

/// A prop at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Solid {
    pub id: String,
    pub centre: Vec3,
    pub size: Vec3,
    pub shape: Shape,
    /// The bearing its depth points along.
    pub facing: f32,
    /// The ways that its width, its depth and its height point. Each has a length of one.
    pub axes: [Vec3; 3],
    /// Whether it is taken away for the shot. It is not seen, but it throws its shadow.
    pub away: bool,
}

impl Solid {
    /// A place as seen from its middle: across, along and up.
    pub fn local(&self, place: Vec3) -> Vec3 {
        let away = place - self.centre;
        Vec3::from(self.axes.map(|axis| away.dot(axis)))
    }

    /// The place on its surface that is nearest to another place.
    fn nearest(&self, place: Vec3) -> Vec3 {
        let half = self.size / 2.0;
        let local = self.local(place).clamp(-half, half);
        self.centre + self.axes[0] * local.x + self.axes[1] * local.y + self.axes[2] * local.z
    }

    fn turned(mut self, facing: f32) -> Self {
        self.facing = facing;
        self.axes = [right_of(facing), forward(facing), Vec3::Z];
        self
    }
}

/// Everything on the stage at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Moment {
    pub people: Vec<Figure>,
    pub props: Vec<Solid>,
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
    scene: &'a Scene,
    tracks: Vec<Track>,
    keeps: Vec<Keep<'a>>,
    contacts: Vec<Vec<Contact<'a>>>,
}

impl<'a> Stage<'a> {
    pub fn new(scene: &'a Scene) -> Self {
        let keeps = keeps(&scene.cast);
        let contacts = (0..scene.cast.len()).map(|index| contacts(&scene.cast, index, &keeps)).collect();
        Self { scene, tracks: scene.cast.iter().map(Track::new).collect(), keeps, contacts }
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
        // Hands go to other people, so everybody first stands as if nobody reached for anything.
        let mut people: Vec<Figure> = (0..self.tracks.len()).map(|index| self.figure(index, time, [None; 2])).collect();
        let reaching = |contact: &Contact<'_>| contact.share(time) != (0.0, 0.0);
        if self.contacts.iter().flatten().any(reaching) {
            let props = self.solids(time, &people);
            let touches: Vec<[Option<Touch>; 2]> =
                (0..people.len()).map(|index| self.touches(index, time, &people, &props)).collect();
            for (index, touches) in touches.into_iter().enumerate() {
                if touches != [None; 2] {
                    people[index] = self.figure(index, time, touches);
                }
            }
        }
        let props = self.solids(time, &people);
        Moment { people, props }
    }

    /// Everything on the stage as one shot films it.
    pub fn filmed(&self, shot: &Shot, time: f32) -> Moment {
        let mut moment = self.at(time);
        for prop in &mut moment.props {
            prop.away = shot.without.contains(&prop.id);
        }
        moment
    }

    /// Where a person stands on the ground, without working out the body.
    pub fn place(&self, name: &str, time: f32) -> Option<Vec2> {
        let index = self.scene.cast.iter().position(|person| person.id == name)?;
        self.tracks.get(index).map(|track| track.place(time))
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
                let Some(place) = self.goal(contact, index, contact.start, &moment.people, &moment.props) else { continue };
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

    fn figure(&self, index: usize, time: f32, touches: [Option<Touch>; 2]) -> Figure {
        let person = &self.scene.cast[index];
        let track = &self.tracks[index];
        let hit = jolt(&self.scene.cast, &person.id, time);
        let cue = Cue {
            look: track.gaze(time).and_then(|(name, since)| Some((self.eyes(name, time)?, since))),
            grips: [Hand::Left, Hand::Right].map(|hand| {
                let kept = self.keeps.iter().find(|keep| {
                    keep.person == index && keep.hand == hand && (keep.start..keep.end).contains(&time)
                });
                kept.map(|keep| keep.grip)
            }),
            touches,
            posture: posture(person, time),
            seat: self.seat(index, time),
            jolt: if hit > 0.0 { self.blow(index, time) * hit } else { Vec3::ZERO },
            index,
        };
        body::pose(person, track, time, &cue)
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
        let (on, back) = person.actions.iter().find_map(|action| match action {
            Action::Pose { pose, on: Some(on), start, end } if (*start..end + 1.0).contains(&time) => {
                Some((on, if *pose == Pose::Lie { 0.47 } else { 0.25 }))
            }
            _ => None,
        })?;
        let prop = self.scene.props.iter().find(|prop| prop.id == *on)?;
        let track = &self.tracks[index];
        let behind = track.place(time).extend(0.0) - forward(track.heading(time)) * (back * person.height);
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
            Some(Touch { place: self.short(contact, index, &people[index], place), share, back, fist: contact.blow })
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
        let prop = held.filter(|_| contact.blow).and_then(|keep| self.scene.props.iter().find(|prop| prop.id == keep.prop));
        prop.map_or(place, |prop| {
            let shoulder = person.marks.shoulders - Vec3::Z * (0.03 * person.height);
            place - (place - shoulder).normalize_or(Vec3::Y) * (prop.size[2] * 0.8)
        })
    }

    fn goal(&self, contact: &Contact<'_>, index: usize, time: f32, people: &[Figure], props: &[Solid]) -> Option<Vec3> {
        let me = &people[index];
        let side = if contact.hand == Hand::Right { 1.0 } else { -1.0 };
        let shoulder = me.marks.shoulders + right_of(me.facing) * (side * 0.106 * me.height);
        match contact.goal {
            Goal::Body(name, spot) => {
                if let Some(other) = people.iter().find(|person| person.id == name) {
                    return Some(on_body(other, spot, shoulder));
                }
                let prop = props.iter().find(|prop| prop.id == name)?;
                // A wall is touched at the height of the chest, not at that of the shoulder.
                Some(prop.nearest(shoulder - Vec3::Z * (0.12 * me.height)))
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
                    person.height * 0.24_f32.mul_add(-low, 0.64)
                });
                Some(me.place.midpoint(other.place).with_z(high[0].min(high[1])))
            }
            Goal::Lying(name) => {
                let prop = self.scene.props.iter().find(|prop| prop.id == name)?;
                let solid = self.lying(prop, contact.start.min(time));
                Some(solid.centre + Vec3::Z * solid.size.z.mul_add(0.5, 0.02))
            }
        }
    }

    /// What somebody who looks at this name looks at.
    fn eyes(&self, name: &str, time: f32) -> Option<Vec3> {
        if let Some(person) = self.scene.cast.iter().find(|person| person.id == name) {
            let posture = posture(person, time);
            let low = posture.sit.max(posture.kneel).mul_add(0.3, posture.lie * 0.85);
            return self.place(name, time).map(|place| place.extend(person.height * (0.93 - low)));
        }
        let prop = self.scene.props.iter().find(|prop| prop.id == name)?;
        let kept = self.keeps.iter().find(|keep| keep.prop == name && (keep.start..keep.end).contains(&time));
        kept.map_or_else(
            || Some(self.lying(prop, time).centre),
            |keep| Some(self.tracks[keep.person].place(time).extend(self.scene.cast[keep.person].height * 0.55)),
        )
    }

    fn solids(&self, time: f32, people: &[Figure]) -> Vec<Solid> {
        self.scene.props.iter().map(|prop| self.solid(prop, time, people)).collect()
    }

    fn solid(&self, prop: &Prop, time: f32, people: &[Figure]) -> Solid {
        let kept = self.keeps.iter().find(|keep| keep.prop == prop.id && (keep.start..keep.end).contains(&time));
        let Some(keep) = kept else { return self.lying(prop, time) };
        in_hand(prop, keep, &people[keep.person])
    }

    /// A prop that nobody holds: where it was put, where it fell, or how far it has swung open.
    fn lying(&self, prop: &Prop, time: f32) -> Solid {
        let solid = self.swung(prop, time);
        let last = self.keeps.iter().filter(|keep| keep.prop == prop.id && keep.end <= time);
        let Some(keep) = last.max_by(|a, b| a.end.total_cmp(&b.end)) else { return solid };
        let holder = self.figure(keep.person, keep.end - 0.001, [None; 2]);
        let from = in_hand(prop, keep, &holder);
        let since = time - keep.end;
        // It falls on the highest thing below it.
        let below = self.scene.props.iter().filter(|other| other.id != prop.id).map(|other| resting(other));
        let tops = below.filter(|other| {
            let local = other.local(from.centre).abs();
            local.x < other.size.x / 2.0 && local.y < other.size.y / 2.0 && other.centre.z < from.centre.z
        });
        let floor = tops.map(|other| other.size.z.mul_add(0.5, other.centre.z)).fold(0.0, f32::max);
        let high = 4.9_f32.mul_add(-since * since, from.centre.z).max(floor + prop.size[2] / 2.0);
        Solid { centre: from.centre.with_z(high), ..solid.turned(from.facing) }
    }

    fn swung(&self, prop: &Prop, time: f32) -> Solid {
        let mut solid = resting(prop);
        for action in self.scene.cast.iter().flat_map(|person| &person.actions) {
            if let Action::Open { prop: name, hinge, degrees, start, end, .. } = action
                && *name == prop.id
                && time > *start
            {
                let turn = degrees * smooth((time - start) / (end - start).max(0.05));
                let edge = if *hinge == Hand::Left { -0.5 } else { 0.5 } * solid.size.x;
                let pivot = solid.centre + solid.axes[0] * edge;
                let facing = solid.facing + turn;
                solid = solid.turned(facing);
                solid.centre = pivot - solid.axes[0] * edge;
            }
        }
        solid
    }
}

fn resting(prop: &Prop) -> Solid {
    let size = Vec3::from(prop.size);
    let centre = Vec2::from(prop.at).extend(size.z.mul_add(0.5, prop.lift));
    Solid { id: prop.id.clone(), centre, size, shape: prop.shape, facing: 0.0, axes: Vec3::AXES, away: false }.turned(prop.facing)
}

fn in_hand(prop: &Prop, keep: &Keep<'_>, person: &Figure) -> Solid {
    let side = usize::from(keep.hand == Hand::Right);
    let palm = person.hands[side];
    let mut solid = resting(prop).turned(person.facing + prop.facing);
    let long = solid.size.z;
    match keep.grip {
        Grip::Hang => solid.centre = palm - Vec3::Z * long.mul_add(0.5, 0.03),
        Grip::Upright => {
            // A staff stands on the ground. Anything shorter is held near its foot.
            let high = if long > palm.z * 1.15 { long / 2.0 } else { long.mul_add(0.5, palm.z - 0.07_f32.min(long / 4.0)) };
            solid.centre = palm.with_z(high);
        }
        Grip::Point => {
            let up = person.points[side];
            let across = right_of(person.facing).reject_from_normalized(up).normalize_or(Vec3::X);
            solid.axes = [across, up.cross(across), up];
            solid.centre = palm + up * (long / 2.0 - 0.09_f32.min(long / 4.0));
        }
    }
    solid
}

fn on_body(other: &Figure, spot: Spot, from: Vec3) -> Vec3 {
    let tall = other.height;
    let marks = &other.marks;
    let toward = |middle: Vec3, thick: f32| middle + (from - middle).with_z(0.0).normalize_or(Vec3::Y) * (thick * tall);
    match spot {
        Spot::Head => toward(marks.eyes - other.face * (0.05 * tall), 0.055),
        Spot::Chest => toward(marks.chest, 0.085),
        Spot::Waist => toward(marks.waist, 0.07),
        Spot::Shoulder => {
            let across = right_of(other.facing) * (0.1 * tall);
            let [left, right] = [marks.shoulders - across, marks.shoulders + across];
            let near = if left.distance_squared(from) < right.distance_squared(from) { left } else { right };
            near + Vec3::Z * (0.01 * tall)
        }
        Spot::Hand => {
            let [left, right] = other.hands;
            if left.distance_squared(from) < right.distance_squared(from) { left } else { right }
        }
    }
}
