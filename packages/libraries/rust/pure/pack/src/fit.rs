//! The people that a program found in a finished picture, held against where the plan has them.
//!
//! The program sees that somebody is there, and not who it is. So this measures sizes, places and numbers. Whether the right
//! person stands on the left is a question for somebody who looks.

use serde::Serialize;
use underpaint_facts::{Body, Frame, bodies};
use underpaint_motion::Stage;
use underpaint_schema::Shot;

use crate::around::Thing;
use crate::stand::Stood;
use crate::words::{list, named};

/// How sure the program has to be of somebody whom nobody planned. Shadows on a wall came back at up to 0.42.
const SURE: f32 = 0.6;
/// How sure it has to be of somebody who is planned right there. People in the dark came back at 0.57.
const HINT: f32 = 0.35;
/// So many times too large or too small is wrong. In two finished takes of a run people were up to 1.32 times too large, and
/// nobody minded. The still that was sent back had them 1.5 times too large.
const TIMES: f32 = 1.4;
/// The same for somebody who kneels, crouches or lies: there are many ways to do it.
const BENT: f32 = 1.8;
/// A difference below this share of the picture is never wrong.
const LEAST: f32 = 0.08;
/// How far the middle of somebody may be from the plan, as a share of the width and of the height.
const AWAY: [f32; 2] = [0.13, 0.18];
/// Farther than this it is somebody else.
const LOST: f32 = 0.45;
/// Whoever is smaller than this share of the height is background.
const SMALL: f32 = 0.15;
/// Somebody who is hidden more than this is not judged.
const HIDDEN: f32 = 0.4;
/// Two finds that share this much are one person.
const SAME: f32 = 0.5;
/// A find that lies this far inside another is a part of it, and a person behind another may not be found.
const INSIDE: f32 = 0.7;

/// Somebody that the program found.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Found {
    pub frame: Frame,
    /// How sure the program is, from 0 to 1.
    pub sure: f32,
}

/// One person of the plan, and who was found in their place.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pair {
    pub who: String,
    pub planned: Frame,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<Frame>,
}

/// One thing that is not as planned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Wrong {
    /// "size", "place", "missing", "extra", "shape" or "camera".
    pub kind: &'static str,
    /// Who it is about.
    pub who: Vec<String>,
    pub message: String,
    pub fix: String,
}

/// One picture beside its plan.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Judged {
    pub people: Vec<Pair>,
    /// Found people that the plan does not have.
    pub extra: Vec<Frame>,
    /// Who could not be judged, because they are small, hidden, or behind somebody.
    pub unsure: Vec<String>,
    /// What the plan has besides people, and where. No program looks for it here.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub things: Vec<Thing>,
    /// Where the room is, beside where the plan has it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room: Option<Stood>,
    pub wrong: Vec<Wrong>,
}

/// Leaves out what the program only guesses, and all but the surest of several finds of one person.
pub fn found(mut all: Vec<Found>) -> Vec<Found> {
    all.retain(|one| one.sure >= HINT);
    all.sort_by(|a, b| b.sure.total_cmp(&a.sure));
    let mut kept: Vec<Found> = Vec::new();
    for one in all {
        let same = |other: &Found| {
            let both = one.frame.shared(&other.frame).area();
            both / (one.frame.area() + other.frame.area() - both).max(1e-6) > SAME
        };
        if !kept.iter().any(same) {
            kept.push(one);
        }
    }
    kept
}

impl Judged {
    /// Holds what was found against the plan at any of these seconds of the scene, and keeps the one that it fits best. A
    /// film may be a few frames late and still be right.
    pub fn best(stage: &Stage<'_>, shot: &Shot, times: &[f32], found: &[Found]) -> Self {
        let all = times.iter().map(|time| judge(&bodies(stage, shot, *time), found));
        let best = all.min_by(|a, b| a.wrong.len().cmp(&b.wrong.len()).then(a.apart().total_cmp(&b.apart())));
        best.unwrap_or_default()
    }

    /// How far everybody is from the plan, together.
    fn apart(&self) -> f32 {
        self.people.iter().filter_map(|pair| Some(cost(&pair.planned, &pair.found?))).sum()
    }
}

/// How badly two rectangles fit: the way between them and the difference in height.
fn cost(planned: &Frame, found: &Frame) -> f32 {
    let ([x, y], [other_x, other_y]) = (planned.middle(), found.middle());
    (x - other_x).abs() + 0.5 * (y - other_y).abs() + 0.5 * (planned.tall() - found.tall()).abs()
}

fn judge(planned: &[Body], found: &[Found]) -> Judged {
    let bodies: Vec<&Body> = planned.iter().filter(|body| body.person).collect();
    let people = bodies.iter().map(|body| Pair { who: body.name.clone(), planned: body.frame, found: None });
    let mut people: Vec<Pair> = people.collect();
    let mut left: Vec<Found> = found.to_vec();
    // The two that fit best belong together, then the next two. A mere hint counts only where somebody is planned.
    for (least, lost) in [(SURE, LOST), (HINT, AWAY[0])] {
        while let Some((who, at)) = nearest(&people, &left, least, lost) {
            people[who].found = Some(left.swap_remove(at).frame);
        }
    }
    left.retain(|one| one.sure >= SURE);
    let mut judged = Judged { people, ..Judged::default() };
    missing(&mut judged, &bodies);
    let things: Vec<Frame> = planned.iter().filter(|body| !body.person).map(|body| body.frame).collect();
    extra(&mut judged, left, &things);
    let sure = judged.people.iter().zip(&bodies).filter(|(pair, _)| !judged.unsure.contains(&pair.who));
    let (sized, placed) = (sizes(sure.clone()), places(sure.map(|(pair, _)| pair)));
    judged.wrong.extend(sized);
    judged.wrong.extend(placed);
    judged
}

/// The planned person and the find that fit each other best, of those that are still alone.
fn nearest(people: &[Pair], left: &[Found], least: f32, lost: f32) -> Option<(usize, usize)> {
    let open = people.iter().enumerate().filter(|(_, pair)| pair.found.is_none());
    let pairs = open.flat_map(|(who, pair)| {
        let near = move |one: &Found| (pair.planned.middle()[0] - one.frame.middle()[0]).abs() < lost;
        let left = left.iter().enumerate().filter(move |(_, one)| one.sure >= least && near(one));
        left.map(move |(at, one)| (who, at, cost(&pair.planned, &one.frame)))
    });
    pairs.min_by(|a, b| a.2.total_cmp(&b.2)).map(|(who, at, _)| (who, at))
}

fn missing(judged: &mut Judged, bodies: &[&Body]) {
    for (pair, body) in judged.people.iter().zip(bodies) {
        let others = judged.people.iter().filter(|other| other.who != pair.who);
        // Two who are close together, or one behind the other, often come back as one.
        let mut one = others.flat_map(|other| [Some(other.planned), other.found]).flatten();
        let behind = pair.found.is_none() && one.any(|other| pair.planned.within(&other) > INSIDE);
        if pair.planned.tall() < SMALL || body.shown < HIDDEN || behind {
            judged.unsure.push(pair.who.clone());
        } else if pair.found.is_none() {
            judged.wrong.push(Wrong {
                kind: "missing",
                who: vec![pair.who.clone()],
                message: format!(
                    "nobody was found where {} should be, {}, {} of the height",
                    named(&pair.who),
                    side(&pair.planned),
                    percent(pair.planned.tall())
                ),
                fix: format!(
                    "Look at the picture first: somebody in the dark or in a strange pose can be missed. If {} is not there, make it again \
                     and begin the words with who is in it",
                    named(&pair.who)
                ),
            });
        }
    }
}

fn extra(judged: &mut Judged, left: Vec<Found>, things: &[Frame]) {
    for Found { frame, .. } in left {
        let known = judged.people.iter().filter_map(|pair| pair.found).any(|other| frame.within(&other) > INSIDE);
        let thing = things.iter().any(|thing| frame.within(thing) > 0.3 || thing.within(&frame) > 0.3);
        if frame.tall() < SMALL || known || thing {
            continue;
        }
        judged.wrong.push(Wrong {
            kind: "extra",
            who: Vec::new(),
            message: format!("somebody is there whom nobody planned, {}, {} of the height", side(&frame), percent(frame.tall())),
            fix: "Look first whether it is a shadow, a statue or a mirror. If it is a person, make it again and say how many \
                  people are in it"
                .to_owned(),
        });
        judged.extra.push(frame);
    }
}

/// Somebody, how tall the plan has them, how tall they are, and how far that may be off.
type Sized<'a> = (&'a Pair, f32, f32, f32);

fn sizes<'a>(people: impl Iterator<Item = (&'a Pair, &'a &'a Body)>) -> Option<Wrong> {
    let size = |(pair, body): (&'a Pair, &&Body)| {
        Some((pair, pair.planned.tall(), pair.found?.tall(), if body.upright { TIMES } else { BENT }))
    };
    let sized: Vec<Sized<'_>> = people.filter_map(size).collect();
    let off = |(_, planned, found, times): &&Sized<'_>| {
        (found - planned).abs() > LEAST && found.max(*planned) > times * found.min(*planned)
    };
    let wrong: Vec<&Sized<'_>> = sized.iter().filter(off).collect();
    let one = |(pair, planned, found, _): &&Sized<'_>| {
        format!("{} fills {} of the height and the plan has {}", named(&pair.who), percent(*found), percent(*planned))
    };
    let message = wrong.iter().map(one).collect::<Vec<_>>().join(", ");
    let larger = wrong.iter().filter(|(_, planned, found, _)| found > planned).count();
    // When everybody is off the same way it is the camera and not the bodies.
    let camera = sized.len() > 1 && wrong.len() == sized.len() && (larger == 0 || larger == wrong.len());
    let told = list(
        &sized.iter().map(|(pair, tall, ..)| format!("{} {}", named(&pair.who), percent(*tall))).collect::<Vec<_>>(),
    );
    let camera = match (camera, larger) {
        (false, _) => "",
        (true, 0) => "The camera is farther away than planned. ",
        (true, _) => "The camera is nearer than planned. ",
    };
    let fix = format!(
        "{camera}Make it again. First run `match` on every picture that goes with the request, because a model may take the sizes from them. \
         For a still, send the grey picture of this second first, leave out faces that fill their picture, and say how much of the \
         height each one fills: {told}"
    );
    (!wrong.is_empty()).then(|| Wrong {
        kind: "size",
        who: wrong.iter().map(|one| one.0.who.clone()).collect(),
        message,
        fix,
    })
}

fn places<'a>(people: impl Iterator<Item = &'a Pair>) -> Vec<Wrong> {
    let off = |pair: &Pair| {
        let ([x, y], [found_x, found_y]) = (pair.planned.middle(), pair.found?.middle());
        let (across, down) = (found_x - x, found_y - y);
        let way = if across.abs() > AWAY[0] {
            format!("{} of the width too far {}", percent(across.abs()), if across > 0.0 { "right" } else { "left" })
        } else if down.abs() > AWAY[1] {
            format!("{} of the height too {}", percent(down.abs()), if down > 0.0 { "low" } else { "high" })
        } else {
            return None;
        };
        let who = named(&pair.who);
        Some(Wrong {
            kind: "place",
            who: vec![pair.who.clone()],
            message: format!("{who} is {way}"),
            fix: format!("Make it again and say where {who} is: {}", side(&pair.planned)),
        })
    };
    people.filter_map(off).collect()
}

/// Whether a picture has the shape of the film. `width` and `height` are its own.
pub fn shape(planned: [u16; 2], [width, height]: [usize; 2]) -> Option<Wrong> {
    let ratio = |wide: f32, high: f32| wide / high.max(1.0);
    let count = |side: usize| f32::from(u16::try_from(side).unwrap_or(u16::MAX));
    let [wide, high] = planned;
    let (own, film) = (ratio(count(width), count(height)), ratio(f32::from(wide), f32::from(high)));
    ((own / film - 1.0).abs() > 0.04).then(|| Wrong {
        kind: "shape",
        who: Vec::new(),
        message: format!("the picture is {own:.2} times as wide as high, and the film {film:.2}"),
        fix: format!("Ask for the shape of the film, {wide} by {high}. A crop would change who is how large"),
    })
}

fn side(frame: &Frame) -> &'static str {
    match frame.middle()[0] {
        across if across < 0.2 => "at the left edge",
        across if across < 0.4 => "left of the middle",
        across if across <= 0.6 => "in the middle",
        across if across <= 0.8 => "right of the middle",
        _ => "at the right edge",
    }
}

fn percent(share: f32) -> String {
    format!("{:.0}%", share * 100.0)
}

#[cfg(test)]
mod tests {
    use underpaint_facts::{Body, Frame};

    use super::{Found, found, judge, shape};

    /// Somebody at a place across, so tall, with the feet at 90% of the height.
    const fn at(across: f32, tall: f32) -> Frame {
        Frame { left: across - 0.08, top: 0.9 - tall, right: across + 0.08, bottom: 0.9 }
    }

    fn plan() -> [Body; 2] {
        [("blue", 0.3, 0.63), ("red", 0.7, 0.36)].map(|(name, across, tall)| Body {
            name: name.to_owned(),
            person: true,
            frame: at(across, tall),
            shown: 1.0,
            upright: true,
        })
    }

    fn kinds(plan: &[Body], people: &[(f32, f32)]) -> Vec<&'static str> {
        let people: Vec<Found> = people.iter().map(|(x, tall)| Found { frame: at(*x, *tall), sure: 0.9 }).collect();
        judge(plan, &people).wrong.iter().map(|wrong| wrong.kind).collect()
    }

    /// The three pictures of one leap that were measured first: the video had the right sizes, the painted still did not.
    #[test]
    fn the_leap_that_was_sent_back_fails_and_the_take_passes() {
        assert_eq!(kinds(&plan(), &[(0.32, 0.63), (0.69, 0.38)]), [""; 0]);
        let still = [(0.33, 0.96), (0.68, 0.64)].map(|(x, tall)| Found { frame: at(x, tall), sure: 0.9 });
        let judged = judge(&plan(), &still);
        assert_eq!(judged.wrong[0].kind, "size");
        assert_eq!(
            judged.wrong[0].message,
            "Blue fills 96% of the height and the plan has 63%, Red fills 64% of the height and the plan has 36%"
        );
        assert!(judged.wrong[0].fix.starts_with("The camera is nearer than planned"), "{}", judged.wrong[0].fix);
    }

    #[test]
    fn one_who_is_too_large_alone_is_no_camera() {
        let still = [Found { frame: at(0.3, 0.63), sure: 0.9 }, Found { frame: at(0.7, 0.6), sure: 0.9 }];
        let wrong = judge(&plan(), &still).wrong;
        assert_eq!(wrong[0].who, ["red"]);
        assert!(wrong[0].fix.contains("Blue 63% and Red 36%"), "{}", wrong[0].fix);
    }

    #[test]
    fn somebody_missing_moved_or_added_is_found() {
        assert_eq!(kinds(&plan(), &[(0.3, 0.63)]), ["missing"]);
        assert_eq!(kinds(&plan(), &[(0.3, 0.63), (0.9, 0.36)]), ["place"]);
        assert_eq!(kinds(&plan(), &[(0.3, 0.63), (0.7, 0.36), (0.95, 0.5)]), ["extra"]);
        // Far away in the background, nobody counts them.
        assert_eq!(kinds(&plan(), &[(0.3, 0.63), (0.7, 0.36), (0.95, 0.1)]), [""; 0]);
    }

    #[test]
    fn a_beast_of_the_plan_is_no_stranger_and_who_is_hidden_is_not_missing() {
        let mut plan = plan().to_vec();
        plan.push(Body { name: "wolf".to_owned(), person: false, frame: at(0.9, 0.5), shown: 1.0, upright: false });
        assert_eq!(kinds(&plan, &[(0.3, 0.63), (0.7, 0.36), (0.92, 0.6)]), [""; 0]);
        plan[1].shown = 0.2;
        assert_eq!(kinds(&plan, &[(0.3, 0.63)]), [""; 0]);
    }

    #[test]
    fn shadows_and_second_finds_are_left_out() {
        let finds = [(0.3, 0.6, 0.9), (0.31, 0.62, 0.7), (0.8, 0.5, 0.42)];
        let kept = found(finds.map(|(x, tall, sure)| Found { frame: at(x, tall), sure }).to_vec());
        assert_eq!(kept.iter().map(|one| one.sure).collect::<Vec<_>>(), [0.9, 0.42]);
        // The shadow is nobody new, but somebody planned right there may stand in the dark.
        assert_eq!(judge(&plan()[..1], &kept).wrong, []);
        let dark = [(0.3, 0.63, 0.9), (0.72, 0.35, 0.4)].map(|(x, tall, sure)| Found { frame: at(x, tall), sure });
        assert_eq!(judge(&plan(), &dark).wrong, []);
    }

    /// In a take of the run the two came back as one while they ran along a wall, close together.
    #[test]
    fn two_who_come_back_as_one_are_not_missing() {
        let mut plan = plan();
        plan[1].frame = at(0.34, 0.4);
        let both = [Found { frame: Frame { left: 0.2, top: 0.27, right: 0.45, bottom: 0.9 }, sure: 0.92 }];
        let judged = judge(&plan, &both);
        assert_eq!((judged.wrong.len(), judged.unsure), (0, vec!["red".to_owned()]));
    }

    #[test]
    fn a_kneeling_person_may_be_smaller() {
        let mut plan = plan();
        plan[0].upright = false;
        assert_eq!(kinds(&plan, &[(0.3, 0.43), (0.7, 0.36)]), [""; 0]);
        assert_eq!(kinds(&plan, &[(0.3, 0.3), (0.7, 0.36)]), ["size"]);
    }

    #[test]
    fn a_picture_of_another_shape_is_named() {
        assert_eq!(shape([2100, 900], [1024, 440]), None);
        assert!(shape([2100, 900], [1024, 576]).is_some_and(|wrong| wrong.message.contains("1.78")));
    }
}
