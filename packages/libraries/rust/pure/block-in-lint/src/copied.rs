//! Poses that a grey solid cannot show, and that a video model would copy as they are.

use block_in_facts::camera;
use block_in_motion::Stage;
use block_in_schema::{Performer, Shot};
use glam::Vec3;

use crate::{Finding, Rule, Severity};

/// How far the ground under somebody may lean, in degrees. A ship in a storm leans 30.
const LEAN: f32 = 40.0;
/// Seconds between two looks.
const STEP: f32 = 0.1;

/// Somebody whose ground turns over stands level in the air in the guide, and in the take as well.
pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let carried = || scene.cast.iter().filter(|person| person.on.is_some());
    if carried().next().is_none() {
        return Vec::new();
    }
    let mut found = Vec::new();
    for shot in scene.shots.iter().filter(|shot| !shot.allow.contains_key(Rule::CopiedPose.name())) {
        found.extend(carried().filter_map(|person| leans(stage, shot, person)));
    }
    found
}

/// The first and the last moment of this shot at which the ground of this person leans, and nothing is soft.
fn leans(stage: &Stage<'_>, shot: &Shot, person: &Performer) -> Option<Finding> {
    let mut worst = 0.0_f32;
    let mut span: Option<(f32, f32)> = None;
    let times = std::iter::successors(Some(shot.from), |time| Some(time + STEP));
    for time in times.take_while(|time| *time < shot.from + shot.seconds) {
        let moment = stage.filmed(shot, time);
        let lean = moment.props.iter().find(|prop| Some(&prop.id) == person.on.as_ref()).map_or(0.0, |ground| {
            // A camera that rolls with the floor shows them upright, with their feet on the ground.
            let seen = camera(stage, shot, time).map_or(Vec3::Z, |view| view.up);
            ground.axes[2].angle_between(Vec3::Z).min(ground.axes[2].angle_between(seen)).to_degrees()
        });
        let soft = moment.hazes.iter().any(|haze| haze.of.is_empty() || haze.of.contains(&person.id));
        if lean > LEAN && !soft {
            worst = worst.max(lean);
            span = Some((span.map_or(time, |(start, _)| start), time));
        }
    }
    let (start, end) = span?;
    Some(Finding {
        rule: Rule::CopiedPose,
        severity: Severity::Warning,
        who: person.id.clone(),
        at: start,
        measured: Some(worst),
        limit: Some(LEAN),
        message: format!(
            "the ground under {} leans {worst:.0} degrees, and a model copies the solid as somebody who floats there",
            person.id
        ),
        fix: format!(
            "add to \"blurs\" {{ \"of\": [\"{}\"], \"start\": {start:.1}, \"end\": {end:.1}, \"does\": \"...\" }}, and say in \
             \"does\" where their feet are",
            person.id
        ),
    })
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::{Blur, Scene, from_json};

    use super::check;

    /// Somebody on a floor that turns onto its side between 1 and 2 seconds.
    fn turning(blurs: Vec<Blur>) -> Scene {
        let text = r#"{ "version": 1, "id": "turning", "fps": 24,
            "props": [ { "id": "floor", "at": [0, 0], "size": [4, 4, 0.1],
                "moves": [ { "time": 1, "tilt": [0, 0] }, { "time": 2, "tilt": [85, 0] } ] } ],
            "cast": [ { "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "on": "floor" } ],
            "shots": [ { "id": "turns", "from": 0, "seconds": 4, "of": "red", "size": "full", "lens": 28 } ] }"#;
        let mut scene = from_json(text.as_bytes()).unwrap();
        scene.blurs = blurs;
        scene
    }

    #[test]
    fn somebody_on_a_wall_has_to_be_soft() {
        let scene = turning(Vec::new());
        let found = check(&Stage::new(&scene));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!((1.2..1.8).contains(&found[0].at), "{found:?}");

        // The fix that it names settles it.
        let (start, of) = (found[0].at, vec![scene.cast[0].id.clone()]);
        let blur = Blur {
            of,
            start,
            end: 3.9,
            ease: 0.5,
            amount: 0.8,
            head: false,
            tall: None,
            shot: None,
            does: "runs along the wall".to_owned(),
        };
        assert_eq!(check(&Stage::new(&turning(vec![blur.clone()]))), []);
        // Also when it names its shot, but not for another camera.
        let only = |shot: &str| Blur { shot: Some(shot.to_owned()), ..blur.clone() };
        assert_eq!(check(&Stage::new(&turning(vec![only("turns")]))), []);
        assert_eq!(check(&Stage::new(&turning(vec![only("other")]))).len(), 1);
    }
}
