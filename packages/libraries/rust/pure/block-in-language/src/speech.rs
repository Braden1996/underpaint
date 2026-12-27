//! The line supplies its own timing. No beat, recording or rendered picture is required.
use block_in_facts::{ArmOver, Occurrence, Projection, project};
use block_in_motion::Stage;
use block_in_schema::{Action, Attention, CameraBase, Direction, Shot};
use serde_json::json;

use crate::{Advice, Intent, Report, observations::round};

/// Ignore a hand passing through the frame. Require consecutive evidence in one cut.
const HOLD: f32 = 0.4;

#[test]
fn a_brief_gesture_or_a_deliberately_withheld_face_needs_no_speech_note() {
    use block_in_facts::occurrences;

    let mut s = crate::tests::held();
    let line = Line { who: "nora", shot: &s.shots[0], range: [1.0, 4.0], focus: None, attention: None };
    let mut samples = project(&Stage::new(&s), occurrences(&s)[0], line.range, |_| false).unwrap();
    for point in samples.iter_mut().step_by(2) {
        point.seen.iter_mut().find(|one| one.name == "nora").unwrap().arm_over = Some(ArmOver::Mouth);
    }
    assert!(line.note(&samples, &[]).is_none());
    for point in &mut samples {
        point.seen.iter_mut().find(|one| one.name == "nora").unwrap().arm_over = Some(ArmOver::Eyes);
    }
    assert_eq!(line.note(&samples, &[]).unwrap().evidence["armOver"], "eyes");
    let mut language = s.film_language.take().unwrap();
    language.beats[0].preferences.attention = Some(Attention::Withhold);
    let intent = Intent::resolve(&language, &language.beats[0]);
    assert!(line.note(&samples, &[intent]).is_none());
}

struct Line<'a> {
    who: &'a str,
    shot: &'a Shot,
    range: [f32; 2],
    focus: Option<&'a str>,
    attention: Option<Attention>,
}

impl Line<'_> {
    /// A more specific instruction can override the ordinary interest in the speaker.
    fn interest<'a>(&'a self, intents: &'a [Intent], time: f32) -> Option<&'a str> {
        let mut id = None;
        for i in intents {
            let b = &i.beat;
            if !(b.from..b.until).contains(&time) || b.subject.as_deref().is_some_and(|s| s != self.who) {
                continue;
            }
            if i.conflicts.contains("attention") || b.preferences.attention.is_some_and(|a| a != Attention::Face) {
                return None;
            }
            id.get_or_insert(b.id.as_str());
        }
        if id.is_none() && self.attention.is_some_and(|a| a != Attention::Face) {
            return None;
        }
        Some(self.focus.or(id).unwrap_or(&self.shot.id))
    }

    fn note(&self, samples: &[Projection], intents: &[Intent]) -> Option<Advice> {
        let who = self.who;
        let mut start = None;
        let mut seconds = 0.0;
        let mut count = 0;
        let mut longest = None;
        let mut duration = 0.0;
        for sample in samples {
            let covered = sample
                .seen
                .iter()
                .find(|s| s.name == who)
                .filter(|s| s.face_angle.is_some_and(|a| a < 105.0))
                .and_then(|s| s.arm_over)
                .and_then(|part| self.interest(intents, sample.scene_time).map(|id| (part, id)));
            let Some((part, id)) = covered else {
                start = None;
                seconds = 0.0;
                count = 0;
                continue;
            };
            let first = *start.get_or_insert((sample.scene_time, sample.film_frame, part, id));
            seconds += sample.weight;
            count += 1;
            if count >= 2 && seconds >= HOLD && seconds > duration {
                duration = seconds;
                longest = Some((first, count));
            }
        }
        let ((at, frame, part, id), blocked) = longest?;
        let feature = match part {
            ArmOver::Mouth => "mouth",
            ArmOver::Eyes => "eyes",
            ArmOver::Both => "eyes and mouth",
        };
        let shot = &self.shot.id;
        Some(Advice {
            code: "speaker-obscured",
            beat: id.to_owned(),
            subject: Some(who.to_owned()),
            scene_seconds: self.range,
            evidence: json!({"kind":"projected","shot":shot,"armOver":part,"firstTime":round(at),
                "firstFrame":frame,"seconds":round(duration),"consecutiveSamples":blocked,"samples":samples.len()}),
            reason: format!(
                "At {at:.2} s in “{shot}”, {who}'s own arm covers their {feature} during the line. The obstruction lasts about {duration:.1} s."
            ),
            attempt: format!(
                "Frame {who} from the open side of the gesture. Try a different `angle` or `toward` target and check the face at {at:.2} s."
            ),
            tradeoff: "Keep the obstruction if the gesture matters more than seeing the words.".to_owned(),
        })
    }
}

/// Index the actual shot occurrence. Advice labels can refer to an overlapping beat.
pub(super) struct Blocked {
    pub visit: Occurrence,
    pub note: usize,
    pub range: [f32; 2],
}

pub(super) fn review(
    stage: &Stage<'_>,
    visits: &[Occurrence],
    intents: &[Intent],
    beat: Option<&str>,
    report: &mut Report,
) -> Option<Blocked> {
    let scene = stage.scene();
    let attention = scene.film_language.as_ref().and_then(|l| l.preferences.attention);
    let focus = intents.iter().find(|i| Some(i.beat.id.as_str()) == beat).map(|i| &i.beat);
    if beat.is_some() && focus.is_none() {
        return None;
    }
    let mut blocked = None;
    let mut budget = 384_usize;
    for visit in visits.iter().filter(|v| !v.repeat) {
        let shot = &scene.shots[visit.index];
        for actor in &scene.cast {
            let who = actor.id.as_str();
            let required = scene.direction.iter().any(|d| matches!(d, Direction::OnCamera {who: name} if name == who));
            let grouped = shot
                .rig
                .as_ref()
                .is_some_and(|r| matches!(&r.base, CameraBase::Group { targets, .. } if targets.contains(&actor.id)));
            if (shot.of != who && !required && !grouped)
                || focus.and_then(|b| b.subject.as_deref()).is_some_and(|name| name != who)
            {
                continue;
            }
            for action in &actor.actions {
                let Action::Say { start, end, .. } = action else { continue };
                let (mut from, mut until) = (start.max(visit.from), end.min(visit.until));
                if let Some(b) = focus {
                    from = from.max(b.from);
                    until = until.min(b.until);
                }
                if until - from < HOLD {
                    continue;
                }
                let line = Line { who, shot, range: [from, until], attention, focus: beat };
                let Some(samples) = project(stage, *visit, line.range, |_| false) else {
                    report.skipped.push(format!("No reliable view of {who} speaking in {}.", shot.id));
                    continue;
                };
                let Some(left) = budget.checked_sub(samples.len()) else {
                    report.skipped.push("Speech projection budget reached. Focus on a shorter beat.".to_owned());
                    return blocked;
                };
                budget = left;
                if let Some(note) = line.note(&samples, intents) {
                    if blocked.is_none() && shot.of == who {
                        // Even a focused --beat edit changes the entire shot.
                        let range = [start.max(visit.from), end.min(visit.until)];
                        blocked = Some(Blocked { visit: *visit, note: report.advice.len(), range });
                    }
                    report.advice.push(note);
                    if report.advice.len() == 3 {
                        return blocked;
                    }
                }
            }
        }
    }
    blocked
}
