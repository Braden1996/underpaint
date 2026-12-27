//! A fast exit into stillness is a chance to separate the actor's stop from the camera's.
use block_in_facts::{Occurrence, project};
use block_in_motion::Stage;
use block_in_schema::{Action, Attention, Rhythm, Scene, Shot, Viewpoint};
use serde_json::{Value, json};

use super::{Context, Proposal};
use crate::{
    Advice, ProjectionStats,
    observations::{motion, round},
    plans::locked,
};

fn pause(scene: &Scene, shot: &Shot, v: Occurrence) -> bool {
    let Some(actor) = scene.cast.iter().find(|p| p.id == shot.of) else { return false };
    let stopped = actor.actions.iter().any(|a| {
        let end = a.time().1;
        (v.from - 0.4..=v.from).contains(&end)
            && (matches!(a, Action::Walk { pace, .. } if pace.runs()) || matches!(a, Action::Stunt { .. }))
    });
    let holds = actor.actions.iter().any(|a| {
        matches!(a,Action::Act {start,end,..}
        if end.min(v.until) - start.max(v.from) >= shot.seconds * 0.65)
    });
    let busy = scene.cast.iter().any(|p| {
        p.actions.iter().any(|a| {
            let (start, end) = a.time();
            start < v.until
                && (start >= v.from || end > v.from)
                && !(p.id == shot.of && matches!(a, Action::Act { .. } | Action::Look { .. }))
        })
    });
    stopped && holds && !busy && !scene.causes.iter().any(|c| (v.from..v.until).contains(&c.at))
}

fn measure(stage: &Stage<'_>, visit: Occurrence, from: f32) -> Option<ProjectionStats> {
    let shot = &stage.scene().shots[visit.index];
    let path = project(stage, visit, [from, visit.until], |id| id == shot.of)?;
    let mut stats = ProjectionStats::default();
    for sample in &path {
        let person = sample.seen.iter().find(|s| s.name == shot.of && s.shown > 0.1)?;
        if person.shows_face(0.7) {
            stats.face_share += sample.weight / (visit.until - from);
        }
    }
    motion(&path, from.midpoint(visit.until), &mut stats);
    Some(stats)
}

fn evidence(p: &ProjectionStats) -> Value {
    json!({"subjectMetres":round(p.subject_travel),"travelMetres":round(p.travel_metres),
        "turnDegrees":round(p.turn_degrees),"lensChangeMm":round(p.lens_change_mm),"faceShare":round(p.face_share)})
}

pub(super) fn contrast(cx: &Context<'_>, visit: Occurrence) -> Option<Proposal> {
    let scene = cx.stage.scene();
    let previous = cx.visits[visit.index.checked_sub(1)?];
    let current = &scene.shots[visit.index];
    if current.moves.is_empty()
        || current.seconds < 1.5
        || current.toward.is_some()
        || scene.shots[previous.index].of != current.of
        || scene.film_language.as_ref().is_some_and(|l| {
            let p = &l.preferences;
            matches!(p.rhythm, Some(Rhythm::Accelerate | Rhythm::Fragment | Rhythm::Steady))
                || p.motion.is_some()
                || p.viewpoint.is_some_and(|v| v != Viewpoint::Single)
                || p.attention.is_some_and(|a| a != Attention::Face)
        })
        || !pause(scene, current, visit)
        || !cx.probe()
    {
        return None;
    }
    let from = (previous.until - 1.5).max(previous.from);
    let lead = measure(cx.stage, previous, from)?;
    let before = measure(cx.stage, visit, visit.from)?;
    if lead.subject_travel < 1.2
        || before.subject_travel > 0.25
        || (before.travel_metres < 0.3 * current.seconds
            && before.turn_degrees < 12.0 * current.seconds
            && before.lens_change_mm < 6.0 * current.seconds)
    {
        return None;
    }
    let mut candidate = scene.clone();
    let shot = &mut candidate.shots[visit.index];
    locked(shot);
    let after = measure(&cx.stage.refilm(&candidate), visit, visit.from)?;
    if after.face_share < 0.8
        || after.face_share + 0.01 < before.face_share
        || after.travel_metres > 0.05
        || after.turn_degrees > 1.0
        || after.lens_change_mm > 0.1
    {
        return None;
    }
    let note = Advice {
        code: "settle-camera",
        beat: current.id.clone(),
        subject: Some(current.of.clone()),
        scene_seconds: [visit.from, visit.until],
        evidence: json!({"kind":"projected","approach":evidence(&lead),"moving":evidence(&before),"still":evidence(&after)}),
        reason: format!(
            "At {:.2} s, {} stops after covering {:.1} m. The camera keeps moving through the silent hold.",
            visit.from, current.of, lead.subject_travel
        ),
        attempt: format!(
            "Try removing the move and setting operator to \"locked\" on “{}” so the stop lands.",
            current.id
        ),
        tradeoff: "Keep the move if the pressure should last beyond the stop.".to_owned(),
    };
    Some(Proposal {
        shot: candidate.shots.remove(visit.index),
        note,
        gain: "Let the viewer feel the change of pace.",
        before: evidence(&before),
        after: evidence(&after),
    })
}

#[cfg(test)]
mod tests {
    use crate::suggest;
    use block_in_schema::{CameraMotion, FilmLanguage, Operator, Scene, from_json};

    fn arrival() -> Scene {
        from_json(
            br#"{
            "version":1,"id":"arrival","fps":12,
            "cast":[{"id":"ada","height":1.7,"at":[0,0],"facing":0,"actions":[
                {"kind":"walk","to":[0,9],"pace":"run","start":0,"end":3,"how":"Sprints to the door."},
                {"kind":"act","does":"listens for a footstep","start":3.1,"end":5.9}
            ]}],
            "shots":[
                {"id":"run","of":"ada","size":"full","lens":28,"from":0,"seconds":3,"move":["lead"],"operator":"dolly"},
                {"id":"quiet","of":"ada","size":"medium","lens":40,"from":3,"seconds":3,"move":["orbit right"]}
            ]
        }"#,
        )
        .unwrap()
    }

    #[test]
    fn motion_can_stop_with_the_runner() {
        let mut scene = arrival();
        let report = suggest(&scene, None, false);
        assert_eq!(report.alternatives.len(), 1, "{:?}", report.skipped);
        assert_eq!(report.advice[0].code, "settle-camera");
        scene.shots[1].moves.clear();
        scene.shots[1].operator = Operator::Locked;
        assert_eq!(report.alternatives[0].scene, scene);
        assert!(suggest(&scene, None, true).advice.is_empty());
    }

    #[test]
    fn a_stop_alone_or_a_directed_move_is_no_reason_to_lock_off() {
        let mut still = arrival();
        still.cast[0].actions.remove(0);
        let mut no_pause = arrival();
        no_pause.cast[0].actions.pop();
        let mut surge = arrival();
        surge.film_language.get_or_insert_with(FilmLanguage::default).preferences.motion = Some(CameraMotion::Surge);
        for scene in [still, no_pause, surge] {
            assert!(suggest(&scene, None, true).advice.is_empty());
        }
    }
}
