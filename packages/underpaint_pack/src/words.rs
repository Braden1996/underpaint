//! The prompt. Each reference gets one job, and each second of the film gets a sentence.

use glam::Vec2;
use underpaint_draw::COLOURS;
use underpaint_motion::Stage;
use underpaint_schema::{Action, Angle, Hand, Move, Operator, Pace, Performer, Pose, Scene, Shot, Side, Size, Spot};

use crate::seen::{Seen, metres, seen};

pub(crate) fn prompt(scene: &Scene, pictures: &[(Option<&str>, &str)], blurred: bool) -> String {
    let mut parts = Vec::new();
    if let Some(look) = &scene.look {
        parts.push(sentence(look));
    }
    parts.push(references(scene, pictures, blurred));
    let stage = Stage::new(scene);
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
    parts.join("\n\n") + "\n"
}

fn references(scene: &Scene, pictures: &[(Option<&str>, &str)], blurred: bool) -> String {
    let more = if blurred { " or its blur" } else { "" };
    let mut lines = vec![format!(
        "Video 1 is a rough blocking film with plain clay figures. Take from it only the camera positions, the camera \
         moves, the cuts, the timing, the places and the body movements. Never copy its look: not its plain bodies, its \
         flat colours, its grey surfaces, the lines on its floor{more}."
    )];
    let picture = |who: Option<&str>| pictures.iter().position(|(owner, _)| *owner == who).map(|index| index + 1);
    for (index, person) in scene.cast.iter().enumerate() {
        let colour = COLOURS.get(index).map_or("grey", |(name, _)| *name);
        let name = named(&person.id);
        let mut line = format!("The {colour} figure in video 1 is {name}, {:.2} metres tall.", person.height);
        if let Some(look) = &person.look {
            line += &format!(" {}", sentence(look));
        }
        if let Some(number) = picture(Some(&person.id)) {
            line += &format!(" Image {number} shows the face, body and clothes of {name}, not the distance or the pose.");
        }
        lines.push(line);
    }
    for prop in &scene.props {
        let name = plain(&prop.id);
        let mut line = format!("The grey block that stands for \"{name}\" is {} high.", size(prop.size[2]));
        if let Some(look) = &prop.look {
            line += &format!(" {}", sentence(look));
        }
        if let Some(number) = picture(Some(&prop.id)) {
            line += &format!(" Image {number} shows how it looks.");
        }
        lines.push(line);
    }
    if let Some(number) = picture(None) {
        lines.push(format!("Image {number} shows the place, the light and the style of the whole film."));
    }
    lines.join("\n")
}

fn describe(stage: &Stage<'_>, shot: &Shot, number: usize, start: f32) -> String {
    let mut lines = vec![format!(
        "SHOT {number}, {} to {} seconds: {} of {}{}, {}, {:.0} mm lens. {}",
        clock(start),
        clock(start + shot.seconds),
        framing(shot.size),
        subject(stage.scene(), &shot.of),
        place(shot),
        height(shot.angle),
        shot.lens,
        camera(shot),
    )];
    let (first, last) = (seen(stage, shot, 0.05), seen(stage, shot, 0.95));
    lines.push(format!("In the picture, from left to right: {}.", people(&first)));
    let same = first.len() == last.len() && first.iter().zip(&last).all(|(a, b)| a.like(b));
    if !same {
        lines.push(format!("At the end of the shot: {}.", people(&last)));
    }
    lines.extend(deeds(stage.scene(), shot, start));
    if let Some(story) = &shot.story {
        lines.push(sentence(story));
    }
    lines.join(" ")
}

fn people(seen: &[Seen]) -> String {
    if seen.is_empty() {
        return "nobody".to_owned();
    }
    seen.iter().map(|one| format!("{} {}", named(&one.name), one.words())).collect::<Vec<_>>().join("; ")
}

/// What people do during the shot, on the clock of the film.
fn deeds(scene: &Scene, shot: &Shot, start: f32) -> Vec<String> {
    let end = shot.from + shot.seconds;
    let clocked = |time: f32| clock(time.clamp(shot.from, end) - shot.from + start);
    let within = |time: f32| (shot.from..end).contains(&time);
    let mut deeds = Vec::new();
    for person in &scene.cast {
        let name = named(&person.id);
        let mut from = person.at;
        for action in &person.actions {
            match action {
                Action::Walk { to, pace, start: begins, end: stops } => {
                    let far = Vec2::from(*to).distance(Vec2::from(from));
                    from = *to;
                    if *begins < end && *stops > shot.from {
                        let share = (stops.min(end) - begins.max(shot.from)) / (stops - begins).max(1e-3);
                        let way = metres(far * share);
                        let (first, last) = (clocked(*begins), clocked(*stops));
                        deeds.push(format!("From {first} to {last} seconds {name} {} {way}.", goes(*pace)));
                    }
                }
                Action::Look { at, start: begins } if within(*begins) => {
                    deeds.push(format!("At {} seconds {name} turns to look at {}.", clocked(*begins), subject(scene, at)));
                }
                Action::Hold { prop, hand, start: begins, end: stops, .. } if *begins < end && *stops > shot.from => {
                    deeds.push(format!("{name} holds the {} in the {} hand.", plain(prop), side(*hand)));
                }
                Action::Reach { at, spot, hand, start: begins, end: stops } if *begins < end && *stops > shot.from => {
                    let (first, last) = (clocked(*begins), clocked(*stops));
                    let on = spot_of(scene, at, *spot);
                    deeds.push(format!("From {first} to {last} seconds {name}'s {} hand rests on {on}.", side(*hand)));
                }
                Action::Strike { at, spot, hand, start: begins } if within(*begins) => {
                    let on = spot_of(scene, at, *spot);
                    let with = scene_held(person, *hand, *begins)
                        .map_or_else(|| format!("the {} hand", side(*hand)), |prop| format!("the {}", plain(prop)));
                    deeds.push(format!("At exactly {} seconds {name} hits {on} with {with}, and the blow lands.", clocked(*begins)));
                }
                Action::Give { prop, to, start: begins, .. } if within(*begins) => deeds.push(format!(
                    "At {} seconds {name} puts the {} into the hand of {}, and lets go.",
                    clocked(*begins),
                    plain(prop),
                    named(to)
                )),
                Action::Open { prop, start: begins, end: stops, .. } if *begins < end && *stops > shot.from => {
                    let (first, last) = (clocked(*begins), clocked(*stops));
                    deeds.push(format!("From {first} to {last} seconds {name} swings the {} open by hand.", plain(prop)));
                }
                Action::Pose { pose, on, start: begins, .. } if within(*begins) => {
                    let on = on.as_ref().map_or_else(String::new, |prop| format!(" on the {}", plain(prop)));
                    deeds.push(format!("At {} seconds {name} {}{on}.", clocked(*begins), poses(*pose)));
                }
                Action::Turn { start: begins, .. } if within(*begins) => {
                    deeds.push(format!("At {} seconds {name} turns round.", clocked(*begins)));
                }
                Action::Say { line, start: begins, end: stops } if *begins < end && *stops > shot.from => {
                    let (first, last) = (clocked(*begins), clocked(*stops));
                    deeds.push(format!("From {first} to {last} seconds {name} says: \"{line}\"."));
                }
                _ => {}
            }
        }
    }
    deeds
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

fn scene_held(person: &Performer, with: Hand, time: f32) -> Option<&str> {
    person.actions.iter().find_map(|action| match action {
        Action::Hold { prop, hand, start, end, .. } if *hand == with && *start <= time && time < *end => {
            Some(prop.as_str())
        }
        _ => None,
    })
}

const fn poses(pose: Pose) -> &'static str {
    match pose {
        Pose::Bow => "bows",
        Pose::Crouch => "crouches down",
        Pose::Kneel => "goes down on both knees",
        Pose::Sit => "sits down",
        Pose::Lie => "falls and lies on their back",
    }
}

const fn goes(pace: Pace) -> &'static str {
    match pace {
        Pace::Stroll => "strolls",
        Pace::Walk => "walks",
        Pace::Run => "runs",
    }
}

const fn framing(size: Size) -> &'static str {
    match size {
        Size::Establishing => "an establishing shot, small people in a large place,",
        Size::Wide => "a wide shot, the whole body with much space round it,",
        Size::Full => "a full shot, head to feet,",
        Size::MediumFull => "a medium full shot, from the thighs up,",
        Size::Medium => "a medium shot, from the waist up,",
        Size::MediumClose => "a medium close-up, from the chest up,",
        Size::Close => "a close-up",
        Size::ExtremeClose => "an extreme close-up",
    }
}

fn place(shot: &Shot) -> String {
    if let Some(name) = &shot.over {
        return format!(" over the shoulder of {}", named(name));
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

/// Seconds without zeros that say nothing: 7.5, and 10.
fn clock(time: f32) -> String {
    let text = format!("{time:.1}");
    text.strip_suffix(".0").map_or_else(|| text.clone(), str::to_owned)
}

fn size(metres: f32) -> String {
    if metres < 1.0 { format!("{:.0} centimetres", metres * 100.0) } else { format!("{metres:.1} metres") }
}

/// A person by name, and a thing with its article.
fn subject(scene: &Scene, id: &str) -> String {
    if scene.cast.iter().any(|person| person.id == id) { named(id) } else { format!("the {}", plain(id)) }
}

fn plain(id: &str) -> String {
    id.replace('-', " ")
}

fn named(id: &str) -> String {
    let word = plain(id);
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

fn sentence(text: &str) -> String {
    let text = text.trim();
    if text.ends_with(['.', '!', '?']) { text.to_owned() } else { format!("{text}.") }
}
