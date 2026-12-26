//! What people do during a shot, in the order in which it happens.

use std::collections::BTreeSet;

use block_in_motion::Stage;
use block_in_schema::{Action, Hand, Performer, Pose, Prop, Scene, Shot, Spot};
use glam::Vec2;

use crate::deed::{Craft, Deed, MINE, weight};
use crate::grips::{grip, hanging, hangs, hauls};
use crate::phrases::{behind, corner, goes, poses, rests, tumbles};
use crate::turning::dressing;
use crate::words::{aim, named, owned, plain, subject, visible};

/// Metres from the end of a walk to what somebody walked to.
const NEAR: f32 = 1.3;

/// The thing that somebody uses or holds, if the action has one.
pub fn thing(action: &Action) -> Option<&str> {
    match action {
        Action::Hold { prop, .. }
        | Action::Give { prop, .. }
        | Action::Open { prop, .. }
        | Action::Change { prop, .. } => Some(prop),
        Action::Reach { at, .. } => Some(at),
        Action::Walk { .. }
        | Action::Stunt { .. }
        | Action::Look { .. }
        | Action::Turn { .. }
        | Action::Strike { .. }
        | Action::Pose { .. }
        | Action::Say { .. }
        | Action::Act { .. } => None,
    }
}

/// The things that somebody holds, and those that somebody uses or wears or that move if the scene describes them. All
/// others dress the set.
pub fn handled(scene: &Scene) -> BTreeSet<&str> {
    let used: BTreeSet<&str> = scene.cast.iter().flat_map(|person| &person.actions).filter_map(thing).collect();
    let held: BTreeSet<&str> = (scene.cast.iter().flat_map(|person| &person.actions))
        .filter(|action| matches!(action, Action::Hold { .. } | Action::Give { .. } | Action::Change { .. }))
        .filter_map(thing)
        .collect();
    let worn = |prop: &Prop| prop.on.as_ref().is_some_and(|on| scene.cast.iter().any(|person| person.id == *on));
    let plays = |prop: &Prop| used.contains(prop.id.as_str()) || !prop.moves.is_empty() || worn(prop);
    // A thing plays when a part of it does: the lid of a case.
    let whole = |prop: &Prop| {
        plays(prop) || scene.props.iter().any(|part| part.on.as_deref() == Some(prop.id.as_str()) && plays(part))
    };
    let counts = |prop: &&Prop| held.contains(prop.id.as_str()) || (prop.look.is_some() && whole(prop));
    scene.props.iter().filter(counts).map(|prop| prop.id.as_str()).collect()
}

/// Nothing after a spoken line, which has a full stop of its own.
pub(crate) fn stop(words: &str) -> &'static str {
    if words.ends_with(['"', '.', '!', '?']) { "" } else { "." }
}

/// Whether they lie on the front the whole way.
fn crawls(person: &Performer, from: f32, until: f32) -> bool {
    person.actions.iter().any(|action| {
        matches!(action, Action::Pose { pose: Pose::Prone, start, end, .. } if *start < from + 0.05 && *end > until - 0.05)
    })
}

/// Whether they lie right before this second, so that a kneel is a way up.
fn lay(person: &Performer, time: f32) -> bool {
    person.actions.iter().any(|action| {
        matches!(action, Action::Pose { pose: Pose::Prone | Pose::Lie, start, end, .. } if *start < time && *end > time - 0.4)
    })
}

/// Everything that is done in the picture.
pub fn deeds(stage: &Stage<'_>, shot: &Shot) -> Vec<Deed> {
    let scene = stage.scene();
    // A model that reads about somebody outside the picture puts them in it.
    let shown: BTreeSet<String> = [0.02, 0.25, 0.5, 0.75, 0.98]
        .iter()
        .flat_map(|share| visible(stage, shot, *share))
        .map(|one| one.name)
        .collect();
    let last = shot.from + shot.seconds;
    let runs = |start: f32, end: f32| start < last && end > shot.from;
    let mut deeds = Vec::new();
    // A thing that was handed over is in the sentence about the hands.
    let given = |prop: &str, time: f32| {
        let all = scene.cast.iter().flat_map(|person| &person.actions);
        all.into_iter().any(|action| {
            matches!(action, Action::Give { prop: name, start, .. } if name == prop && (start - time).abs() < 0.05)
        })
    };
    for held in stage.held().filter(|held| shown.contains(held.who) && runs(held.start, held.end - 0.05)) {
        if held.start <= shot.from || !given(held.prop, held.start) {
            let does = format!("holds the {} in the {} hand", plain(held.prop), side(held.hand));
            deeds.push(Deed {
                who: named(held.who),
                does,
                craft: Craft::Business,
                line: None,
                start: held.start.max(shot.from),
                end: None,
                weight: MINE - 3,
                pace: None,
            });
        }
    }
    let next_to = |one: &&Shot, other: f32, at: f32| one.id != shot.id && (other - at).abs() < 0.05;
    let before = scene.shots.iter().find(|one| next_to(one, one.from + one.seconds, shot.from));
    let after = scene.shots.iter().find(|one| next_to(one, one.from, last));
    for person in &scene.cast {
        for action in &person.actions {
            let (start, end) = action.time();
            let now = if end > start { runs(start, end) } else { (shot.from..last).contains(&start) };
            if !now {
                continue;
            }
            let carried = before.filter(|one| start < one.from + one.seconds - 0.1);
            // What goes on over a cut is told once: a model that reads a line twice says it twice.
            let covers = |one: &Shot| end.min(one.from + one.seconds) - start.max(one.from);
            let after = after.filter(|one| end > one.from);
            let more = |one: &Shot| covers(one) > covers(shot);
            let does = match action {
                Action::Act { .. } | Action::Change { .. } if carried.is_some_and(more) || after.is_some_and(more) => {
                    None
                }
                Action::Say { .. } if carried.is_some() => Some("is still speaking".to_owned()),
                _ if goes_over(action, shot, &shown) && shown.contains(&person.id) => {
                    still(stage, person, action, (shot, carried.is_some()))
                }
                // Who comes over an edge on the front does not walk: the pose says it.
                Action::Walk { .. } if crawls(person, start, end) => None,
                // The next stretch of the same way says it.
                Action::Walk { .. }
                    if carried.is_some() && person.actions.iter().any(|next| goes_on(next, end, last)) =>
                {
                    None
                }
                Action::Walk { pace, .. } if carried.is_some() && shown.contains(&person.id) => {
                    Some(format!("still {}", goes(*pace)))
                }
                Action::Say { line, .. } if !shown.contains(&person.id) => {
                    Some(format!("says, outside the picture: \"{line}\""))
                }
                _ if !shown.contains(&person.id) => None,
                Action::Look { at, end, how, .. }
                    if scene.cast.iter().any(|one| one.id == *at) && !shown.contains(at) =>
                {
                    let how = how.as_ref().map_or_else(String::new, |how| format!(", {how}"));
                    let looks = if end.is_some() { "glances" } else { "looks" };
                    Some(format!("{looks} at somebody outside the picture{how}"))
                }
                Action::Walk { .. }
                | Action::Stunt { .. }
                | Action::Look { .. }
                | Action::Turn { .. }
                | Action::Hold { .. }
                | Action::Reach { .. }
                | Action::Give { .. }
                | Action::Strike { .. }
                | Action::Open { .. }
                | Action::Pose { .. }
                | Action::Say { .. }
                | Action::Change { .. }
                | Action::Act { .. } => done(stage, person, action),
            };
            let end = (end > start).then_some(end);
            let line = if let Action::Say { line, .. } = action { Some(line.clone()) } else { None };
            let (craft, weight) = (Craft::of(action), weight(scene, action));
            let pace = if let Action::Walk { pace, .. } = action { Some(*pace) } else { None };
            deeds.extend(does.map(|does| Deed { who: named(&person.id), does, craft, line, start, end, weight, pace }));
        }
    }
    deeds.extend(hauls(stage, shot).filter(|deed| shown.iter().any(|id| named(id) == deed.who)));
    deeds.extend(dressing(scene, shot, |id| shown.contains(id)));
    once(stage, &mut deeds);
    deeds.sort_by(|a, b| a.start.max(shot.from).total_cmp(&b.start.max(shot.from)));
    deeds
}

/// Whether somebody is in a pose, or has somebody else by the wrist, from before the shot on.
fn goes_over(action: &Action, shot: &Shot, shown: &BTreeSet<String>) -> bool {
    let (start, _) = action.time();
    let poses = matches!(action, Action::Pose { .. }) && start < shot.from - 0.5;
    let grips = matches!(action, Action::Reach { at, spot: Spot::Wrist, .. } if shown.contains(at));
    poses || (grips && start < shot.from)
}

/// What somebody is still in when a shot starts: a pose, or a grip. `told` is whether the shot before said how.
fn still(stage: &Stage<'_>, person: &Performer, action: &Action, (shot, told): (&Shot, bool)) -> Option<String> {
    let scene = stage.scene();
    let (start, end) = action.time();
    let how = action.told().filter(|_| !told).map_or_else(String::new, |how| format!(", {how}"));
    if let Action::Reach { at, hand, .. } = action {
        // A grip is told in the same words in every shot, or the hands change places at the cut.
        return Some(format!("keeps {}", grip(stage, person, at, *hand, shot.from.max(start))?));
    }
    let Action::Pose { pose, on, .. } = action else { return None };
    let on = on.as_ref();
    if let Some(on) = on.filter(|_| *pose == Pose::Hang) {
        let hangs = hangs(stage, person, hanging((start, end), shot.from))?;
        return Some(format!("hangs from the edge of {} {hangs}{how}", subject(scene, on)));
    }
    let on = on.filter(|_| *pose != Pose::Prone);
    let on = on.map_or_else(String::new, |prop| format!(" on the {}", owned(scene, prop)));
    Some(format!("{}{on}{how}", rests(*pose)))
}

/// Leaves out what another sentence says already.
fn once(stage: &Stage<'_>, deeds: &mut Vec<Deed>) {
    // "holds the letter" says nothing new beside "turns the letter to the light".
    let hands = stage.held().map(|held| (named(held.who), plain(held.prop)));
    for (who, prop) in hands {
        let does = format!("holds the {prop} in the ");
        let told = |deed: &Deed| deed.who == who && !deed.does.starts_with(&does) && deed.does.contains(&prop);
        if deeds.iter().any(told) {
            deeds.retain(|deed| deed.who != who || !deed.does.starts_with(&does));
        }
    }
    // Nor does "glances at Ben" beside "turns to Ben and says".
    let turns: Vec<(String, f32, String)> = (deeds.iter().filter(|deed| deed.line.is_some()))
        .filter_map(|deed| Some((deed.who.clone(), deed.start, deed.does.strip_prefix("turns to ")?.to_owned())))
        .collect();
    deeds.retain(|deed| {
        let Some((_, at)) = deed.does.split_once(" at ").filter(|(does, _)| ["glances", "looks"].contains(does)) else {
            return true;
        };
        !turns.iter().any(|(who, start, to)| *who == deed.who && (start - deed.start).abs() < 0.3 && to.starts_with(at))
    });
    // Nor does "looks at the letter".
    let told: Vec<(String, String)> = deeds.iter().map(|deed| (deed.who.clone(), deed.does.clone())).collect();
    deeds.retain(|deed| {
        let Some(at) = deed.does.strip_prefix("looks at ").filter(|_| deed.end.is_none()) else { return true };
        !told.iter().any(|(who, does)| *who == deed.who && *does != deed.does && does.contains(at))
    });
}

fn done(stage: &Stage<'_>, person: &Performer, action: &Action) -> Option<String> {
    let scene = stage.scene();
    let how = action.told().map(|how| how.trim().trim_end_matches('.'));
    let does = match action {
        Action::Act { .. } | Action::Change { .. } => return how.map(str::to_owned),
        Action::Say { line, to, .. } => {
            let how = how.map_or_else(String::new, |how| format!(", {how}"));
            let to = to.as_ref().map_or_else(String::new, |to| format!("turns to {} and ", subject(scene, to)));
            return Some(format!("{to}says{how}: \"{line}\""));
        }
        Action::Walk { to, pace, start, end, .. } if pace.runs() && corner(person, *start, *to).is_some() => {
            let way = corner(person, *start, *to).unwrap_or_default();
            format!("takes the corner to the {way} and runs on{}", goal(stage, person, Vec2::from(*to), *end))
        }
        Action::Stunt { stunt, .. } => tumbles(*stunt).to_owned(),
        Action::Walk { to, pace, end, .. } => format!("{}{}", goes(*pace), goal(stage, person, Vec2::from(*to), *end)),
        Action::Reach { at, spot: Spot::Wrist, hand, start, .. } if scene.cast.iter().any(|one| one.id == *at) => {
            format!("gets {}", grip(stage, person, at, *hand, *start)?)
        }
        Action::Reach { at, spot, hand, .. } => {
            format!("puts the {} hand on {}", side(*hand), spot_of(scene, at, *spot))
        }
        Action::Open { prop, .. } => format!("swings {} open by hand", subject(scene, prop)),
        // A helper that gives the eyes a place to go has no name that a viewer would know.
        Action::Look { at, start, .. } if aim(scene, at) => if behind(stage, person, at, *start) {
            "looks back over one shoulder"
        } else {
            how.and(Some("looks ahead"))?
        }
        .to_owned(),
        Action::Look { at, end: Some(_), start, .. } => {
            let back = if behind(stage, person, at, *start) { "looks back over one shoulder" } else { "glances" };
            format!("{back} at {}", subject(scene, at))
        }
        Action::Look { at, .. } => format!("looks at {}", subject(scene, at)),
        Action::Turn { .. } => "turns round".to_owned(),
        Action::Give { prop, to, .. } => format!("hands the {} to {}", plain(prop), named(to)),
        Action::Strike { at, spot, hand, start, .. } => {
            let with = weapon(stage, person, *hand, *start);
            format!("hits {} with {with}, and the blow lands", spot_of(scene, at, *spot))
        }
        Action::Pose { pose: Pose::Hang, on: Some(on), start, end, .. } => {
            let hangs = hangs(stage, person, hanging((*start, *end), *start))?;
            format!("drops, catches the edge of {} and hangs {hangs}", subject(scene, on))
        }
        Action::Pose { pose: Pose::Prone, on: Some(_), start, .. } if stage.at_edge(&person.id, *start) => {
            "throws themselves flat on their front, the hips and legs on the floor and the chest at the edge".to_owned()
        }
        Action::Pose { pose: Pose::Kneel, on: None, start, .. } if lay(person, *start) => {
            "gets up on both knees".to_owned()
        }
        Action::Pose { pose, on, .. } => {
            let on = on.as_ref().map_or_else(String::new, |prop| format!(" on the {}", owned(scene, prop)));
            format!("{}{on}", poses(*pose))
        }
        // `Stage::held` knows who has a thing at any second.
        Action::Hold { .. } => return None,
    };
    Some(how.map_or_else(|| does.clone(), |how| format!("{does}, {how}")))
}

/// What a walk ends at: the nearest person, or the nearest thing that has a look of its own.
fn goal(stage: &Stage<'_>, walker: &Performer, to: Vec2, end: f32) -> String {
    let scene = stage.scene();
    // Who runs on past a thing, or beside somebody, does not run up to them.
    if walker.actions.iter().any(|next| goes_on(next, end, f32::INFINITY)) {
        return String::new();
    }
    let still = |id: &str| Some(stage.place(id, end)?.distance(stage.place(id, end - 0.5)?) < 0.3);
    let people = scene.cast.iter().filter(|person| person.id != walker.id && still(&person.id).unwrap_or(true));
    let people = people.filter_map(|person| Some((person.id.as_str(), stage.place(&person.id, end)?.distance(to))));
    let props = scene.props.iter().filter(|prop| prop.look.is_some() && prop.size[2] > 0.3 && prop.size[0] < 2.5);
    // What falls about is not where anybody goes, and is no longer there.
    let props = props.filter(|prop| prop.body.is_none());
    let props =
        props.map(|prop| (prop.id.as_str(), Vec2::from(prop.at).distance(to) - prop.size[0].min(prop.size[1]) / 2.0));
    // Somebody who stops beside a person and a table went to the person.
    let near = people.filter(|(_, far)| *far < NEAR).min_by(|a, b| a.1.total_cmp(&b.1));
    let near = near.or_else(|| props.filter(|(_, far)| *far < NEAR).min_by(|a, b| a.1.total_cmp(&b.1)));
    near.map_or_else(String::new, |(name, _)| format!(" up to {}", subject(scene, name)))
}

/// What a blow is struck with.
fn weapon(stage: &Stage<'_>, person: &Performer, with: Hand, time: f32) -> String {
    let held =
        stage.held().find(|held| held.who == person.id && held.hand == with && (held.start..held.end).contains(&time));
    held.map_or_else(|| format!("the {} hand", side(with)), |held| format!("the {}", plain(held.prop)))
}

pub(crate) const fn side(hand: Hand) -> &'static str {
    match hand {
        Hand::Left => "left",
        Hand::Right => "right",
    }
}

fn spot_of(scene: &Scene, at: &str, spot: Spot) -> String {
    if !scene.cast.iter().any(|person| person.id == at) {
        return subject(scene, at);
    }
    let spot = match spot {
        Spot::Head => "head",
        Spot::Shoulder => "shoulder",
        Spot::Chest => "chest",
        Spot::Waist => "waist",
        Spot::Hand => "hand",
        Spot::Wrist => "wrist",
    };
    format!("the {spot} of {}", named(at))
}

/// A walk that starts where the last one ended, in this shot.
fn goes_on(next: &Action, end: f32, last: f32) -> bool {
    matches!(next, Action::Walk { start, .. } if (start - end).abs() < 0.3 && *start < last)
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::{Action, from_json};

    use super::deeds;

    #[test]
    fn a_letter_that_was_given_is_in_the_other_hand() {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let stage = Stage::new(&scene);
        let told = |id: &str| {
            let shot = scene.shots.iter().find(|shot| shot.id == id).unwrap();
            deeds(&stage, shot).iter().map(|deed| deed.timed(shot, 0.0)).collect::<Vec<_>>().join(" ")
        };
        assert!(told("brother").contains("Wren holds the letter"), "{}", told("brother"));
        assert!(told("denies").contains("Osric holds the letter"), "{}", told("denies"));
        assert!(!told("denies").contains("Wren holds"), "{}", told("denies"));
        // Osric is not in the first picture, so nothing is said about him.
        assert!(!told("enters").contains("Osric"), "{}", told("enters"));
        assert!(told("blow").contains("hits the head of Osric with the right hand"), "{}", told("blow"));
    }

    #[test]
    fn acting_stands_where_it_happens_and_says_how() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let shot = scene.shots.iter().find(|shot| shot.id == "denies").unwrap().clone();
        let osric = &mut scene.cast[1].actions;
        osric.push(Action::Act { does: "swallows".to_owned(), start: shot.from + 0.1, end: shot.from + 0.4 });
        for action in osric.iter_mut() {
            if let Action::Say { how, .. } = action {
                *how = Some("too calm".to_owned());
            }
        }
        let told: Vec<String> = deeds(&Stage::new(&scene), &shot).into_iter().map(|deed| deed.does).collect();
        let swallow = told.iter().position(|does| does == "swallows").unwrap();
        let line = told.iter().position(|does| does.starts_with("says, too calm: \"")).unwrap();
        assert!(swallow < line, "{told:?}");
    }
}
