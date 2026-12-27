//! A sustained response needs both a reason to cut and time for the face to register.
use std::collections::BTreeSet;

use block_in_facts::Occurrence;
use block_in_schema::{Action, Attention, Direction, Performer, Rhythm, Scene, Shot, Variation, Viewpoint};
use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Trigger {
    Look,
    Listener,
    Event,
}

#[derive(Clone, Copy)]
pub(super) struct Cue<'a> {
    pub visit: Occurrence,
    pub who: &'a str,
    pub toward: &'a str,
    pub cut: f32,
    pub trigger: Trigger,
}

pub(in crate::compare) fn continuous(scene: &Scene, visits: &[Occurrence]) -> bool {
    let mut ids = BTreeSet::new();
    visits.iter().all(|v| !v.repeat && ids.insert(&scene.shots[v.index].id))
        && visits.windows(2).all(|pair| (pair[0].until - pair[1].from).abs() < 0.0001)
}

fn available(scene: &Scene, shot: &Shot, visit: Occurrence) -> bool {
    let Some(rig) = &shot.rig else { return false };
    let id = Some(shot.id.as_str());
    if rig.partners().is_empty()
        || !rig.cues.is_empty()
        || rig.clock.is_some()
        || !shot.path.is_empty()
        || !shot.moves.is_empty()
        || !shot.events.is_empty()
        || !shot.without.is_empty()
        || shot.image.is_some()
        || shot.over.is_some()
        || !shot.allow.is_empty()
        || scene.expect.iter().any(|e| e.shot() == id)
        || scene.blurs.iter().any(|b| b.shot.as_deref() == id)
    {
        return false;
    }
    // Only suggest a new cut in an unmarked interval. A brief takes precedence.
    scene.film_language.as_ref().is_none_or(|l| {
        let p = &l.preferences;
        p.rhythm != Some(Rhythm::Hold)
            && p.variation != Some(Variation::Repeat)
            && p.attention.is_none_or(|a| a == Attention::Face)
            && p.viewpoint.is_none_or(|v| v == Viewpoint::Single)
            && !l.beats.iter().any(|b| b.from < visit.until && visit.from < b.until)
    })
}

/// A held look, a line directly addressed to the listener or an event they answer.
/// The words of the line, the acting and the story are never interpreted.
fn source<'a>(scene: &'a Scene, person: &'a Performer, start: f32, until: f32) -> Option<(&'a str, f32, Trigger)> {
    let near = |at: f32| (0.0..=0.6).contains(&(start - at));
    let look = person
        .actions
        .iter()
        .filter_map(|a| {
            let Action::Look { at, start, end, .. } = a else { return None };
            near(*start).then_some((at, *start, end))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((at, cut, end)) = look {
        return end.is_none_or(|t| t >= until).then_some((at, cut, Trigger::Look));
    }
    let lines = scene.cast.iter().flat_map(|speaker| {
        speaker.actions.iter().filter_map(move |a| {
            let Action::Say { to: Some(to), end, .. } = a else { return None };
            (*to == person.id && near(*end)).then_some((speaker.id.as_str(), *end, Trigger::Listener))
        })
    });
    // Let the event happen in the shared frame. Cut on the response.
    let events = scene
        .causes
        .iter()
        .filter(|e| near(e.at) && e.answers.contains(&person.id))
        .filter_map(|e| Some((e.of.as_deref()?, start, Trigger::Event)));
    let mut replies = lines.chain(events);
    let one = replies.next()?;
    replies.next().is_none().then_some(one)
}

fn quiet(scene: &Scene, cue: Cue<'_>, act: &Action) -> bool {
    let span = cue.cut..cue.visit.until;
    // Looks and handovers are instants. A line ending on the cut belongs to the setup.
    let overlaps = |start, end| if start < cue.cut { end > cue.cut } else { span.contains(&start) };
    if scene.causes.iter().any(|c| span.contains(&c.at))
        || scene.direction.iter().any(|d| match d {
            Direction::Carry { start, end, .. } | Direction::Support { start, end, .. } => overlaps(*start, *end),
            Direction::Fixed { .. }
            | Direction::RunThrough { .. }
            | Direction::Assist { .. }
            | Direction::OnCamera { .. }
            | Direction::Cast { .. } => false,
        })
    {
        return false;
    }
    scene.cast.iter().all(|person| {
        person.actions.iter().all(|action| {
            let (start, end) = action.time();
            if !overlaps(start, end) {
                return true;
            }
            match action {
                // Only the selected performance may continue, even if two have identical words.
                Action::Act { .. } => std::ptr::eq(action, act),
                Action::Look { at, .. } => at == cue.toward && (person.id != cue.who || start <= cue.cut),
                Action::Pose { .. } => start < span.start && end >= span.end,
                Action::Walk { .. }
                | Action::Turn { .. }
                | Action::Stunt { .. }
                | Action::Hold { .. }
                | Action::Give { .. }
                | Action::Reach { .. }
                | Action::Open { .. }
                | Action::Change { .. }
                | Action::Strike { .. }
                | Action::Say { .. } => false,
            }
        })
    })
}

pub(super) fn find(scene: &Scene, visit: Occurrence) -> Option<Cue<'_>> {
    let shot = &scene.shots[visit.index];
    if !available(scene, shot, visit) {
        return None;
    }
    let partners = shot.rig.as_ref()?.partners();
    let framed = |name: &str| shot.of == name || partners.iter().any(|id| id == name);
    let mut found = None;
    for person in scene.cast.iter().filter(|p| framed(&p.id)) {
        for action in &person.actions {
            let Action::Act { start, end, .. } = action else { continue };
            if *start < visit.from || end.min(visit.until) - start < 0.8 || visit.until - end > 0.6 {
                continue;
            }
            let Some((toward, cut, trigger)) = source(scene, person, *start, visit.until) else { continue };
            if !framed(toward) || toward == person.id || cut - visit.from < 0.8 || visit.until - cut < 1.0 {
                continue;
            }
            let cue = Cue { visit, who: &person.id, toward, cut, trigger };
            if !quiet(scene, cue, action) || found.is_some() {
                return None;
            }
            found = Some(cue);
        }
    }
    found
}
