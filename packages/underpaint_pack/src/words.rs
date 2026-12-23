//! The prompt. Each reference gets one job, and each second of the film gets a sentence.

use glam::Vec2;
use underpaint_draw::COLOURS;
use underpaint_facts::{Seen, metres, seen};
use underpaint_motion::Stage;
use underpaint_schema::{Action, Angle, Hand, Move, Operator, Pace, Pose, Scene, Shot, Side, Size, Spot};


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
    // What nobody described is part of the place, and a long prompt is followed less well.
    for prop in scene.props.iter().filter(|prop| prop.look.is_some() || prop.image.is_some()) {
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
    lines.push("Every other grey block is a wall, a floor or a piece of furniture that belongs to this place.".to_owned());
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
    let at = |share: f32| -> Vec<Seen> {
        let all = seen(stage, shot, shot.seconds.mul_add(share, shot.from));
        all.into_iter().filter(|one| one.person).collect()
    };
    let (first, last) = (at(0.05), at(0.95));
    lines.push(format!("In the picture, from left to right: {}.", people(&first)));
    let same = first.len() == last.len() && first.iter().zip(&last).all(|(a, b)| a.like(b));
    if !same {
        lines.push(format!("At the end of the shot: {}.", people(&last)));
    }
    lines.extend(deeds(stage, shot, start));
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
fn deeds(stage: &Stage<'_>, shot: &Shot, start: f32) -> Vec<String> {
    let end = shot.from + shot.seconds;
    let clocked = |time: f32| clock(time.clamp(shot.from, end) - shot.from + start);
    let within = |time: f32| (shot.from..end).contains(&time);
    let scene = stage.scene();
    let has = |who: &str, with: Hand, time: f32| {
        stage.held().find(|held| held.who == who && held.hand == with && (held.start..held.end).contains(&time))
    };
    // Each with its second, so that the words come in the order in which things happen.
    let mut deeds: Vec<(f32, String)> = Vec::new();
    for held in stage.held().filter(|held| held.start < end && held.end > shot.from + 0.05) {
        let since = held.start.max(shot.from);
        let when = if held.start > shot.from { format!("After {} seconds ", clocked(since)) } else { String::new() };
        deeds.push((since, format!("{when}{} holds the {} in the {} hand.", named(held.who), plain(held.prop), side(held.hand))));
    }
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
                        deeds.push((*begins, format!("From {first} to {last} seconds {name} {} {way}.", goes(*pace))));
                    }
                }
                Action::Look { at, start: begins } if within(*begins) => {
                    deeds.push((*begins, format!("At {} seconds {name} turns to look at {}.", clocked(*begins), subject(scene, at))));
                }
                Action::Reach { at, spot, hand, start: begins, end: stops } if *begins < end && *stops > shot.from => {
                    let (first, last) = (clocked(*begins), clocked(*stops));
                    let on = spot_of(scene, at, *spot);
                    deeds.push((*begins, format!("From {first} to {last} seconds {name}'s {} hand rests on {on}.", side(*hand))));
                }
                Action::Strike { at, spot, hand, start: begins } if within(*begins) => {
                    let on = spot_of(scene, at, *spot);
                    let with = has(&person.id, *hand, *begins)
                        .map_or_else(|| format!("the {} hand", side(*hand)), |held| format!("the {}", plain(held.prop)));
                    deeds.push((*begins, format!("At exactly {} seconds {name} hits {on} with {with}, and the blow lands.", clocked(*begins))));
                }
                Action::Give { prop, to, start: begins, .. } if within(*begins) => deeds.push((
                    *begins,
                    format!(
                        "At {} seconds {name} puts the {} into the hand of {}, and lets go.",
                        clocked(*begins),
                        plain(prop),
                        named(to)
                    ),
                )),
                Action::Open { prop, start: begins, end: stops, .. } if *begins < end && *stops > shot.from => {
                    let (first, last) = (clocked(*begins), clocked(*stops));
                    deeds.push((*begins, format!("From {first} to {last} seconds {name} swings the {} open by hand.", plain(prop))));
                }
                Action::Pose { pose, on, start: begins, .. } if within(*begins) => {
                    let on = on.as_ref().map_or_else(String::new, |prop| format!(" on the {}", plain(prop)));
                    deeds.push((*begins, format!("At {} seconds {name} {}{on}.", clocked(*begins), poses(*pose))));
                }
                Action::Turn { start: begins, .. } if within(*begins) => {
                    deeds.push((*begins, format!("At {} seconds {name} turns round.", clocked(*begins))));
                }
                Action::Say { line, start: begins, end: stops } if *begins < end && *stops > shot.from => {
                    let (first, last) = (clocked(*begins), clocked(*stops));
                    deeds.push((*begins, format!("From {first} to {last} seconds {name} says: \"{line}\"")));
                }
                _ => {}
            }
        }
    }
    deeds.sort_by(|a, b| a.0.total_cmp(&b.0));
    deeds.into_iter().map(|(_, words)| words).collect()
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
fn clock(time: f32) -> String {
    let text = format!("{time:.1}");
    text.strip_suffix(".0").filter(|whole| *whole != "1").map_or_else(|| text.clone(), str::to_owned)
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
