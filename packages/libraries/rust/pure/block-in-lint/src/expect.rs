//! What the scene says must be true.
//!
//! For a shot, the fix is not a guess. Other cameras are tried, and the one that is named makes
//! everything true that is expected of this shot.

use block_in_facts::{Seen, camera, seen};
use block_in_motion::{Moment, Stage, bearing_of, turn_between};
use block_in_schema::{Angle, Expect, Shot, Size, Way};
use glam::Vec3;

use crate::sight::{SIDES, clear, without};
use crate::{Finding, Rule, Severity};

/// Moments of a shot that are looked at.
const LOOKS: u8 = 9;
/// A viewer needs this much of something to know what it is.
const KNOWN: f32 = 0.25;
/// Degrees away from the camera at which a face becomes a profile.
const PROFILE: f32 = 70.0;

/// The same for a dial or a letter, and the least of the picture's height that it needs.
const READ: f32 = 52.0;
const SMALL: f32 = 0.09;

const SIZES: [(Size, &str); 8] = [
    (Size::ExtremeClose, "extreme close"),
    (Size::Close, "close"),
    (Size::MediumClose, "medium close"),
    (Size::Medium, "medium"),
    (Size::MediumFull, "medium full"),
    (Size::Full, "full"),
    (Size::Wide, "wide"),
    (Size::Establishing, "establishing"),
];

const ANGLES: [(Angle, &str); 4] = [
    (Angle::EyeLevel, "eye level"),
    (Angle::LowAngle, "low angle"),
    (Angle::HighAngle, "high angle"),
    (Angle::GroundLevel, "ground level"),
];

/// Something that is not as expected: what was measured, and the words for it.
struct Miss {
    measured: f32,
    limit: f32,
    message: String,
}

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    scene.expect.iter().filter_map(|expect| judge(stage, expect)).collect()
}

fn judge(stage: &Stage<'_>, expect: &Expect) -> Option<Finding> {
    let scene = stage.scene();
    let (miss, who, at, fix) = if let Expect::Misses { what, .. } = expect {
        let (measured, limit, message, fix) = crate::misses::judge(stage, expect)?;
        let time = crate::misses::freed(scene, what).map_or(0.0, |(_, at)| at);
        (Miss { measured, limit, message }, what.clone(), time, fix)
    } else if let Some(name) = expect.shot() {
        let shot = scene.shots.iter().find(|shot| shot.id == *name)?;
        let miss = in_shot(expect, &film(stage, shot)?)?;
        (miss, shot.id.clone(), shot.from, camera_that_works(stage, shot))
    } else {
        let (who, time) = match expect {
            Expect::Near { who, time, .. } | Expect::Faces { who, time, .. } | Expect::Holds { who, time, .. } => {
                (who, *time)
            }
            Expect::Sees { .. }
            | Expect::Hides { .. }
            | Expect::ShowsFace { .. }
            | Expect::Reads { .. }
            | Expect::LeftOf { .. }
            | Expect::Fills { .. }
            | Expect::Goes { .. }
            | Expect::CameraHeight { .. }
            | Expect::Misses { .. } => return None,
        };
        let (miss, fix) = on_stage(stage, &stage.at(time), expect)?;
        (miss, who.clone(), time, fix)
    };
    let Miss { measured, limit, message } = miss;
    let (measured, limit) = (Some(measured), Some(limit));
    Some(Finding { rule: Rule::Unmet, severity: Severity::Error, who, at, measured, limit, message, fix })
}

/// What one camera shows, moment by moment.
struct Film {
    looks: Vec<Vec<Seen>>,
    heights: Vec<f32>,
}

fn film(stage: &Stage<'_>, shot: &Shot) -> Option<Film> {
    let times =
        (0..LOOKS).map(|look| shot.from + shot.seconds * (f32::from(look) + 0.02) / f32::from(LOOKS - 1) * 0.99);
    let times: Vec<f32> = times.collect();
    let heights = times.iter().map(|time| camera(stage, shot, *time).map(|view| view.eye.z)).collect::<Option<_>>()?;
    Some(Film { looks: times.iter().map(|time| seen(stage, shot, *time)).collect(), heights })
}

impl Film {
    /// Where something is in each look at which a viewer would know it.
    fn of<'a>(&'a self, name: &str) -> Vec<&'a Seen> {
        let known = |seen: &&Seen| seen.name == name && seen.shown >= KNOWN;
        self.looks.iter().filter_map(|look| look.iter().find(known)).collect()
    }

    /// The share of the shot in which something is true of what is seen.
    fn share(&self, name: &str, good: impl Fn(&Seen) -> bool) -> f32 {
        let count = self.of(name).into_iter().filter(|seen| good(seen)).count();
        f32::from(u8::try_from(count).unwrap_or(LOOKS)) / f32::from(LOOKS)
    }
}

/// What is wrong in the picture, or nothing.
fn in_shot(expect: &Expect, film: &Film) -> Option<Miss> {
    let miss =
        |good: bool, measured: f32, limit: f32, message: String| (!good).then_some(Miss { measured, limit, message });
    match expect {
        Expect::Sees { what, least, .. } => {
            let share = film.share(what, |_| true);
            let message = format!("{what} can be seen for {:.0}% of the shot", share * 100.0);
            miss(share + 0.001 >= *least, share, *least, message)
        }
        Expect::Hides { what, .. } => {
            let share = film.share(what, |_| true);
            miss(share <= 0.0, share, 0.0, format!("{what} is in the picture for {:.0}% of the shot", share * 100.0))
        }
        Expect::ShowsFace { who, .. } => {
            // A shoulder over one eye is not a face.
            let clear = |seen: &Seen| seen.face.is_some_and(|face| face > 0.7);
            let share = film.share(who, |seen| clear(seen) && seen.turned.is_some_and(|turned| turned.abs() < PROFILE));
            miss(share >= 0.6, share, 0.6, format!("the face of {who} is seen for {:.0}% of the shot", share * 100.0))
        }
        Expect::Reads { what, .. } => {
            let seen = film.of(what);
            let Some(best) = seen.iter().max_by(|a, b| a.tall.total_cmp(&b.tall)) else {
                return miss(false, 0.0, 0.0, format!("{what} is not in the picture"));
            };
            let share = film.share(what, |seen| seen.turned.is_some_and(|turned| turned.abs() < READ));
            if best.tall < SMALL {
                let message =
                    format!("{what} is {:.0}% of the height of the picture, too small to read", best.tall * 100.0);
                return miss(false, best.tall, SMALL, message);
            }
            let message = format!("the front of {what} is turned to the camera for {:.0}% of the shot", share * 100.0);
            miss(share >= 0.6, share, 0.6, message)
        }
        Expect::LeftOf { what, of, .. } => {
            let pairs = film.looks.iter().filter_map(|look| {
                let find = |name: &str| look.iter().find(|seen| seen.name == name);
                Some(find(of)?.across - find(what)?.across)
            });
            let gap = pairs.fold(f32::MAX, f32::min);
            if gap.total_cmp(&f32::MAX).is_eq() {
                return miss(false, 0.0, 0.0, format!("{what} and {of} are never in the picture together"));
            }
            miss(gap > 0.0, gap, 0.0, format!("{what} is right of {of}"))
        }
        Expect::Fills { what, least, most, .. } => {
            let tall = film.of(what).get(film.of(what).len() / 2).map_or(0.0, |seen| seen.tall);
            let limit = if tall < *least { *least } else { *most };
            let message = format!("{what} is {:.0}% of the height of the picture", tall * 100.0);
            miss((*least..=*most).contains(&tall), tall, limit, message)
        }
        Expect::Goes { what, way, .. } => {
            let seen = film.of(what);
            let (Some(first), Some(last)) = (seen.first(), seen.last()) else {
                return miss(false, 0.0, 0.0, format!("{what} is not in the picture"));
            };
            let (gone, limit, words) = match way {
                Way::Left => (first.across - last.across, 0.15, "to the left"),
                Way::Right => (last.across - first.across, 0.15, "to the right"),
                Way::Nearer => (first.far - last.far, 0.3, "metres nearer"),
                Way::Farther => (last.far - first.far, 0.3, "metres farther"),
            };
            miss(gone >= limit, gone, limit, format!("{what} goes {gone:.2} {words}"))
        }
        Expect::CameraHeight { least, most, .. } => {
            let off = |height: &f32| (least - height).max(height - most);
            let worst = film.heights.iter().copied().max_by(|a, b| off(a).total_cmp(&off(b)))?;
            let limit = if worst < *least { *least } else { *most };
            miss(off(&worst) <= 0.0, worst, limit, format!("the camera is {worst:.2} m above the ground"))
        }
        Expect::Near { .. } | Expect::Faces { .. } | Expect::Holds { .. } | Expect::Misses { .. } => None,
    }
}

/// What is wrong on the stage, and what to change.
fn on_stage(stage: &Stage<'_>, moment: &Moment, expect: &Expect) -> Option<(Miss, String)> {
    let place = |name: &str| {
        let person = moment.people.iter().find(|person| person.id == name).map(|person| person.place);
        person.or_else(|| moment.props.iter().find(|prop| prop.id == name).map(|prop| prop.centre)).map(Vec3::truncate)
    };
    match expect {
        Expect::Near { who, to, within, .. } => {
            let (here, there) = (place(who)?, place(to)?);
            let far = here.distance(there);
            let stand = there + (here - there).normalize_or_zero() * (within * 0.9);
            let message = format!("{who} is {far:.2} m from {to}");
            let fix = format!("have {who} at [{:.2}, {:.2}] by then", stand.x, stand.y);
            (far > *within).then_some((Miss { measured: far, limit: *within, message }, fix))
        }
        Expect::Faces { who, to, time } => {
            let person = moment.people.iter().find(|person| person.id == *who)?;
            let turn = turn_between(person.gaze, bearing_of(place(to)? - person.place.truncate())).abs();
            let message = format!("{who} looks {turn:.0} degrees past {to}");
            let fix = format!("add a look at \"{to}\" that starts at {:.1} s", (time - 0.6).max(0.0));
            (turn > 25.0).then_some((Miss { measured: turn, limit: 25.0, message }, fix))
        }
        Expect::Holds { who, prop, time } => {
            let held = stage.held().find(|held| held.prop == prop && (held.start..held.end).contains(time));
            let message = match held {
                Some(held) if held.who == who => return None,
                Some(held) => format!("{} holds \"{prop}\" at {time:.1} s, and not {who}", held.who),
                None => format!("nobody holds \"{prop}\" at {time:.1} s"),
            };
            let fix = held.map_or_else(
                || format!("add a hold of \"{prop}\" to {who}"),
                |held| format!("let {} give it to {who} before {time:.1} s", held.who),
            );
            Some((Miss { measured: 0.0, limit: 1.0, message }, fix))
        }
        Expect::Sees { .. }
        | Expect::Hides { .. }
        | Expect::ShowsFace { .. }
        | Expect::Reads { .. }
        | Expect::LeftOf { .. }
        | Expect::Fills { .. }
        | Expect::Goes { .. }
        | Expect::CameraHeight { .. }
        | Expect::Misses { .. } => None,
    }
}

/// Tries other cameras, the smallest change first, until everything expected of the shot is true.
fn camera_that_works(stage: &Stage<'_>, shot: &Shot) -> String {
    if !shot.path.is_empty() {
        return "move the keys of its path".to_owned();
    }
    let wanted: Vec<&Expect> = stage.scene().expect.iter().filter(|one| one.shot() == Some(shot.id.as_str())).collect();
    let works = |shot: &Shot| {
        film(stage, shot).is_some_and(|film| wanted.iter().all(|expect| in_shot(expect, &film).is_none()))
            && clear(stage, shot)
    };
    // A wall in the way has its own finding, so its fix is taken as done.
    let open = without(stage, shot).map(|without| Shot { without, ..shot.clone() });
    let shot = open.as_ref().unwrap_or(shot);
    if works(shot) {
        return "the other finding of this shot, about the wall in the way, settles this too".to_owned();
    }
    let sides = || SIDES.iter().filter(|(side, _)| *side != shot.side);
    let spans = || SIZES.iter().filter(|(size, _)| *size != shot.size);
    let angles = || ANGLES.iter().filter(|(angle, _)| *angle != shot.angle);
    let mut tried: Vec<(Shot, String)> = Vec::new();
    tried.extend(sides().map(|(side, name)| (Shot { side: *side, ..shot.clone() }, format!("side \"{name}\""))));
    tried.extend(angles().map(|(angle, name)| (Shot { angle: *angle, ..shot.clone() }, format!("angle \"{name}\""))));
    tried.extend(spans().map(|(size, name)| (Shot { size: *size, ..shot.clone() }, format!("size \"{name}\""))));
    for (size, name) in spans() {
        for (side, from) in sides() {
            let other = Shot { size: *size, side: *side, ..shot.clone() };
            tried.push((other, format!("size \"{name}\" and side \"{from}\"")));
        }
    }
    for (angle, name) in angles() {
        for (side, from) in sides() {
            let other = Shot { angle: *angle, side: *side, ..shot.clone() };
            tried.push((other, format!("angle \"{name}\" and side \"{from}\"")));
        }
    }
    tried.iter().find(|(shot, _)| works(shot)).map_or_else(
        || "no other side, size or angle makes it true: move the people, or split the shot".to_owned(),
        |(_, name)| format!("{name} makes everything true that is expected of this shot"),
    )
}
