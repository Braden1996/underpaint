//! Every moment of a shot that could be a key frame, and what a picture of it would say.

use std::collections::BTreeSet;

use underpaint_camera::View;
use underpaint_facts::{camera, seen};
use underpaint_motion::Stage;
use underpaint_pack::{deeds, named};
use underpaint_schema::{Action, Performer, Scene, Shot};

use crate::keys::Kind;

/// Seconds beside a cut without a key: a model plays what happens there on both sides of it.
const CLEAR: f32 = 0.25;
/// The share of a line after which the mouth is open and the face has turned.
const SPOKEN: f32 = 0.35;
/// Seconds that somebody has to walk before the picture is another one.
const WALK: f32 = 1.0;
/// Metres that the camera has to travel before the picture is another one.
const FAR: f32 = 1.0;

/// A moment that could be a key.
pub(crate) struct Chance {
    pub time: f32,
    pub kind: Kind,
    pub why: String,
    /// What a picture says here and a grey film cannot.
    pub fixes: String,
    /// How well the people and things that it is about can be seen, from 0 to 1.
    pub clear: f32,
}

/// Every chance of one shot.
pub(crate) fn chances(stage: &Stage<'_>, shot: &Shot) -> Vec<Chance> {
    let look = Look::new(stage, shot);
    let told = deeds(stage, shot);
    let mut all = vec![opening(&look)];
    for (person, action) in acts(stage.scene()) {
        let Some(moment) = moment(stage.scene(), person, action) else { continue };
        let last = shot.from + shot.seconds;
        if !(shot.from..last).contains(&moment.time) {
            continue;
        }
        // What nobody sees has no words, and needs no picture.
        let start = action.time().0;
        let deed = told.iter().filter(|deed| (deed.start - start).abs() < 0.01 && same(&deed.who, &person.id));
        let Some(deed) = deed.max_by_key(|deed| deed.does.len()) else { continue };
        all.push(look.best(moment, format!("{} {}", deed.who, deed.does)));
    }
    all.extend(rest(&look));
    all
}

/// What an action is as a picture, before anybody looks for its best frame.
struct Moment<'a> {
    time: f32,
    kind: Kind,
    /// The people and things that have to be seen.
    about: Vec<&'a str>,
    fixes: String,
    /// Seconds before and after, in which the picture still says the same.
    room: [f32; 2],
}

fn moment<'a>(scene: &Scene, person: &'a Performer, action: &'a Action) -> Option<Moment<'a>> {
    let (start, end) = action.time();
    let who = person.id.as_str();
    Some(match action {
        Action::Give { prop, to, .. } => Moment {
            time: start,
            kind: Kind::Contact,
            about: vec![prop, who, to],
            fixes: format!("Both hands on the {}", plain(prop)),
            room: [0.05, 0.15],
        },
        Action::Strike { at, .. } => Moment {
            time: start,
            kind: Kind::Contact,
            about: vec![who, at],
            fixes: "Where the blow lands".to_owned(),
            room: [0.0, 0.05],
        },
        Action::Change { prop, .. } => Moment {
            time: end,
            kind: Kind::Change,
            about: vec![prop, who],
            fixes: format!("What the {} looks like from here on", plain(prop)),
            room: [0.0, 0.5],
        },
        Action::Open { prop, .. } => Moment {
            time: end,
            kind: Kind::Change,
            about: vec![prop],
            fixes: format!("The open {}", plain(prop)),
            room: [0.1, 0.4],
        },
        Action::Reach { at, .. } => Moment {
            time: end,
            kind: Kind::Contact,
            about: vec![who, at],
            fixes: format!("The hand on the {}", plain(at)),
            room: [0.1, 0.3],
        },
        Action::Say { .. } => Moment {
            time: (end - start).mul_add(SPOKEN, start),
            kind: if answers(scene, who, start) { Kind::Answer } else { Kind::Line },
            about: vec![who],
            fixes: "The face as the line lands".to_owned(),
            room: [0.2, 0.4],
        },
        Action::Act { .. } => Moment {
            time: start.midpoint(end),
            kind: Kind::Act,
            about: vec![who],
            fixes: "The body and the face, which the guide leaves out".to_owned(),
            room: [0.3, 0.3],
        },
        Action::Pose { .. } => Moment {
            time: start + 0.6,
            kind: Kind::Act,
            about: vec![who],
            fixes: "The pose, which the guide leaves out".to_owned(),
            room: [0.1, 0.5],
        },
        Action::Stunt { .. } => Moment {
            time: start.midpoint(end),
            kind: Kind::Act,
            about: vec![who],
            fixes: "What the body does, which the guide shows only as a low solid".to_owned(),
            room: [0.2, 0.2],
        },
        Action::Walk { .. } if end - start >= WALK => Moment {
            time: end,
            kind: Kind::Arrival,
            about: vec![who],
            fixes: "Where everybody stands after the walk".to_owned(),
            room: [0.0, 0.5],
        },
        Action::Walk { .. } | Action::Look { .. } | Action::Turn { .. } | Action::Hold { .. } => return None,
    })
}

/// Whether the line before this one is somebody else's.
fn answers(scene: &Scene, who: &str, start: f32) -> bool {
    let lines =
        acts(scene).filter(|(_, action)| matches!(action, Action::Say { .. }) && action.time().0 < start - 0.01);
    lines.max_by(|a, b| a.1.time().0.total_cmp(&b.1.time().0)).is_some_and(|(person, _)| person.id != who)
}

fn opening(look: &Look<'_>) -> Chance {
    let shot = look.shot;
    let names: Vec<String> = seen(look.stage, shot, look.inside(shot.from))
        .into_iter()
        .filter(|one| one.person)
        .map(|one| one.name)
        .collect();
    let about = names.iter().map(String::as_str).collect();
    let moment = Moment {
        time: shot.from,
        kind: Kind::Opening,
        about,
        fixes: "The room, the light and the clothes from this camera".to_owned(),
        room: [0.0, 0.7],
    };
    let called: Vec<String> = names.iter().map(|id| named(id)).collect();
    let why = match called.as_slice() {
        [] => "The shot opens".to_owned(),
        [one] => format!("Opens on {one}"),
        [first @ .., last] => format!("Opens on {} and {last}", first.join(", ")),
    };
    look.best(moment, why)
}

/// Where a camera that travels comes to rest.
fn rest(look: &Look<'_>) -> Option<Chance> {
    let shot = look.shot;
    let last = look.inside(shot.from + shot.seconds);
    let eye = |time: f32| camera(look.stage, shot, time).map(|view: View| view.eye);
    let far = eye(shot.from)?.distance(eye(last)?);
    let names: Vec<String> =
        seen(look.stage, shot, last).into_iter().filter(|one| one.person).map(|one| one.name).collect();
    (far >= FAR).then(|| {
        let moment = Moment {
            time: last,
            kind: Kind::Arrival,
            about: names.iter().map(String::as_str).collect(),
            fixes: "What the picture holds at the end of the move".to_owned(),
            room: [0.3, 0.0],
        };
        look.best(moment, "The camera comes to rest".to_owned())
    })
}

/// One shot, and what can be seen in it.
struct Look<'a> {
    stage: &'a Stage<'a>,
    shot: &'a Shot,
}

impl<'a> Look<'a> {
    const fn new(stage: &'a Stage<'a>, shot: &'a Shot) -> Self {
        Self { stage, shot }
    }

    /// The nearest time that is not beside a cut.
    fn inside(&self, time: f32) -> f32 {
        let edge = CLEAR.min(self.shot.seconds * 0.15);
        time.clamp(self.shot.from + edge, self.shot.from + self.shot.seconds - edge)
    }

    /// Near the moment there is often a frame in which a face is not covered and a hand not cut off. It says the same,
    /// and a model copies it better.
    fn best(&self, moment: Moment<'_>, why: String) -> Chance {
        let [before, after] = moment.room;
        let steps = [0.0, 0.25, 0.5, 0.75, 1.0_f32];
        let times: BTreeSet<u32> = steps
            .iter()
            .map(|step| milli(self.inside((before + after).mul_add(*step, moment.time - before))))
            .collect();
        let (mut time, mut clear) = (self.inside(moment.time), 0.0_f32);
        let mut top = f32::MIN;
        for at in times {
            #[expect(
                clippy::cast_precision_loss,
                reason = "a film is far shorter than the hours that lose a millisecond"
            )]
            let at = at as f32 / 1000.0;
            let seen = self.clear(&moment.about, at);
            // Between two frames that are as clear, the one nearer to the moment.
            let worth = (at - moment.time).abs().mul_add(-0.2, seen);
            if worth > top {
                (top, time, clear) = (worth, at, seen);
            }
        }
        Chance { time, kind: moment.kind, why, fixes: moment.fixes, clear }
    }

    fn clear(&self, about: &[&str], time: f32) -> f32 {
        if about.is_empty() {
            return 0.5;
        }
        let all = seen(self.stage, self.shot, time);
        let each = about.iter().map(|name| {
            all.iter().find(|one| one.name == *name).map_or(0.0, |one| {
                if one.person { one.shown.midpoint(one.face.unwrap_or(0.0)) } else { (one.shown * 1.5).min(1.0) }
            })
        });
        each.sum::<f32>() / f32::from(u16::try_from(about.len()).unwrap_or(u16::MAX))
    }
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a time is never below 0 and never long")]
fn milli(time: f32) -> u32 {
    (time * 1000.0).round() as u32
}

/// Whether a name in a sentence is that of a person in the scene.
fn same(named: &str, id: &str) -> bool {
    named.to_lowercase() == plain(id)
}

fn plain(id: &str) -> String {
    id.replace('-', " ").to_lowercase()
}

fn acts(scene: &Scene) -> impl Iterator<Item = (&Performer, &Action)> {
    scene.cast.iter().flat_map(|person| person.actions.iter().map(move |action| (person, action)))
}
