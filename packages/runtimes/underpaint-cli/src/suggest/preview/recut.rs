//! Only the subjects displaced by a verified edit may leave the picture. All other
//! subjects retain their per-frame checks.
use std::collections::BTreeMap;

use block_in_motion::Stage;
use block_in_schema::{Action, Attention, Direction, Expect, FilmLanguage, Purpose, Rhythm, Scene, Shot};

use crate::Fault;
use crate::coverage::{Grid, Sample};

pub(super) struct Edit<'a> {
    scene: &'a Scene,
    recut: bool,
    inserts: BTreeMap<&'a str, &'a str>,
    change: Option<Change<'a>>,
}

#[derive(Clone, Copy)]
enum Change<'a> {
    Reaction { group: &'a str, single: &'a str },
    Dialogue { listener: &'a str, speaker: &'a str },
}

type Frame<'a> = (&'a Shot, f32, &'a Sample);

fn interval(shot: &Shot) -> (&str, u32, u32) {
    (&shot.id, shot.from.to_bits(), shot.seconds.to_bits())
}

impl<'a> Edit<'a> {
    pub(super) fn check(scene: &'a Scene, candidate: &'a Scene) -> Result<Self, Fault> {
        // Match the entire permitted split, including inherited shot-specific guide rules.
        if let Some(index) = block_in_language::reaction_split(scene, candidate) {
            let change = Change::Reaction { group: &scene.shots[index].id, single: &candidate.shots[index + 1].id };
            return Ok(Self { scene, recut: true, inserts: BTreeMap::new(), change: Some(change) });
        }
        if let Some(index) = block_in_language::dialogue_shift(scene, candidate) {
            let change = Change::Dialogue { listener: &scene.shots[index].id, speaker: &scene.shots[index + 1].id };
            return Ok(Self { scene, recut: true, inserts: BTreeMap::new(), change: Some(change) });
        }
        let mut same = candidate.clone();
        same.shots.clone_from(&scene.shots);
        if &same != scene {
            return Err("The performance, settings or promises changed. Leave them in the source.".into());
        }
        let recut = scene.shots.iter().map(interval).ne(candidate.shots.iter().map(interval));
        let mut inserts = BTreeMap::new();
        if recut {
            for shot in &scene.shots {
                let retained = candidate.shots.iter().find(|s| s.id == shot.id);
                if retained.is_some_and(|s| interval(s) == interval(shot)) {
                    continue;
                }
                if protected(scene, shot, retained) {
                    return Err(format!("{} carries a shot commitment. Keep the original interval.", shot.id).into());
                }
                if retained.is_none()
                    && let Some(person) = retire_to(scene, shot)
                {
                    inserts.insert(shot.id.as_str(), person);
                }
            }
        }
        Ok(Self { scene, recut, inserts, change: None })
    }

    /// Return the former subjects allowed to leave the picture in this frame alone.
    pub(super) fn guard<'s>(
        &self,
        grid: Grid<'_>,
        stage: &Stage<'_>,
        before: Frame<'s>,
        after: Frame<'_>,
    ) -> Result<Vec<&'s str>, Fault> {
        let (was, time, old) = before;
        let (now, at, new) = after;
        let language = self.scene.film_language.as_ref();
        if let Some(language) = language {
            concealment(language, before, after)?;
        }
        if !self.recut || was == now {
            return Ok(vec![]);
        }
        if let Some(Change::Dialogue { listener, speaker }) = self.change {
            if was.id == now.id {
                return Ok(vec![]);
            }
            if was.id == speaker && now.id == listener && clear_face(grid, stage, after) {
                return Ok(vec![&was.of]);
            }
            return Err(format!("The listener is unclear at {at:.3} s. Keep the original dialogue cut.").into());
        }
        if let Some(Change::Reaction { group, single }) = self.change
            && was.id == group
        {
            if now.id == group {
                // A shorter group shot frames from its new midpoint. Check every subject as usual.
                return Ok(vec![]);
            }
            if now.id == single {
                if !clear_face(grid, stage, after) {
                    return Err(format!("{}'s face is unclear at {at:.3} s. Keep the group shot.", now.of).into());
                }
                let partners = was.rig.iter().flat_map(block_in_schema::CameraRig::partners);
                return Ok(std::iter::once(&was.of)
                    .chain(partners)
                    .filter(|name| **name != now.of)
                    .map(String::as_str)
                    .collect());
            }
        }
        let held = language.is_some_and(|l| {
            l.beats.iter().any(|beat| {
                beat.preferences.rhythm.or(l.preferences.rhythm) == Some(Rhythm::Hold)
                    && beat.subject.as_deref() == Some(&now.of)
                    && now.from <= beat.from
                    && now.from + now.seconds >= beat.until
                    && (beat.from..beat.until).contains(&time)
                    && (beat.from..beat.until).contains(&at)
            })
        });
        if !held {
            if was.of != now.of || old.view != new.view || old.raster.ids != new.raster.ids {
                return Err(format!(
                    "The recut changes the view at {time:.3} s outside a marked hold. Keep the original join."
                )
                .into());
            }
            return Ok(vec![]);
        }
        if self.inserts.get(was.id.as_str()).copied() == Some(now.of.as_str())
            && !new.subjects.iter().any(|s| s.name == was.of)
        {
            if !new.subjects.iter().any(|s| s.name == now.of && s.visible_pixels > 0 && s.risks.is_empty()) {
                return Err(format!("{} is not clear at {at:.3} s. Keep the insert.", now.of).into());
            }
            return Ok(vec![&was.of]);
        }
        Ok(vec![])
    }
}

/// The guide must actually show the actor. The posed face checks also see the actor's own arm.
fn clear_face(grid: Grid<'_>, stage: &Stage<'_>, (shot, time, sample): Frame<'_>) -> bool {
    let Some(subject) = sample.subjects.iter().find(|s| s.name == shot.of) else { return false };
    let Some(actor) = sample.moment.people.iter().find(|p| p.id == shot.of) else { return false };
    subject.visible_pixels > 0
        && subject.risks.is_empty()
        && !crate::landmarks::blocked(&sample.view, grid.width, grid.height, &sample.raster, actor, subject.owner)
        && block_in_facts::seen_of(stage, shot, time, |_| false).iter().any(|s| s.name == shot.of && s.shows_face(1.0))
}

fn protected(scene: &Scene, shot: &Shot, retained: Option<&Shot>) -> bool {
    let id = Some(shot.id.as_str());
    block_in_language::recut_constraint(scene, shot).is_some()
        || (scene.expect.iter().any(|e| e.shot() == id && matches!(e, Expect::ShowsFace { .. }))
            && !retained.is_some_and(|s| s.from <= shot.from && s.from + s.seconds >= shot.from + shot.seconds))
}

/// A static cutaway between views of the same person. Do not retire a prop involved in an
/// interaction, a timed event, a second beat or a promise, even if it has no shot-scoped rule.
fn retire_to<'a>(scene: &'a Scene, shot: &Shot) -> Option<&'a str> {
    let name = shot.of.as_str();
    let prop = scene.props.iter().find(|p| p.id == name)?;
    if prop.on.is_some() || !prop.moves.is_empty() || prop.body.is_some() {
        return None;
    }
    let [left, _, right] = scene.shots.windows(3).find(|v| v[1].id == shot.id)? else { return None };
    if left.of != right.of || !scene.cast.iter().any(|p| p.id == left.of) {
        return None;
    }
    if scene.expect.iter().any(|e| e.names().contains(&name))
        || scene.causes.iter().any(|cue| cue.of.as_deref() == Some(name))
        || scene.direction.iter().any(|d| match d {
            Direction::Fixed { what, .. } | Direction::Carry { what, .. } => what == name,
            Direction::Assist { edge, .. } => edge == name,
            Direction::Support { on, .. } => on == name,
            Direction::RunThrough { .. } | Direction::OnCamera { .. } | Direction::Cast { .. } => false,
        })
    {
        return None;
    }
    let l = scene.film_language.as_ref()?;
    let end = shot.from + shot.seconds;
    if !l.beats.iter().any(|beat| {
        beat.subject.as_deref() == Some(&left.of)
            && beat.preferences.rhythm.or(l.preferences.rhythm) == Some(Rhythm::Hold)
            && beat.from < shot.from
            && end < beat.until
    }) || l.beats.iter().any(|beat| beat.subject.as_deref() == Some(name))
    {
        return None;
    }
    let involved = scene.cast.iter().any(|person| {
        person.on.as_deref() == Some(name)
            || person.actions.iter().any(|action| match action {
                Action::Reach { at, .. } | Action::Strike { at, .. } | Action::Look { at, .. } => at == name,
                Action::Hold { prop, .. }
                | Action::Give { prop, .. }
                | Action::Open { prop, .. }
                | Action::Change { prop, .. }
                | Action::Pose { on: Some(prop), .. } => prop == name,
                Action::Walk { .. }
                | Action::Stunt { .. }
                | Action::Turn { .. }
                | Action::Pose { on: None, .. }
                | Action::Say { .. }
                | Action::Act { .. } => false,
            })
    });
    (!involved).then_some(left.of.as_str())
}

/// Include props outside the short list measured for general coverage. An ID in the native
/// sharp guide is positive evidence even if a sparse projected sample missed the glimpse.
fn pixels(sample: &Sample, name: &str) -> Option<usize> {
    let moment = &sample.moment;
    let names = moment.people.iter().map(|p| &p.id).chain(moment.props.iter().map(|p| &p.id));
    let (_, id) = names.zip(2_u32..).find(|(who, _)| *who == name)?;
    Some(sample.raster.ids.iter().filter(|owner| **owner == id).count())
}

fn concealment(l: &FilmLanguage, (_, time, old): Frame<'_>, (_, at, new): Frame<'_>) -> Result<(), Fault> {
    for beat in &l.beats {
        let Some(name) = &beat.subject else { continue };
        let guarded = |t| {
            beat.purpose == Some(Purpose::Reveal) && t < beat.from
                || beat.preferences.attention.or(l.preferences.attention) == Some(Attention::Withhold)
                    && (beat.from..beat.until).contains(&t)
        };
        if (guarded(time) || guarded(at)) && pixels(old, name).zip(pixels(new, name)).is_none_or(|(a, b)| b > a) {
            return Err(format!("{name} may be revealed early at {at:.3} s. Keep the original concealment.").into());
        }
    }
    Ok(())
}
