//! The prompt. Each reference gets one job, and each second of the film gets a sentence.

use underpaint_draw::{COLOURS, Guide};
use underpaint_facts::{Seen, seen};
use underpaint_motion::Stage;
use underpaint_schema::{Angle, Manner, Move, Operator, Prop, Scene, Shape, Shot, Side, Size};

use crate::deeds::deeds;

pub(crate) fn prompt(scene: &Scene, pictures: &[(Option<&str>, &str)], guide: Guide) -> String {
    let mut parts = Vec::new();
    if let Some(look) = &scene.look {
        parts.push(sentence(look));
    }
    let stage = Stage::new(scene);
    parts.push(references(&stage, pictures, guide));
    let mut start = 0.0;
    for (index, shot) in scene.shots.iter().enumerate() {
        parts.push(describe(&stage, shot, index + 1, start));
        start += shot.seconds;
    }
    let cuts = match scene.shots.len() {
        1 => "One single shot with no cuts.".to_owned(),
        shots => format!("{shots} shots with hard cuts, at exactly the times given."),
    };
    parts.push(format!(
        "{cuts} People move with real weight: heels land, knees bend, cloth and hair follow late. Everybody keeps the \
         same face, clothes and size in every shot. Nobody is in the film but the people named here. No text, no \
         labels, no black bars."
    ));
    let words = parts.join("\n\n") + "\n";
    if guide == Guide::Shapes { words.replace(" figure", " shape") } else { words }
}

fn references(stage: &Stage<'_>, pictures: &[(Option<&str>, &str)], guide: Guide) -> String {
    let scene = stage.scene();
    let more = if guide == Guide::Blurred { " or its blur" } else { "" };
    let mut lines = vec![format!(
        "Video 1 is a rough blocking film with plain clay figures. Take from it only the camera positions, the camera \
         moves, the cuts, the timing, the places and the body movements. Never copy its look: not its plain bodies, its \
         flat colours, its grey surfaces, the lines on its floor{more}."
    )];
    if guide == Guide::Shapes {
        lines = vec![
            "Video 1 is a rough blocking film made of simple solids. Take from it only the camera positions, the camera \
             moves, the cuts, the timing, and where everybody and everything is. A tall coloured shape with a ball on top \
             stands for a person. It glides and has no arms or legs: never copy that. The people are real actors who walk, \
             turn, reach and breathe naturally, with loose arms and with weight on their heels. Never copy the look of the \
             solids: not their flat colours, their grey surfaces or the lines on the floor."
                .to_owned(),
        ];
    }
    let picture = |who: Option<&str>| pictures.iter().position(|(owner, _)| *owner == who).map(|index| index + 1);
    for (index, person) in scene.cast.iter().enumerate() {
        let colour = colour(index);
        let name = named(&person.id);
        let mut line = format!("The {colour} figure in video 1 is {name}, {:.2} metres tall.", person.height);
        if let Some(look) = &person.look {
            line.extend([" ", &sentence(look)]);
        }
        if let Some(way) = carries(person.manner) {
            line.extend([" ", &name, " ", way, "."]);
        }
        if let Some(number) = picture(Some(&person.id)) {
            let of = "shows the face, body and clothes of";
            line.extend([" Image ", &number.to_string(), " ", of, " ", &name, ", not the distance or the pose."]);
        }
        lines.push(line);
    }
    // What nobody described is part of the place. What no shot shows is left out, because the model
    // then puts it somewhere.
    let shown = |prop: &&Prop| {
        let times = scene.shots.iter().flat_map(|shot| [0.05, 0.5, 0.95].map(|share| (shot, share)));
        times.into_iter().any(|(shot, share)| described(stage, shot, share).iter().any(|one| one.name == prop.id))
    };
    for prop in scene.props.iter().filter(shown) {
        let name = plain(&prop.id);
        let high = size(prop.size[2]);
        let shape = shape(prop.shape);
        // The top of a table is thin, and still at the height of a table.
        let mut line = if prop.lift > 0.0 {
            let top = size(prop.lift + prop.size[2]);
            format!("The grey {shape} that stands for \"{name}\" has its top {top} above the floor.")
        } else {
            format!("The grey {shape} that stands for \"{name}\" is {high} high.")
        };
        if let Some(look) = &prop.look {
            line.extend([" ", &sentence(look)]);
        }
        if let Some(number) = picture(Some(&prop.id)) {
            line.extend([" Image ", &number.to_string(), " shows how it looks."]);
        }
        lines.push(line);
    }
    lines.push(
        "Every other grey shape is a wall, a floor or a piece of furniture that belongs to this place.".to_owned(),
    );
    if let Some(number) = picture(None) {
        lines.push(format!("Image {number} shows the place, the light and the style of the whole film."));
    }
    lines.join("\n")
}

fn describe(stage: &Stage<'_>, shot: &Shot, number: usize, start: f32) -> String {
    let person = stage.scene().cast.iter().any(|person| person.id == shot.of);
    let mut lines = vec![format!(
        "SHOT {number}, {} to {} seconds: {} of {}{}, {}, {:.0} mm lens. {}",
        clock(start),
        clock(start + shot.seconds),
        framing(shot.size, person),
        subject(stage.scene(), &shot.of),
        place(shot, person),
        height(shot.angle),
        shot.lens,
        camera(shot),
    )];
    let (first, last) = (visible(stage, shot, 0.05), visible(stage, shot, 0.95));
    lines.push(format!("In the picture, from left to right: {}.", people(stage.scene(), &first)));
    let same = first.len() == last.len() && first.iter().zip(&last).all(|(a, b)| a.like(b));
    if !same {
        lines.push(format!("At the end of the shot: {}.", people(stage.scene(), &last)));
    }
    lines.extend(faceless(stage.scene(), &first, &last));
    let around: Vec<String> = described(stage, shot, 0.05)
        .iter()
        .filter(|one| one.name != shot.of)
        .map(|one| format!("the {} {}", plain(&one.name), one.words()))
        .collect();
    if !around.is_empty() {
        lines.push(format!("Round them: {}.", around.join("; ")));
    }
    lines.extend(deeds(stage, shot, start));
    if let Some(story) = &shot.story {
        lines.push(sentence(story));
    }
    lines.join(" ")
}

/// The people in the picture, after this share of the shot.
pub(crate) fn visible(stage: &Stage<'_>, shot: &Shot, share: f32) -> Vec<Seen> {
    let all = seen(stage, shot, shot.seconds.mul_add(share, shot.from));
    all.into_iter().filter(|one| one.person).collect()
}

/// The things with a look of their own that a viewer would notice, after this share of the shot.
fn described(stage: &Stage<'_>, shot: &Shot, share: f32) -> Vec<Seen> {
    let props = &stage.scene().props;
    let told = |one: &Seen| {
        let prop = props.iter().find(|prop| prop.id == one.name);
        prop.is_some_and(|prop| prop.look.is_some() || prop.image.is_some())
    };
    let all = seen(stage, shot, shot.seconds.mul_add(share, shot.from));
    all.into_iter().filter(|one| !one.person && one.shown > 0.2 && told(one)).collect()
}

/// With the colour in the film each time. In a close-up without faces nothing else says who is who.
pub(crate) fn people(scene: &Scene, seen: &[Seen]) -> String {
    if seen.is_empty() {
        return "nobody".to_owned();
    }
    let one = |one: &Seen| {
        let index = scene.cast.iter().position(|person| person.id == one.name).unwrap_or(usize::MAX);
        format!("{}, the {} figure, {}", named(&one.name), colour(index), one.words())
    };
    seen.iter().map(one).collect::<Vec<_>>().join("; ")
}

/// Who wears what, for a shot in which somebody's head is never seen. A model has put the wrong
/// clothes on both people of such a shot, also with the colours named.
fn faceless(scene: &Scene, first: &[Seen], last: &[Seen]) -> Option<String> {
    let all: Vec<&Seen> = first.iter().chain(last).collect();
    let seen = |name: &str| all.iter().any(|one| one.name == name);
    let headless = |name: &str| seen(name) && all.iter().all(|one| one.name != name || one.turned.is_none());
    let mut cast = scene.cast.iter().enumerate().filter(|(_, person)| seen(&person.id));
    if cast.clone().count() < 2 || !cast.any(|(_, person)| headless(&person.id)) {
        return None;
    }
    let shown = scene.cast.iter().enumerate().filter(|(_, person)| seen(&person.id));
    let told = shown.filter_map(|(index, person)| {
        let look = person.look.as_deref()?.trim().trim_end_matches('.');
        Some(format!(
            "The arms, hands and clothes of the {} figure are those of {}: {look}.",
            colour(index),
            named(&person.id)
        ))
    });
    let told: Vec<String> = told.collect();
    (!told.is_empty()).then(|| told.join(" "))
}

/// How somebody carries themselves, in words.
const fn carries(manner: Manner) -> Option<&'static str> {
    match manner {
        Manner::Plain => None,
        Manner::Heavy => Some("moves broadly and slowly, as a big body does"),
        Manner::Hurried => Some("leans forward and takes quick steps"),
        Manner::Old => Some("is bent and takes short, careful steps"),
        Manner::Proud => Some("walks with the chest out and the head high"),
        Manner::Sad => Some("walks with the head down and the arms loose"),
        Manner::Angry => Some("moves hard and tense, in anger"),
        Manner::Drunk => Some("is drunk and unsteady, also when standing"),
        Manner::Limping => Some("limps and spares the left leg"),
    }
}

fn colour(person: usize) -> &'static str {
    COLOURS.get(person).map_or("grey", |(name, _)| *name)
}

const fn shape(shape: Shape) -> &'static str {
    match shape {
        Shape::Block => "block",
        Shape::Cylinder => "cylinder",
        Shape::Ball => "ball",
        Shape::Cone => "cone",
        Shape::Roof => "roof",
    }
}

/// The size in words. "From the chest up" means nothing for a letter.
const fn framing(size: Size, person: bool) -> &'static str {
    match (size, person) {
        (Size::Establishing, _) => "an establishing shot, small people in a large place,",
        (Size::Wide, true) => "a wide shot, the whole body with much space round it,",
        (Size::Wide, false) => "a wide shot",
        (Size::Full, true) => "a full shot, head to feet,",
        (Size::MediumFull, true) => "a medium full shot, from the thighs up,",
        (Size::Medium, true) => "a medium shot, from the waist up,",
        (Size::MediumClose, true) => "a medium close-up, from the chest up,",
        (Size::Full | Size::MediumFull | Size::Medium, false) => "a medium shot",
        (Size::MediumClose, false) | (Size::Close, _) => "a close-up",
        (Size::ExtremeClose, _) => "an extreme close-up",
    }
}

fn place(shot: &Shot, person: bool) -> String {
    if let Some(name) = &shot.over {
        return format!(" over the shoulder of {}", named(name));
    }
    if !person {
        // A thing has no left and right that a viewer knows.
        return String::new();
    }
    let side = match shot.side {
        Side::Front => "from the front",
        Side::FrontRight => "from the front, a little to their right",
        Side::Right => "from their right side",
        Side::BackRight => "from behind, a little to their right",
        Side::Behind => "from behind",
        Side::BackLeft => "from behind, a little to their left",
        Side::Left => "from their left side",
        Side::FrontLeft => "from the front, a little to their left",
    };
    format!(" {side}")
}

const fn height(angle: Angle) -> &'static str {
    match angle {
        Angle::GroundLevel => "camera at ground level",
        Angle::LowAngle => "low angle, looking up",
        Angle::EyeLevel => "eye level",
        Angle::HighAngle => "high angle, looking down",
        Angle::Overhead => "straight down from overhead",
        Angle::Dutch => "dutch angle, the horizon tilted",
    }
}

fn camera(shot: &Shot) -> String {
    let holds = match shot.operator {
        Operator::Locked => "The camera is locked and does not turn.",
        Operator::Tripod => "The camera stands on a tripod and turns gently after the subject.",
        Operator::Dolly => "The camera rolls smoothly along with the subject.",
        Operator::Steadicam => "The camera floats along with the subject.",
        Operator::Handheld => "The camera is handheld, with small natural shakes.",
    };
    let moves = shot.moves.iter().map(|one| match one {
        Move::PushIn => " It pushes in slowly.",
        Move::PullOut => " It pulls out slowly.",
        Move::OrbitLeft => " It orbits to the left round the subject.",
        Move::OrbitRight => " It orbits to the right round the subject.",
        Move::CraneUp => " It cranes up.",
        Move::CraneDown => " It cranes down.",
        Move::ZoomIn => " It zooms in.",
        Move::ZoomOut => " It zooms out.",
        Move::DollyZoom => " It makes a dolly zoom: the subject keeps its size while the background stretches.",
    });
    std::iter::once(holds).chain(moves).collect()
}

/// Seconds without zeros that say nothing: 7.5, and 10. One stays 1.0, because "1 seconds" is wrong.
pub(crate) fn clock(time: f32) -> String {
    let text = format!("{time:.1}");
    text.strip_suffix(".0").filter(|whole| *whole != "1").map_or_else(|| text.clone(), str::to_owned)
}

fn size(metres: f32) -> String {
    if metres < 1.0 { format!("{:.0} centimetres", metres * 100.0) } else { format!("{metres:.1} metres") }
}

/// A person by name, and a thing with its article.
pub(crate) fn subject(scene: &Scene, id: &str) -> String {
    if scene.cast.iter().any(|person| person.id == id) { named(id) } else { format!("the {}", plain(id)) }
}

pub(crate) fn plain(id: &str) -> String {
    id.replace('-', " ")
}

pub(crate) fn named(id: &str) -> String {
    let word = plain(id);
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

fn sentence(text: &str) -> String {
    let text = text.trim();
    if text.ends_with(['.', '!', '?']) { text.to_owned() } else { format!("{text}.") }
}
