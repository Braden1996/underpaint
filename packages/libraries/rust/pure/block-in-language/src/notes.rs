//! Each note names a request, an observation and a reason to keep the opposite choice.

use block_in_schema::{Attention, Beat, CameraMotion, Purpose, Rhythm, Variation, Viewpoint};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{Intent, Observation};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Advice {
    pub code: &'static str,
    pub beat: String,
    pub subject: Option<String>,
    pub scene_seconds: [f32; 2],
    pub evidence: Value,
    pub reason: String,
    #[serde(rename = "try")]
    pub attempt: String,
    pub tradeoff: String,
}

fn note(beat: &Beat, code: &'static str, evidence: Value, reason: String, attempt: &str, tradeoff: &str) -> Advice {
    Advice {
        code,
        beat: beat.id.clone(),
        subject: beat.subject.clone(),
        scene_seconds: [beat.from, beat.until],
        evidence,
        reason,
        attempt: attempt.to_owned(),
        tradeoff: tradeoff.to_owned(),
    }
}

pub(super) fn conflict(beat: &Beat, field: &str) -> Advice {
    note(
        beat,
        "overlapping-intent",
        json!({"kind":"authored","field":field}),
        format!("Overlapping beats ask for different {field} choices."),
        "Separate the intervals or specify one preference for their overlap.",
        "Keep both if the tension is deliberate. This preference is left undecided.",
    )
}

fn interruption(b: &Beat, o: &Observation) -> Advice {
    let reaction = b.purpose == Some(Purpose::Reaction);
    let mut reason = match o.cuts.as_slice() {
        [at] => format!("A cut at {at:.2} s interrupts the requested hold."),
        cuts => format!("{} cuts interrupt the requested hold.", cuts.len()),
    };
    let mut tradeoff = "Keep the cuts if the changes of viewpoint matter more.";
    let insert;
    if let ([start, end], [before, detail, after]) = (o.cuts.as_slice(), o.subjects.as_slice())
        && before == after
        && before != detail
        && b.subject.as_ref() == Some(before)
    {
        reason = format!(
            "The edit cuts from {before} to {detail} at {start:.2} s and returns at {end:.2} s, {:.2} s of the requested hold.",
            end - start
        );
        insert = format!("Keep the insert if {detail} deserves the emphasis.");
        tradeoff = &insert;
    }
    note(
        b,
        if reaction { "reaction-interrupted" } else { "hold-interrupted" },
        json!({"kind":"authored","cuts":o.cuts,"shots":o.shots,"subjects":o.subjects}),
        reason,
        &format!("Carry the same view through {:.2} s, then cut.", b.until),
        tradeoff,
    )
}

pub(super) fn review(intent: &Intent, o: &Observation, previous: Option<&Observation>, notes: &mut Vec<Advice>) {
    let Some(p) = &o.projected else { return };
    let b = &intent.beat;
    let pref = &b.preferences;
    let hold = pref.rhythm == Some(Rhythm::Hold) && !o.cuts.is_empty();
    if hold {
        notes.push(interruption(b, o));
    }
    let missed = o.contacts.iter().find(|c| c.missed());
    let covered = notes.iter().any(|n| n.code == "speaker-obscured" && n.beat == b.id && n.subject == b.subject);
    if let Some(contact) = missed {
        let time = contact.first_miss.unwrap_or(contact.first_time);
        let detail = format!("{} and {} ({})", contact.who, contact.with, contact.kind);
        notes.push(note(
            b,
            "action-out-of-view",
            json!({"kind":"projected","contact":contact,"shots":o.shots}),
            format!("The action between {detail} falls out of view at {time:.3} s. The contact point is visible in {} of {} samples.", contact.in_view, contact.samples),
            &format!("Widen or shift the view to include the contact at {time:.3} s."),
            "Stay close if the effort or the sound should tell us what happened.",
        ));
    }
    let mut add = |code, reason: String, attempt: &str, tradeoff: &str| {
        notes.push(note(
            b,
            code,
            json!({"kind":"projected","samples":o.samples,"shots":o.shots,"cuts":o.cuts,
            "estimates":p}),
            reason,
            attempt,
            tradeoff,
        ));
    };
    let withhold = pref.attention == Some(Attention::Withhold);
    if withhold
        && p.visible_share > 0.0
        && let Some(name) = &b.subject
    {
        add(
            "early-reveal",
            format!("{name} appears in projected samples before the requested reveal at {:.2} s.", b.until),
            "Delay the reverse or mask the detail with a foreground subject.",
            "An early glimpse can tell us more than the character knows.",
        );
    }
    let name = b.subject.as_deref().unwrap_or("the subject");
    if missed.is_none()
        && !withhold
        && !hold
        && pref.rhythm != Some(Rhythm::Fragment)
        && !intent.conflicts.contains("attention")
    {
        if p.listener_share == Some(0.0)
            && let Some(listener) = &b.listener
        {
            add(
                "lost-listener",
                format!("No readable samples of {listener} during the marked response."),
                "Include the listener in the shared view or cut to them before the reply.",
                "Staying with the speaker can withhold the listener's response.",
            );
        } else if pref.attention == Some(Attention::Face) && p.face_share < 0.5 && !covered {
            add(
                "face-obscured",
                format!("A frontal face for {name} is projected for roughly {:.0}% of the beat.", p.face_share * 100.0),
                "Try a front three-quarter view closer to the face.",
                "A turned face can leave the reaction uncertain.",
            );
        } else if pref.viewpoint == Some(Viewpoint::Shared) && p.shared_share < 0.5 {
            add(
                "unshared-view",
                format!("The shared view occupies roughly {:.0}% of this beat.", p.shared_share * 100.0),
                "Widen the frame to include both sides of the exchange.",
                "Separate views control when each reaction is revealed.",
            );
        } else if pref.viewpoint == Some(Viewpoint::Single) && p.single_share < 0.5 {
            add(
                "divided-attention",
                format!("The projected view rarely isolates {name}."),
                "Frame the reaction in a single.",
                "A wider image keeps the other person's response available.",
            );
        } else if matches!(b.purpose, Some(Purpose::Pursuit | Purpose::Action)) && p.visible_share < 0.7 {
            add(
                "obscured-action",
                format!("{name} is projected in view for roughly {:.0}% of the action.", p.visible_share * 100.0),
                "Try following the subject or widening the view through the obstacle.",
                "A brief disappearance can sustain uncertainty.",
            );
        }
    }
    movement(intent, o, p, previous, add);
}

fn movement(
    intent: &Intent,
    o: &Observation,
    p: &crate::ProjectionStats,
    previous: Option<&Observation>,
    mut add: impl FnMut(&'static str, String, &str, &str),
) {
    let b = &intent.beat;
    let pref = &b.preferences;
    let early = o.cuts.partition_point(|t| *t < b.from.midpoint(b.until));
    let late = o.cuts.len() - early;
    let settles =
        pref.rhythm == Some(Rhythm::Settle) || (b.purpose == Some(Purpose::Settling) && pref.rhythm.is_none());
    if settles
        && !intent.conflicts.contains("rhythm")
        && !intent.conflicts.contains("motion")
        && !matches!(pref.motion, Some(CameraMotion::Surge | CameraMotion::Follow))
        && late > early
        && p.second_half_speed > p.first_half_speed + 0.3
    {
        add(
            "escalating-pace",
            format!(
                "As the beat settles, cuts rise from {} to {} and camera speed from {:.2} to {:.2} m/s.",
                early, late, p.first_half_speed, p.second_half_speed
            ),
            "Hold the last composition and let the action slow inside it.",
            "Keep the acceleration if internal pressure is rising.",
        );
    } else if pref.motion == Some(CameraMotion::Still) && o.axes(p)[1] > 0 {
        add(
            "moving-camera",
            format!(
                "The camera travels {:.2} m, turns {:.1}° and changes focal length by {:.1} mm during a requested still view.",
                p.travel_metres, p.turn_degrees, p.lens_change_mm
            ),
            "Try a locked operator without a planned move.",
            "Following the actor can keep a face readable.",
        );
    }
    let axes = o.axes(p);
    if pref.variation == Some(Variation::Vary)
        && let Some(old) = previous
        && let Some(was) = &old.projected
        && old.scene_seconds[1] <= b.from
        && old.axes(was) == axes
        && old.subjects == o.subjects
        && axes[1] >= 2
    {
        add(
            "repeated-emphasis",
            format!("The preceding beat {} uses the same scale, subjects and movement range.", old.beat),
            "Hold one view and save the movement for the other beat.",
            "Repetition can establish a motif.",
        );
    }
}
