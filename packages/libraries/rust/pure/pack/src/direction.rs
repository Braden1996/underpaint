//! The compact instructions for a directed scene. Each shot inherits only the promises in force there.

use block_in_draw::Guide;
use block_in_schema::{Action, Direction, Grip, Scene, Shot};

use crate::trim::Line;
use crate::words::{capital, clock, colour, named, plain, shade};

pub(crate) fn rehearsal(scene: &Scene, guide: Guide) -> String {
    let mut lines = vec![
        "Video 1 sets camera, cuts, timing, scale and positions. Replace placeholders. Follow acting directions and appearance references.".to_owned(),
    ];
    for (index, person) in scene.cast.iter().enumerate() {
        lines.push(format!("{} represents {}.", capital(colour(index)), named(&person.id)));
    }
    for prop in &scene.props {
        if guide == Guide::Plain
            && let Some(tint) = prop.guide.iter().flatten().find_map(|f| f.colour)
        {
            lines.push(format!("{} represents the {}.", capital(shade(tint)), plain(&prop.id)));
        }
    }
    if scene.direction.iter().any(|d| matches!(d, Direction::Fixed { .. })) {
        let fixed = scene
            .direction
            .iter()
            .filter_map(|d| {
                let Direction::Fixed { what, .. } = d else { return None };
                Some(plain(what))
            })
            .collect::<Vec<_>>();
        lines.push(format!("Preserve physical scale across cuts for the {}.", crate::words::list(&fixed)));
    }
    lines.join(" ")
}

pub(crate) fn notes(scene: &Scene, shot: &Shot, film: f32) -> Vec<Line> {
    let mut lines = Vec::new();
    let last = shot.from + shot.seconds;
    let inside = |time: f32| (shot.from..last).contains(&time);
    let at = |time: f32| clock(film + (time - shot.from));
    for cue in &scene.direction {
        let note = match cue {
            Direction::Carry { who, what, start, end, .. } if *start < last && *end > shot.from => {
                let (name, item) = (named(who), plain(what));
                let arm = scene.cast.iter().find(|p| p.id == *who).and_then(|p| {
                    p.actions.iter().find_map(|action| {
                        let Action::Hold { prop, hand, grip: Grip::Tuck, start: from, end: to, .. } = action else {
                            return None;
                        };
                        (prop == what && *from <= start.max(shot.from) && *to >= end.min(last))
                            .then(|| crate::deeds::side(*hand))
                    })
                });
                let how = arm.map_or_else(String::new, |side| format!(" tucked under the {side} arm"));
                let until = if inside(*end) { format!(" until {}s", at(*end)) } else { String::new() };
                format!("{name} carries the {item}{how}{until}.")
            }
            Direction::RunThrough { who, cause } => {
                let Some(event) = scene.causes.iter().find(|e| e.id == *cause && inside(e.at)) else { continue };
                format!("{} stays in full stride through {}s.", named(who), at(event.at))
            }
            Direction::Support { who, on, start, end } if inside(*start) && *end > shot.from => {
                format!("{} keeps weight on the {}.", named(who), plain(on))
            }
            Direction::OnCamera { who } => {
                let speaks = scene
                    .cast
                    .iter()
                    .filter(|person| person.id == *who)
                    .flat_map(|p| &p.actions)
                    .any(|a| matches!(a, Action::Say{start,end,..} if *start<last && *end>shot.from));
                if !speaks {
                    continue;
                }
                format!("Show {}'s mouth clearly.", named(who))
            }
            Direction::Support { .. }
            | Direction::Carry { .. }
            | Direction::Assist { .. }
            | Direction::Cast { .. }
            | Direction::Fixed { .. } => continue,
        };
        lines.push(Line::always(note));
    }
    lines
}
