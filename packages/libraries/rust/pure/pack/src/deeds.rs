//! What people do during a shot, in the order in which it happens.

use std::collections::BTreeSet;

use glam::Vec2;
use serde::Serialize;
use underpaint_motion::Stage;
use underpaint_schema::{Action, Hand, Pace, Performer, Prop, Scene, Shot, Spot};

use crate::phrases::{behind, corner, goes, poses, rests, tumbles};
use crate::words::{clock, named, owned, plain, subject, visible};

/// Metres from the end of a walk to what somebody walked to.
const NEAR: f32 = 1.3;

/// What a film crew calls it. All four together are the action of a scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Craft {
    /// Where somebody goes and how they stand: walks, turns, sits down.
    Blocking,
    /// What hands do with things and people.
    Business,
    /// Looks, faces and bodies.
    Performance,
    Dialogue,
}

impl Craft {
    const fn of(action: &Action) -> Self {
        match action {
            Action::Walk { .. } | Action::Stunt { .. } | Action::Turn { .. } | Action::Pose { .. } => Self::Blocking,
            Action::Hold { .. }
            | Action::Reach { .. }
            | Action::Give { .. }
            | Action::Strike { .. }
            | Action::Open { .. }
            | Action::Change { .. } => Self::Business,
            Action::Look { .. } | Action::Act { .. } => Self::Performance,
            Action::Say { .. } => Self::Dialogue,
        }
    }
}

/// One thing that somebody does in the picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Deed {
    /// Their name, as a reader would write it.
    pub who: String,
    /// "walks up to Wren, slowly": what they do, and then how.
    pub does: String,
    pub craft: Craft,
    /// The words of a spoken line.
    pub line: Option<String>,
    /// The scene's clock. A thing that is done at once has no end.
    pub start: f32,
    pub end: Option<f32>,
}

impl Deed {
    /// With the seconds of the finished film, for somebody who looks at a take.
    pub(crate) fn timed(&self, shot: &Shot, film: f32) -> String {
        // No earlier and no later than the shot.
        let at = |time: f32| clock(time.clamp(shot.from, shot.from + shot.seconds) - shot.from + film);
        let when = self.end.map_or_else(
            || format!("At {} seconds", at(self.start)),
            |end| format!("From {} to {} seconds", at(self.start), at(end)),
        );
        format!("{when} {} {}{}", self.who, self.does, stop(&self.does))
    }
}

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
                Action::Pose { pose, on, .. } if start < shot.from - 0.5 && shown.contains(&person.id) => {
                    let on = on.as_ref().map_or_else(String::new, |prop| format!(" on the {}", owned(scene, prop)));
                    let how = action.told().filter(|_| carried.is_none());
                    let how = how.map_or_else(String::new, |how| format!(", {how}"));
                    Some(format!("{}{on}{how}", rests(*pose)))
                }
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
            let craft = Craft::of(action);
            deeds.extend(does.map(|does| Deed { who: named(&person.id), does, craft, line, start, end }));
        }
    }
    once(stage, &mut deeds);
    deeds.sort_by(|a, b| a.start.max(shot.from).total_cmp(&b.start.max(shot.from)));
    deeds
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
        Action::Say { line, .. } => {
            let how = how.map_or_else(String::new, |how| format!(", {how}"));
            return Some(format!("says{how}: \"{line}\""));
        }
        Action::Walk { to, pace: Pace::Run, start, end, .. } if corner(person, *start, *to).is_some() => {
            let way = corner(person, *start, *to).unwrap_or_default();
            format!("takes the corner to the {way} and runs on{}", goal(stage, person, Vec2::from(*to), *end))
        }
        Action::Stunt { stunt, .. } => tumbles(*stunt).to_owned(),
        Action::Walk { to, pace, end, .. } => format!("{}{}", goes(*pace), goal(stage, person, Vec2::from(*to), *end)),
        Action::Reach { at, spot, hand, .. } => {
            format!("puts the {} hand on {}", side(*hand), spot_of(scene, at, *spot))
        }
        Action::Open { prop, .. } => format!("swings the {} open by hand", plain(prop)),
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
    let people = scene.cast.iter().filter(|person| person.id != walker.id);
    let people = people.filter_map(|person| Some((person.id.as_str(), stage.place(&person.id, end)?.distance(to))));
    let props = scene.props.iter().filter(|prop| prop.look.is_some() && prop.size[2] > 0.3 && prop.size[0] < 2.5);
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

const fn side(hand: Hand) -> &'static str {
    match hand {
        Hand::Left => "left",
        Hand::Right => "right",
    }
}

fn spot_of(scene: &Scene, at: &str, spot: Spot) -> String {
    if !scene.cast.iter().any(|person| person.id == at) {
        return format!("the {}", plain(at));
    }
    let spot = match spot {
        Spot::Head => "head",
        Spot::Shoulder => "shoulder",
        Spot::Chest => "chest",
        Spot::Waist => "waist",
        Spot::Hand => "hand",
    };
    format!("the {spot} of {}", named(at))
}

/// A walk that starts where the last one ended, in this shot.
fn goes_on(next: &Action, end: f32, last: f32) -> bool {
    matches!(next, Action::Walk { start, .. } if (start - end).abs() < 0.3 && *start < last)
}

#[cfg(test)]
mod tests {
    use underpaint_motion::Stage;
    use underpaint_schema::{Action, from_json};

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
