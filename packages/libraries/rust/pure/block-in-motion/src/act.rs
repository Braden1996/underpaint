//! What a person does with the body and the hands at one moment, before the body is worked out.

use block_in_schema::{Action, Front, Grip, Hand, Pace, Performer, Pose, Spot};
use glam::Vec3;

use crate::time::smooth;

/// Seconds in which a hand gets to a place, or comes back from it.
const REACH: f32 = 0.6;
/// Seconds in which a body changes its pose.
const SETTLE: f32 = 0.9;
/// Seconds in which a body drops until its arms hold it, and in which it comes up over an edge.
const DROP: f32 = 0.48;
pub(crate) const CLIMB: f32 = 1.5;

/// How far a body is in each pose, from 0 to 1.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Posture {
    pub bow: f32,
    pub crouch: f32,
    pub kneel: f32,
    pub sit: f32,
    /// How far the legs are on both sides of what they sit on.
    pub ride: f32,
    pub lie: f32,
    pub prone: f32,
    /// How far the feet have turned with the hips for a change to or from prone.
    pub brace: f32,
    /// How far a walk has taken back the forefoot as the actor stands.
    pub step: f32,
    /// How far down somebody is who hangs, and how far out from the edge.
    pub hang: f32,
    pub over: f32,
    /// How open the mouth is.
    pub jaw: f32,
    /// How much of a gesture they make with what they say, and the stress in the head.
    pub gesture: f32,
    pub stress: f32,
}

impl Posture {
    /// The feet come underneath the hips and the knees point forward before the torso is upright.
    pub(crate) fn legs_back(&self) -> f32 {
        smooth((self.prone - 0.2) / 0.8)
    }
}

/// Where one hand goes, and how completely it is there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Touch {
    pub place: Vec3,
    pub share: f32,
    /// How far the arm is drawn back for a blow.
    pub back: f32,
    /// Whether it is a blow.
    pub fist: bool,
    /// Whether the hand closes round what it gets to.
    pub shut: bool,
    /// How far the weight of the body hangs on it.
    pub holds: f32,
}

/// What a hand goes to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Goal<'a> {
    Body(&'a str, Spot),
    /// The edge of a prop that does not turn, and so the one opposite is held.
    Handle(&'a str, Hand),
    /// The place where two people hand something over.
    Between(&'a str),
    /// A prop that is about to be picked up.
    Lying(&'a str),
    /// The top edge that they hang from.
    Edge(&'a str),
}

/// One contact of one hand, from the scene.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Contact<'a> {
    pub goal: Goal<'a>,
    pub hand: Hand,
    /// A one-sided grip keeps the wrist it caught, even as the other wrist passes closer.
    pub wrist: Option<Hand>,
    pub start: f32,
    pub end: f32,
    pub blow: bool,
}

/// Whose hand has a prop, and when.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Keep<'a> {
    pub prop: &'a str,
    pub person: usize,
    pub hand: Hand,
    pub grip: Grip,
    /// Where its front points when this hand gets it.
    pub front: Front,
    pub start: f32,
    pub end: f32,
}

/// Every time that a hand keeps a prop. A gift ends one and starts the next.
pub(crate) fn keeps(cast: &[Performer]) -> Vec<Keep<'_>> {
    let mut keeps = Vec::new();
    for (index, person) in cast.iter().enumerate() {
        for action in &person.actions {
            if let Action::Hold { prop, hand, grip, front, start, end, .. } = action {
                keeps.push(Keep {
                    prop,
                    person: index,
                    hand: *hand,
                    grip: *grip,
                    front: *front,
                    start: *start,
                    end: *end,
                });
            }
        }
    }
    let gifts = cast.iter().enumerate().flat_map(|(giver, person)| {
        person.actions.iter().filter_map(move |action| {
            let Action::Give { prop, to, hand, start, .. } = action else { return None };
            Some((giver, prop, to, *hand, *start))
        })
    });
    let mut gifts: Vec<_> = gifts.collect();
    gifts.sort_by(|a, b| a.4.total_cmp(&b.4));
    for (giver, prop, to, hand, start) in gifts {
        let Some(taker) = cast.iter().position(|person| person.id == *to) else { continue };
        let held = keeps
            .iter_mut()
            .find(|keep| keep.prop == prop && keep.person == giver && keep.start <= start && start <= keep.end);
        let Some(held) = held else { continue };
        let end = std::mem::replace(&mut held.end, start);
        let grip = held.grip;
        // The two face each other, so what one sees is turned away from the other.
        let front = held.front_at(cast, start).turned();
        keeps.push(Keep { prop, person: taker, hand, grip, front, start, end });
    }
    keeps
}

/// Every time that one person's hand has to be somewhere.
pub(crate) fn contacts<'a>(cast: &'a [Performer], index: usize, keeps: &[Keep<'a>]) -> Vec<Contact<'a>> {
    let mut found = Vec::new();
    let gave = |prop: &str, start: f32| {
        keeps.iter().find(|keep| keep.prop == prop && keep.person == index && keep.end.total_cmp(&start).is_eq())
    };
    for action in &cast[index].actions {
        let (goal, hand, start, end, blow) = match action {
            Action::Reach { at, spot, hand, start, end, .. } => (Goal::Body(at, *spot), *hand, *start, *end, false),
            Action::Strike { at, spot, hand, start, .. } => (Goal::Body(at, *spot), *hand, *start, start + 0.08, true),
            Action::Open { prop, hand, hinge, start, end, .. } => {
                (Goal::Handle(prop, *hinge), *hand, *start, 0.6_f32.mul_add(end - start, *start), false)
            }
            Action::Give { prop, to, start, .. } => {
                let hand = gave(prop, *start).map_or(Hand::Right, |keep| keep.hand);
                (Goal::Between(to), hand, *start, *start, false)
            }
            Action::Hold { prop, hand, start, .. } if *start > 0.0 => (Goal::Lying(prop), *hand, *start, *start, false),
            Action::Pose { pose: Pose::Hang, on: Some(on), start, end, .. } => {
                let edge =
                    |hand| Contact { goal: Goal::Edge(on), hand, wrist: None, start: *start, end: *end, blow: false };
                found.extend([Hand::Left, Hand::Right].map(edge));
                continue;
            }
            Action::Hold { .. }
            | Action::Walk { .. }
            | Action::Stunt { .. }
            | Action::Look { .. }
            | Action::Turn { .. }
            | Action::Pose { .. }
            | Action::Say { .. }
            | Action::Change { .. }
            | Action::Act { .. } => continue,
        };
        found.push(Contact { goal, hand, wrist: None, start, end, blow });
    }
    for (giver, person) in cast.iter().enumerate().filter(|(giver, _)| *giver != index) {
        for action in &person.actions {
            if let Action::Give { prop, to, hand, start, .. } = action
                && *to == cast[index].id
                && keeps.iter().any(|keep| keep.prop == prop && keep.person == index)
            {
                let goal = Goal::Between(&cast[giver].id);
                found.push(Contact { goal, hand: *hand, wrist: None, start: *start, end: *start, blow: false });
            }
        }
    }
    found
}

impl Contact<'_> {
    /// How completely the hand is there, and how far it is drawn back.
    pub(crate) fn share(&self, time: f32) -> (f32, f32) {
        if self.blow {
            let back = smooth((time - self.start + 0.6) / 0.35);
            let hit = smooth((time - self.start + 0.17) / 0.17);
            let home = 1.0 - smooth((time - self.end - 0.12) / 0.45);
            return (hit * home, back * (1.0 - hit));
        }
        if let Goal::Edge(_) = self.goal {
            // The hands catch the edge while the body falls past it, and push down on it while the body comes up.
            let caught = smooth((time - self.start - 0.08) / 0.3);
            return (caught * (1.0 - smooth((time - self.end - 0.5) / 0.5)), 0.0);
        }
        (smooth((time - self.start + REACH) / REACH) * (1.0 - smooth((time - self.end) / REACH)), 0.0)
    }
}

pub(crate) fn posture(person: &Performer, time: f32) -> Posture {
    let mut posture = Posture::default();
    for action in &person.actions {
        if let Action::Pose { pose, start, end, .. } = action {
            let share = smooth((time - start) / SETTLE) * (1.0 - smooth((time - end) / SETTLE));
            let held = match pose {
                Pose::Bow => &mut posture.bow,
                Pose::Crouch => &mut posture.crouch,
                Pose::Kneel => &mut posture.kneel,
                Pose::Sit | Pose::Ride => &mut posture.sit,
                Pose::Lie => &mut posture.lie,
                Pose::Hang => {
                    let (since, after) = (time - start, time - end);
                    // Down as a body falls, and up before it goes in over the edge.
                    let fallen = (since / DROP).clamp(0.0, 1.0);
                    posture.hang = posture.hang.max(fallen * fallen * (1.0 - smooth(after / (0.75 * CLIMB))));
                    posture.over = posture.over.max(smooth(since / 0.25) * (1.0 - smooth((after / CLIMB - 0.3) / 0.7)));
                    continue;
                }
                Pose::Prone => &mut posture.prone,
            };
            *held = held.max(share);
            if *pose == Pose::Prone {
                // Down and up again over the knees, and not like a plank.
                posture.crouch = posture.crouch.max(3.6 * share * (1.0 - share));
                // Turn the feet before lying flat. Keep the brace through the rise,
                // then ease back to the recorded step.
                let down = smooth((time - start) / (0.5 * SETTLE));
                let up = smooth((time - end - SETTLE) / (0.5 * SETTLE));
                posture.brace = posture.brace.max(down * (1.0 - up));
            }
            if *pose == Pose::Ride {
                posture.ride = posture.ride.max(share);
            }
        }
        if let Action::Walk { pace: Pace::Sprint, start, end, .. } = action {
            // Far forward while they get up to speed, and a little for as long as they go flat out.
            let goes = smooth((time - start + 0.15) / 0.3) * (1.0 - smooth((time - end) / 0.4));
            posture.bow = posture.bow.max(goes * 0.22_f32.mul_add(1.0 - smooth((time - start - 0.4) / 0.8), 0.14));
        }
        if let Action::Say { start, end, .. } = action
            && (*start..*end).contains(&time)
        {
            // Four or five syllables a second, none like the one before.
            let voice = libm::sinf(time * 27.0) * 0.6 + libm::sinf(time.mul_add(17.3, 1.1)) * 0.4;
            posture.jaw = voice.mul_add(0.5, 0.5) * smooth((time - start) / 0.1) * smooth((end - time) / 0.1);
            let (since, whole) = (time - start, end - start);
            // The hand comes up with the first stressed word and goes down with the last one.
            posture.gesture = smooth((since - 0.1) / 0.5) * smooth((whole - since) / 0.6);
            let beat = libm::sinf(since * 7.4) * 0.7 + libm::sinf(since.mul_add(4.3, 0.8)) * 0.5;
            posture.stress = beat * smooth(since / 0.2) * smooth((whole - since) / 0.2);
        }
    }
    // Let the shoulders clear the lip before rolling onto the chest, even if
    // the author starts the prone pose at the exact end of the hang.
    posture.prone = posture.prone.min(1.0 - posture.hang);
    posture.brace *= 1.0 - posture.over;
    posture
}

/// How hard somebody has just been hit, from 0 to 1.
pub(crate) fn jolt(cast: &[Performer], name: &str, time: f32) -> f32 {
    let blows = cast.iter().flat_map(|person| &person.actions).filter_map(|action| {
        let Action::Strike { at, start, .. } = action else { return None };
        (at == name).then_some(time - start)
    });
    blows.map(|since| smooth(since / 0.12) * (1.0 - smooth((since - 0.15) / 0.7))).fold(0.0, f32::max)
}
