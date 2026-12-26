//! The last words of a prompt: what holds for the whole film.

use block_in_schema::{Action, Pace, Scene};

use crate::voices::said;

/// Seconds of running from which the prompt says that no two strides are alike. The guide goes on evenly, and a model
/// takes that for the way of the run.
const RUN: f32 = 3.0;

/// The most seconds that anybody runs in the scene.
fn running(scene: &Scene) -> f32 {
    let runs = scene.cast.iter().map(|person| {
        let runs = person.actions.iter().filter_map(|action| {
            let Action::Walk { pace, start, end, .. } = action else { return None };
            pace.runs().then_some(end - start)
        });
        runs.sum::<f32>()
    });
    runs.fold(0.0, f32::max)
}

/// What holds for the whole film, whoever is in it. It never names breath: runners who were told to breathe panted through a whole film.
pub(crate) fn ending(scene: &Scene) -> String {
    let only = match scene.cast.len() {
        0 => "Nobody is in the film.",
        1 => "Only this one person.",
        _ if scene.cast.iter().any(|person| !person.outfits.is_empty()) => {
            "Only these people, with the same faces all the time, and other clothes only where the words change them."
        }
        _ => "Only these people, with the same faces and clothes in every shot.",
    };
    // A scene that asks for slow motion must not be told in the last line that there is none.
    let slow = scene.shots.iter().filter_map(|shot| shot.story.as_ref()).any(|story| story.contains("slow motion"));
    let pace = if slow { "Real time, except where a shot says slow motion." } else { "Real time, no slow motion." };
    // The sprint before this stretch of the film is no business of the model.
    let filmed =
        |start: f32, end: f32| scene.shots.iter().any(|shot| shot.from < end && shot.from + shot.seconds > start);
    let sprints =
        |action: &Action| matches!(action, Action::Walk { pace: Pace::Sprint, start, end, .. } if filmed(*start, *end));
    let uneven = if scene.cast.iter().flat_map(|person| &person.actions).any(sprints) {
        " Whoever sprints runs for their life and never jogs: long driving strides, high knees, both feet off the ground between steps."
    } else if running(scene) >= RUN {
        " People run as people do: a long stride and then a short one, a shoulder that swings out for balance, a head that turns."
    } else {
        ""
    };
    let voices = said(scene);
    format!(
        "{pace} Weight and small unplanned movements the whole time; cloth and hands \
         follow late.{uneven}{voices} {only} The grey rehearsal never shows. No music, no subtitles, no black bars."
    )
}
