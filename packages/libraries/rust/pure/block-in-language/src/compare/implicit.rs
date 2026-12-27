//! Small, reversible edits motivated by actions already in the script.
mod glance;
mod pattern;
mod rhythm;
mod staging;

use std::cell::{Cell, OnceCell};

use block_in_facts::{ActionTrack, Occurrence, Projection, occurrences, project_at};
use block_in_motion::Stage;
use block_in_schema::{Action, Attention, Purpose, Scene, Shot, Variation, Viewpoint};
use serde_json::Value;

use super::{dialogue, reaction};
use crate::{Advice, Intent, Report, plans::Plan};

struct Context<'a> {
    stage: &'a Stage<'a>,
    visits: &'a [Occurrence],
    remaining: Cell<usize>,
}

impl Context<'_> {
    /// A quota of deterministic comparisons, independent of processor speed.
    fn probe(&self) -> bool {
        let Some(left) = self.remaining.get().checked_sub(1) else { return false };
        self.remaining.set(left);
        true
    }
}

struct Proposal {
    shot: Shot,
    note: Advice,
    gain: &'static str,
    before: Value,
    after: Value,
}

fn available(scene: &Scene, visit: Occurrence) -> bool {
    let shot = &scene.shots[visit.index];
    let id = Some(shot.id.as_str());
    shot.automatic()
        && shot.over.is_none()
        && shot.without.is_empty()
        && shot.allow.is_empty()
        && shot.events.is_empty()
        && shot.image.is_none()
        && !scene.expect.iter().any(|e| e.shot() == id)
        && !scene.blurs.iter().any(|b| b.shot.as_deref() == id)
        && scene
            .film_language
            .as_ref()
            .is_none_or(|language| !language.beats.iter().any(|b| b.from < visit.until && visit.from < b.until))
}

/// Check that these edits adjust only the camera. A change to a join has its own verifier.
fn camera_only(old: &Shot, new: &Shot) -> bool {
    let view = Shot {
        size: new.size,
        angle: new.angle,
        side: new.side,
        toward: new.toward.clone(),
        lens: new.lens,
        operator: new.operator,
        moves: new.moves.clone(),
        rig: new.rig.clone(),
        ..old.clone()
    };
    view == *new
        && old != new
        && new.rig.as_ref().is_none_or(|r| !r.partners().is_empty() && r.cues.is_empty() && r.clock.is_none())
}

/// Keep existing contact points, speaking faces and discoveries protected even when an
/// unmarked view is next to a marked reveal. Mismatched samples are insufficient evidence.
fn keeps(stage: &Stage<'_>, trial: &Stage<'_>, visits: &[Occurrence], v: Occurrence) -> bool {
    let scene = stage.scene();
    let shot = &scene.shots[v.index];
    let range = [v.from, v.until];
    let track = ActionTrack::new(stage, visits, &shot.of, range);
    let guarded = |name: &str| {
        scene.film_language.iter().flat_map(|l| &l.beats).any(|beat| {
            beat.purpose == Some(Purpose::Reveal) && beat.from >= v.until && beat.subject.as_deref() == Some(name)
        })
    };
    let samples = |s: &Stage<'_>| project_at(s, v, range, guarded, Some(&track));
    let Some((old, new)) = samples(stage).zip(samples(trial)) else { return false };
    // Steeper camera moves add samples between the common event frames. An extra
    // sample matters only if there is something to protect at that instant.
    let speaking = |id: &str, at: f32| {
        scene.cast.iter().any(|p| {
            p.id == id
                && p.actions.iter().any(|act| matches!(act, Action::Say {start,end,..} if (*start..*end).contains(&at)))
        })
    };
    let counterpart = |path: &[Projection], frame: usize| path.binary_search_by_key(&frame, |p| p.film_frame).ok();
    if new.iter().any(|b| b.seen.iter().any(|s| guarded(&s.name)) && counterpart(&old, b.film_frame).is_none()) {
        return false;
    }
    old.iter().all(|a| {
        let protected = |s: &block_in_facts::Seen| s.shows_face(0.7) && speaking(&s.name, a.scene_time);
        let Some(i) = counterpart(&new, a.film_frame) else {
            return !a.marks.iter().any(|(_, visible)| *visible) && !a.seen.iter().any(protected);
        };
        let b = &new[i];
        if a.marks.len() != b.marks.len() || a.marks.iter().zip(&b.marks).any(|((_, was), (_, now))| *was && !now) {
            return false;
        }
        let hidden = b.seen.iter().any(|s| {
            guarded(&s.name) && s.shown > a.seen.iter().find(|old| old.name == s.name).map_or(0.0, |old| old.shown)
        });
        !hidden
            && a.seen
                .iter()
                .all(|s| !protected(s) || b.seen.iter().any(|other| other.name == s.name && other.shows_face(0.7)))
    })
}

type Check = fn(&Context<'_>, Occurrence) -> Option<Proposal>;

/// Recognise the exact single-to-pair setup for preview. The primary subject may
/// become smaller only if the group still reads at both verification resolutions.
pub fn shared_approach<'a>(scene: &'a Scene, candidate: &Scene) -> Option<(&'a str, String)> {
    let index = scene.shots.iter().zip(&candidate.shots).position(|(a, b)| a != b)?;
    let changed = &candidate.shots[index];
    if changed.size != block_in_schema::Size::Wide && changed.rig.as_ref()?.partners().len() != 1 {
        return None;
    }
    let visits = occurrences(scene);
    if !available(scene, visits[index]) || !reaction::cue::continuous(scene, &visits) {
        return None;
    }
    let cx = Context { stage: &Stage::new(scene), visits: &visits, remaining: Cell::new(4) };
    let (edit, partner) = staging::approach(&cx, visits[index])?;
    let mut expected = scene.clone();
    expected.shots[index] = edit.shot;
    (expected == *candidate).then(|| (scene.shots[index].id.as_str(), partner.to_owned()))
}

/// Information lost in the frame takes priority over a possible stylistic change.
const CHECKS: [Check; 7] = [
    staging::physical,
    glance::reveal,
    glance::eyeline,
    staging::geography,
    rhythm::contrast,
    pattern::callback,
    pattern::variety,
];

pub(crate) fn review(stage: &Stage<'_>, visits: &[Occurrence], intents: &[Intent], deep: bool, report: &mut Report) {
    let scene = stage.scene();
    if !reaction::cue::continuous(scene, visits)
        || !super::ready(intents, report)
        || scene.film_language.as_ref().is_some_and(|l| {
            let p = &l.preferences;
            p.attention == Some(Attention::Withhold) || p.viewpoint == Some(Viewpoint::Subjective)
        })
    {
        return;
    }
    reaction::review(stage, visits, intents, report);
    let limit = if deep { 2 } else { 1 };
    if report.alternatives.len() >= limit {
        return;
    }
    if report.alternatives.is_empty() {
        dialogue::review(stage, visits, intents, report);
        if report.alternatives.len() >= limit {
            return;
        }
    }
    let cx = Context { stage, visits, remaining: Cell::new(if deep { 48 } else { 24 }) };
    let eligible = visits.iter().copied().filter(|v| available(scene, *v)).collect::<Vec<_>>();
    let prior = OnceCell::new();
    let mut finalists = 0;
    for check in CHECKS {
        for &visit in &eligible {
            if cx.remaining.get() == 0 || finalists == 3 {
                super::skipped(
                    report,
                    "Reached the comparison budget. Review the remaining shots in a shorter scene.".to_owned(),
                );
                return;
            }
            let original = &scene.shots[visit.index];
            if report.advice.iter().any(|n| n.beat == original.id)
                || report.alternatives.iter().any(|a| a.scene.shots.get(visit.index) != Some(original))
            {
                continue;
            }
            let Some(proposal) = check(&cx, visit) else { continue };
            if !camera_only(original, &proposal.shot)
                || scene.film_language.as_ref().is_some_and(|l| {
                    let p = &l.preferences;
                    p.variation == Some(Variation::Repeat)
                        || (proposal.shot.rig.is_some()
                            && (p.viewpoint == Some(Viewpoint::Single)
                                || matches!(p.attention, Some(Attention::Face | Attention::Detail))))
                        || (p.motion.is_some()
                            && (proposal.shot.moves != original.moves || proposal.shot.operator != original.operator))
                })
            {
                continue;
            }
            let mut candidate = scene.clone();
            candidate.shots[visit.index] = proposal.shot;
            let trial = stage.refilm(&candidate);
            if !block_in_lint::check_view(&trial, &candidate.shots[visit.index]).is_empty()
                || !keeps(stage, &trial, visits, visit)
            {
                continue;
            }
            finalists += 1;
            if let Some(reason) = super::objection(stage, &trial, &prior) {
                super::skipped(report, format!("Changing “{}” would {reason}.", original.id));
                continue;
            }
            let note = proposal.note;
            let plan = Plan::new(candidate, note.code, proposal.gain, note.tradeoff.clone());
            report.alternatives.push(super::result(scene, plan, &note.beat, &proposal.after, &proposal.before));
            report.advice.push(note);
            if report.alternatives.len() == limit {
                return;
            }
            break;
        }
    }
}
