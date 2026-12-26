//! The prompt. The guide film says where, when and from which side. The words say who these people
//! are and how they act, because a model that reads measurements films measurements.

use std::collections::BTreeSet;

use block_in_draw::Guide;
use block_in_facts::{Seen, seen};
use block_in_motion::Stage;
use block_in_schema::{Action, Angle, Move, Operator, Pace, Prop, Scene, Shot, Size};

use crate::Of;
use crate::deeds::deeds;
use crate::moments::told;
use crate::phrases::carries;
use crate::setting::{At, article, setting, states, walls};
use crate::soft::hidden;
use crate::trim::{Line, Part, lighter, tidy};
use crate::turning;
use crate::words::{capital, clock, colour, list, named, plain, sentence, subject, visible};

/// The words that go with the guide, and what they had no room for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub text: String,
    /// Each with its second of the film: "3.5 s: Blue looks at Red". The machine wrote them. Nothing of the script is here.
    pub left_out: Vec<String>,
}

pub(crate) fn prompt(scene: &Scene, pictures: &[(Of<'_>, &str)], guide: Guide, most: usize) -> Words {
    let stage = Stage::new(scene);
    let picture = |what: Of<'_>| pictures.iter().position(|(of, _)| *of == what).map(|index| index + 1);
    let parts = [role(&stage, guide), place(&stage, picture), cast(scene, picture)];
    let mut start = 0.0;
    let mut shots = Vec::new();
    for (index, shot) in scene.shots.iter().enumerate() {
        shots.push(Part::new(&stage, shot, index + 1, start, picture(Of::Shot(&shot.id))));
        start += shot.seconds;
    }
    // Nobody has to read seven times what a still camera does not do.
    for line in shots.iter_mut().skip(1).filter_map(|part| part.lines.first_mut()) {
        line.text = line.text.replace(STILL, "The camera stays where it is.");
    }
    let last = ending(scene);
    let mut left_out = Vec::new();
    loop {
        let told = shots.iter().map(Part::words).collect::<Vec<_>>().join("\n\nHARD CUT.\n\n");
        let all = parts.iter().cloned().chain([told, last.clone()]).filter(|part| !part.is_empty());
        let text = all.collect::<Vec<_>>().join("\n\n") + "\n";
        if text.split_whitespace().count() > most
            && let Some(gone) = lighter(&mut shots)
        {
            left_out.push(gone);
            continue;
        }
        return Words { text, left_out };
    }
}

/// What holds for the whole film, whoever is in it.
fn ending(scene: &Scene) -> String {
    let only = match scene.cast.len() {
        0 => "Nobody is in the film.",
        1 => "Only this one person.",
        _ if scene.cast.iter().any(|person| !person.outfits.is_empty()) => {
            "Only these people, with the same faces all the time, and other clothes only where the words change them."
        }
        _ => "Only these people, with the same faces and clothes in every shot.",
    };
    // A scene that asks for slow motion must not be told in the last line that there is none.
    let slow = scene.shots.iter().filter_map(|shot| shot.story.as_ref()).any(|story| story.contains("slow motion"));
    let pace = if slow { "Real time, except where a shot says slow motion." } else { "Real time, no slow motion." };
    let sprints = |action: &Action| matches!(action, Action::Walk { pace: Pace::Sprint, .. });
    let uneven = if scene.cast.iter().flat_map(|person| &person.actions).any(sprints) {
        " Whoever sprints runs for their life and never jogs: long driving strides, high knees, both feet off the ground between steps."
    } else if running(scene) >= RUN {
        " People run as people do: a long stride and then a short one, a shoulder that swings out for balance, a head that turns."
    } else {
        ""
    };
    format!(
        "{pace} Weight, breath and small unplanned movements the whole time; cloth and hands \
         follow late.{uneven} {only} The grey rehearsal never shows. No music, no subtitles, no black bars."
    )
}

impl<'a> Part<'a> {
    fn new(stage: &Stage<'_>, shot: &'a Shot, number: usize, start: f32, image: Option<usize>) -> Self {
        let deeds = tidy(deeds(stage, shot));
        Self {
            shot,
            start,
            lines: describe(stage, shot, number, start, image),
            deeds,
            hidden: crate::falls::happens(stage, shot).into_iter().chain(hidden(stage.scene(), shot)).collect(),
        }
    }

    /// The shot, and then what people do in it.
    fn words(&self) -> String {
        let mut all: Vec<String> = self.lines.iter().map(|line| line.text.clone()).collect();
        all.extend(told(self.shot, &self.deeds, &self.hidden, self.start));
        all.extend(self.shot.story.as_deref().map(sentence));
        all.join(" ")
    }
}

const STILL: &str = "The camera stays where it is, without a tilt or a pan.";

/// Seconds of running from which the prompt says that no two strides are alike. The guide goes on evenly, and a model
/// takes that for the way of the run.
const RUN: f32 = 3.0;

/// The most seconds that anybody runs in the scene.
fn running(scene: &Scene) -> f32 {
    let runs = scene.cast.iter().map(|person| {
        let runs = person.actions.iter().filter_map(|action| {
            let Action::Walk { pace, start, end, .. } = action else { return None };
            pace.runs().then_some(end - start)
        });
        runs.sum::<f32>()
    });
    runs.fold(0.0, f32::max)
}

/// What each shot shows and who does what in it, a paragraph for each. `film` is the second at which the scene starts.
pub fn shots(scene: &Scene, film: f32) -> Vec<String> {
    let stage = Stage::new(scene);
    let mut start = film;
    let told = scene.shots.iter().enumerate().map(|(index, shot)| {
        let words = Part::new(&stage, shot, index + 1, start, None).words();
        start += shot.seconds;
        words
    });
    told.collect()
}

/// What the model takes from the guide, and what it must not take.
fn role(stage: &Stage<'_>, guide: Guide) -> String {
    let scene = stage.scene();
    let mut start = 0.0;
    let mut cuts = Vec::new();
    for shot in &scene.shots {
        cuts.push(clock(start));
        start += shot.seconds;
    }
    let cuts = match cuts.get(1..).unwrap_or(&[]) {
        [] => String::new(),
        [one] => format!(", the cut at {one} seconds"),
        many => format!(", the cuts at {} seconds", list(many)),
    };
    if guide == Guide::Empty {
        return format!(
            "Video 1 is a rough grey rehearsal of an empty place. Take from it only the camera{cuts}, and the size of \
             the place. Nobody is in it yet. The people, and everything they do, come from the words below."
        );
    }
    let kind = if guide == Guide::Plain { "solid" } else { "figure" };
    let who = scene
        .cast
        .iter()
        .enumerate()
        .map(|(index, person)| format!("the {} {kind} for {}", colour(index), named(&person.id)));
    let who = capital(&list(&who.collect::<Vec<_>>())).replacen(" for ", " stands in for ", 1);
    let limbs = if guide == Guide::Plain { "without arms or legs, and never appear in the film" } else { "" };
    let copy =
        if guide == Guide::Plain { "" } else { ": do not copy their poses, their gestures or the way they move" };
    let stands = match scene.cast.len() {
        0 => String::new(),
        1 => format!(" {who}. It is a placeholder {limbs}{copy}.").replace("appear in", "appears in"),
        _ => format!(" {who}. They are placeholders {limbs}{copy}."),
    };
    let stands = stands.replace(" .", ".").replace(" :", ":");
    let stands = stands + &solids(scene, guide);
    let low = if guide == Guide::Plain { crate::room::rooms(scene) } else { String::new() };
    let soft = if guide == Guide::Jointed { String::new() } else { crate::soft::blurs(scene, guide) };
    let stands = stands + &low + &soft + &crate::falls::rule(stage, guide);
    let real = if scene.cast.is_empty() {
        ""
    } else {
        " How people move and act is all real, and comes from the words below."
    };
    format!(
        "Video 1 is a rough grey rehearsal. Take from it only the camera{cuts}, and where people stand and walk.{stands}{real}"
    )
}

/// The animals and the machines that are only solids in the plain guide.
fn solids(scene: &Scene, guide: Guide) -> String {
    let is_solid = |prop: &&Prop| prop.look.is_some() && prop.guide.as_ref().is_some_and(|forms| !forms.is_empty());
    let all: Vec<String> = scene.props.iter().filter(is_solid).map(|prop| format!("the {}", plain(&prop.id))).collect();
    match (guide, all.as_slice()) {
        (Guide::Jointed | Guide::Empty, _) | (_, []) => String::new(),
        (_, [one]) => {
            format!(" A plain solid shows where {one} is and which way it faces, and nothing of how it moves.")
        }
        (_, many) => {
            format!(
                " Plain solids show where {} are and which way they face, and nothing of how they move.",
                list(many)
            )
        }
    }
}

fn place(stage: &Stage<'_>, picture: impl Fn(Of<'_>) -> Option<usize>) -> String {
    let scene = stage.scene();
    let mut lines: Vec<String> = scene.look.as_deref().map(sentence).into_iter().collect();
    if let Some(number) = picture(Of::Place) {
        lines.push(format!("Image {number} is the place, with its light."));
    }
    if let Some(number) = picture(Of::Sky) {
        let own = scene.scenery.iter().any(|one| one.sky.is_some());
        lines.push(format!("Image {number} is the sky{}.", if own { " where no other is named" } else { "" }));
    }
    lines.extend(turning::places(scene, &picture));
    // What no shot shows is left out, because the model then puts it somewhere.
    let times = scene.shots.iter().flat_map(|shot| [0.05, 0.5, 0.95].map(|share| (shot, share)));
    let there: BTreeSet<String> = times
        .flat_map(|(shot, share)| seen(stage, shot, shot.seconds.mul_add(share, shot.from)))
        .filter(|one| one.shown > 0.2)
        .map(|one| one.name)
        .collect();
    // Each shot says which walls it has behind it.
    let walls = walls(stage);
    let shown = |prop: &&Prop| !walls.contains(&prop.id) && there.contains(&prop.id);
    let things = scene.props.iter().filter(|prop| prop.look.is_some() || prop.image.is_some()).filter(shown);
    let things: Vec<String> = things
        .map(|prop| {
            let look = prop.look.as_deref().map(|look| look.trim().trim_end_matches('.'));
            let look = look.map_or_else(|| format!("the {}", plain(&prop.id)), article);
            let does = prop.does.as_deref().map(|does| does.trim().trim_end_matches('.'));
            let look = does.map_or_else(|| look.clone(), |does| format!("{look}, which {does}"));
            picture(Of::One(&prop.id)).map_or_else(|| look.clone(), |number| format!("{look} (image {number})"))
        })
        .collect();
    // Two leaves of one door look the same, and are told once.
    let mut told: Vec<String> = Vec::new();
    for thing in things {
        if !told.contains(&thing) {
            told.push(thing);
        }
    }
    let things = told;
    if !things.is_empty() {
        lines.push(format!("In it: {}.", things.join("; ")));
    }
    lines.join(" ")
}

fn cast(scene: &Scene, picture: impl Fn(Of<'_>) -> Option<usize>) -> String {
    let one = scene.cast.iter().map(|person| {
        let name = named(&person.id);
        let mut line = match (picture(Of::One(&person.id)), picture(Of::Face(&person.id))) {
            (Some(whole), Some(face)) => format!("{name} is in image {whole}, with the face of image {face}"),
            (Some(image), None) | (None, Some(image)) => format!("{name} is in image {image}"),
            (None, None) => name.clone(),
        };
        if let Some(look) = &person.look {
            line.extend([": ", &sentence(look)]);
        } else {
            line.push('.');
        }
        line.push_str(&turning::later(scene, &person.id, &picture));
        if let Some(way) = carries(person.manner) {
            line.extend([" ", &name, " ", way, "."]);
        }
        line
    });
    one.collect::<Vec<_>>().join("\n")
}

/// Everything about a shot but the acting.
fn describe(stage: &Stage<'_>, shot: &Shot, number: usize, start: f32, image: Option<usize>) -> Vec<Line> {
    let scene = stage.scene();
    let person = scene.cast.iter().any(|person| person.id == shot.of);
    let of = if person { named(&shot.of) } else { format!("the {}", plain(&shot.of)) };
    let (first, last) = (visible(stage, shot, 0.05), visible(stage, shot, 0.95));
    let (size, holds) = framing(shot.size, person);
    let mut lines = vec![Line::always(format!(
        "SHOT {number}, {} to {} seconds. {size} of {of}{}{holds}{}{}. {}",
        clock(start),
        clock(start + shot.seconds),
        shot.over.as_ref().map_or_else(String::new, |name| format!(" over the shoulder of {}", named(name))),
        turned(&shot.of, &first, &last),
        if shot.path.is_empty() { height(shot.angle) } else { "" },
        camera(scene, shot),
    ))];
    lines.extend(turning::passing(scene, shot, start).into_iter().map(Line::always));
    lines.extend(places(&first, &last).map(Line::always));
    lines.extend(setting(stage, shot, At::Middle, image));
    lines.extend(faceless(scene, shot, &first, &last).map(Line::always));
    lines.extend(states(stage, shot).map(Line::always));
    lines
}

/// Who is on which side. A model that is not told swaps two people at a cut.
fn places(first: &[Seen], last: &[Seen]) -> Option<String> {
    let order = |all: &[Seen]| all.iter().map(|one| named(&one.name)).collect::<Vec<_>>();
    let sides = |names: &[String]| match names {
        [] | [_] => None,
        [left, right] => Some(format!("{left} is on the left and {right} on the right")),
        many => Some(format!("from left to right: {}", list(many))),
    };
    let (start, end) = (order(first), order(last));
    match (sides(&start), sides(&end)) {
        (Some(before), Some(after)) if start != end => Some(format!("{}. At the end, {after}.", capital(&before))),
        (Some(before), _) => Some(capital(&format!("{before}."))),
        (None, Some(after)) => Some(format!("At the end, {after}.")),
        (None, None) => None,
    }
}

/// Who wears what, for a shot in which somebody's head is never seen. A model has put the wrong
/// clothes on both people of such a shot.
fn faceless(scene: &Scene, shot: &Shot, first: &[Seen], last: &[Seen]) -> Option<String> {
    let all: Vec<&Seen> = first.iter().chain(last).collect();
    let shown = |name: &str| all.iter().any(|one| one.name == name);
    let headless = |name: &str| all.iter().all(|one| one.name != name || one.turned.is_none());
    let people: Vec<_> = scene.cast.iter().filter(|person| shown(&person.id)).collect();
    if people.len() < 2 || !people.iter().any(|person| headless(&person.id)) {
        return None;
    }
    let told = people.iter().filter(|person| headless(&person.id)).filter_map(|person| {
        let look = person.worn_at(shot.seconds.mul_add(0.5, shot.from)).look?.trim().trim_end_matches('.');
        Some(format!("The hands and sleeves of {} are those of: {look}.", named(&person.id)))
    });
    let told: Vec<String> = told.collect();
    (!told.is_empty()).then(|| told.join(" "))
}

/// The size, and what of a person it holds. "From the chest up" means nothing for a letter.
const fn framing(size: Size, person: bool) -> (&'static str, &'static str) {
    match (size, person) {
        (Size::Establishing, _) => ("Establishing shot", ", small in a large place"),
        (Size::Wide, _) => ("Wide shot", ""),
        (Size::Full, true) => ("Full shot", ", head to feet"),
        (Size::MediumFull, true) => ("Medium full shot", ", from the thighs up"),
        (Size::Medium, true) => ("Medium shot", ", from the waist up"),
        (Size::MediumClose, true) => ("Medium close-up", ", from the chest up"),
        (Size::Full | Size::MediumFull | Size::Medium, false) => ("Medium shot", ""),
        (Size::MediumClose, false) | (Size::Close, _) => ("Close-up", ""),
        (Size::ExtremeClose, _) => ("Extreme close-up", ""),
    }
}

/// From which side the subject is seen. This is measured, because somebody who turns is seen from two sides.
fn turned(of: &str, first: &[Seen], last: &[Seen]) -> String {
    let way = |all: &[Seen]| all.iter().find(|one| one.name == of).and_then(Seen::way);
    match (way(first), way(last)) {
        (Some(start), Some(end)) if start != end => format!(", first {start}, at the end {end}"),
        (Some(way), _) | (None, Some(way)) => format!(", {way}"),
        (None, None) => String::new(),
    }
}

const fn height(angle: Angle) -> &'static str {
    match angle {
        Angle::GroundLevel => ", camera at ground level",
        Angle::LowAngle => ", low angle, looking up",
        Angle::EyeLevel => "",
        Angle::HighAngle => ", high angle, looking down",
        Angle::Overhead => ", straight down from overhead",
        Angle::Dutch => ", dutch angle, the horizon tilted",
    }
}

fn camera(scene: &Scene, shot: &Shot) -> String {
    if !shot.path.is_empty() {
        return "The camera travels exactly the way of the rehearsal, in one unbroken move.".to_owned();
    }
    let has = |one: Move| shot.moves.contains(&one);
    if has(Move::Lead) || has(Move::Chase) {
        let way = if has(Move::Lead) { "runs backwards just ahead of" } else { "follows close behind" };
        let shakes = if shot.operator == Operator::Handheld { ", with small natural shakes" } else { "" };
        return format!(
            "The camera {way} {}, along the same way and round the same corners, in one unbroken move{shakes}.",
            subject(scene, &shot.of)
        );
    }
    let still = shot.moves.is_empty();
    let holds = match shot.operator {
        // One model starts a held shot on the hands and tilts up to the face when nobody forbids it.
        Operator::Locked | Operator::Tripod if still => STILL,
        Operator::Locked | Operator::Tripod => "The camera moves on its own, smoothly.",
        Operator::Dolly => "The camera rolls smoothly along.",
        Operator::Steadicam => "The camera drifts along.",
        Operator::Handheld => "The camera is handheld, with small natural shakes.",
    };
    let moves = shot.moves.iter().map(|one| match one {
        Move::PushIn => " It pushes in slowly.",
        Move::PullOut => " It pulls out slowly.",
        Move::OrbitLeft => " It orbits to the left.",
        Move::OrbitRight => " It orbits to the right.",
        Move::CraneUp => " It cranes up.",
        Move::CraneDown => " It cranes down.",
        Move::ZoomIn => " It zooms in.",
        Move::ZoomOut => " It zooms out.",
        Move::Lead | Move::Chase => "",
        Move::DollyZoom => " It makes a dolly zoom: the subject keeps its size while the background stretches.",
    });
    std::iter::once(holds).chain(moves).collect()
}
