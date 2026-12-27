//! Somebody for whom "down" turns while the camera stays as it was. A viewer takes the picture's edge for the floor, so
//! whoever stands on a wall floats beside it. When the camera turns along, people stay upright and the room rolls round them.

use block_in_camera::{View, view};
use block_in_facts::hides;
use block_in_motion::Stage;
use block_in_schema::{Performer, Shot};
use glam::Vec3;

use crate::{Finding, Rule, Severity};

/// How far the ground may lean, and how far somebody may lean in the picture, in degrees. A ship in a storm leans 30.
const LEAN: f32 = 40.0;
/// The share of somebody's height that may point into the picture. Beyond it the camera sees them from above or below.
const INTO: f32 = 0.7;
/// Seconds between two looks, and seconds for which nobody minds.
const STEP: f32 = 0.1;
const SHORT: f32 = 0.35;

pub(crate) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let carried = || scene.cast.iter().filter(|person| person.on.is_some());
    let shots = scene.shots.iter().filter(|shot| !shot.allow.contains_key(Rule::SeemsToFloat.name()));
    shots.flat_map(|shot| carried().filter_map(|person| floats(stage, shot, person))).collect()
}

/// How somebody stands in the picture.
struct Seen {
    time: f32,
    /// Degrees between their up and that of the picture.
    lean: f32,
    /// The share of their height that points into the picture.
    into: f32,
    /// The roll that would keep them upright, in degrees.
    roll: f32,
}

fn floats(stage: &Stage<'_>, shot: &Shot, person: &Performer) -> Option<Finding> {
    let [width, height] = stage.scene().picture.map(f32::from);
    let times = std::iter::successors(Some(shot.from), |time| Some(time + STEP));
    let times = times.take_while(|time| *time < shot.from + shot.seconds);
    let all = times.filter_map(|time| {
        let moment = stage.at(time);
        let up = moment.props.iter().find(|prop| Some(&prop.id) == person.on.as_ref())?.axes[2];
        let marks = &moment.people.iter().find(|one| one.id == person.id)?.marks;
        let place = marks.waist;
        let camera = view(stage, shot, time, width / height.max(1.0))?;
        let [across, high] = camera.project(place).truncate().to_array();
        let inside = across.abs() < 1.0 && high.abs() < 1.0 && (place - camera.eye).dot(camera.ahead) > 0.0;
        let seen = stand(&camera, up, time);
        let wrong = seen.lean > LEAN || seen.into > INTO;
        let tilted = inside && wrong && up.angle_between(Vec3::Z).to_degrees() > LEAN;
        // Behind a wall nobody floats.
        let shows =
            || [marks.brow, place, marks.feet].iter().any(|to| hides(&moment, &person.id, camera.eye, *to).is_none());
        (tilted && shows()).then_some(seen)
    });
    let all: Vec<Seen> = all.collect();
    let (first, last) = (all.first()?, all.last()?);
    if last.time - first.time < SHORT {
        return None;
    }
    let worst = all.iter().max_by(|one, other| one.lean.total_cmp(&other.lean))?;
    let along = all.iter().filter(|seen| seen.into > INTO).count() * 2 > all.len();
    let fix = if shot.rig.is_some() && along {
        "move the rig to look along the axis of the turning floor, then use a roll cue to follow it".to_owned()
    } else if shot.rig.is_some() {
        format!("time the rig's roll cue to follow the turning floor near {:.1} s", worst.time)
    } else if along {
        "film it along the line that everything turns round, from ahead of them or from behind, and let the camera turn with \
         their floor, with `roll` in the `path` of the shot"
            .to_owned()
    } else {
        format!(
            "let the camera turn with their floor: in the `path` of the shot, `roll` {:.0} at {:.1} s, and the same way for the \
             seconds before and after",
            worst.roll, worst.time
        )
    };
    Some(Finding {
        rule: Rule::SeemsToFloat,
        severity: Severity::Warning,
        who: person.id.clone(),
        at: first.time,
        measured: Some(worst.lean),
        limit: Some(LEAN),
        message: format!(
            "\"down\" turns for {} until {:.1} s, and the camera does not turn with it, so they seem to float beside the floor",
            person.id, last.time
        ),
        fix,
    })
}

fn stand(camera: &View, up: Vec3, time: f32) -> Seen {
    let lean = libm::atan2f(up.dot(camera.right).abs(), up.dot(camera.up)).to_degrees();
    let level = View::new(camera.eye, camera.eye + camera.ahead, camera.lens, camera.aspect, 0.0);
    let right = camera.ahead.cross(up).normalize_or(level.right);
    let roll = libm::atan2f(-right.dot(level.up), right.dot(level.right)).to_degrees();
    Seen { time, lean, into: up.dot(camera.ahead).abs(), roll }
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::{Scene, from_json};

    use super::check;

    /// Somebody on a floor that turns onto its side between 1 and 2 seconds. The camera stands there, and turns by `roll`.
    fn turning(eye: [f32; 3], roll: f32) -> Scene {
        let stand = |time: f32, roll: f32| {
            format!(
                r#"{{ "time": {time}, "eye": [{}, {}, {}], "at": [0, 0, 0.6], "roll": {roll} }}"#,
                eye[0], eye[1], eye[2]
            )
        };
        let text = format!(
            r#"{{ "version": 1, "id": "turning", "fps": 24,
            "props": [ {{ "id": "floor", "at": [0, 0], "size": [4, 4, 0.1],
                "moves": [ {{ "time": 1, "tilt": [0, 0] }}, {{ "time": 2, "tilt": [0, 85] }} ] }} ],
            "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "on": "floor" }} ],
            "shots": [ {{ "id": "turns", "from": 0, "seconds": 4, "of": "red", "size": "full", "lens": 24,
                "path": [ {}, {}, {} ] }} ] }}"#,
            stand(0.0, 0.0),
            stand(1.0, 0.0),
            stand(2.0, roll)
        );
        from_json(text.as_bytes()).unwrap()
    }

    #[test]
    fn a_camera_that_stays_level_makes_them_float_and_the_fix_settles_it() {
        let still = check(&Stage::new(&turning([0.0, -7.0, 1.0], 0.0)));
        assert_eq!(still.len(), 1, "{still:?}");
        assert!((1.2..1.8).contains(&still[0].at) && still[0].fix.contains("`roll`"), "{still:?}");
        let roll = still[0].fix.split("`roll` ").nth(1).and_then(|rest| rest.split(' ').next()).unwrap();
        let roll: f32 = roll.parse().unwrap();
        assert!(roll.abs() > 60.0, "{still:?}");
        assert_eq!(check(&Stage::new(&turning([0.0, -7.0, 1.0], roll))), []);
    }

    #[test]
    fn the_fix_for_a_rig_keeps_its_trajectory() {
        use block_in_schema::{CameraBase, CameraRig};

        let mut scene = turning([0.0, -7.0, 1.0], 0.0);
        let shot = &mut scene.shots[0];
        let start = &shot.path[0];
        let base = CameraBase::Fixed { eye: start.eye, at: start.at };
        shot.path.clear();
        shot.rig = Some(CameraRig { base, cues: Vec::new(), clock: None });
        let found = check(&Stage::new(&scene));
        assert!(found[0].fix.contains("roll cue") && !found[0].fix.contains("path"));
    }

    #[test]
    fn nobody_floats_behind_a_wall() {
        let mut scene = turning([0.0, -7.0, 1.0], 0.0);
        let wall = r#"{ "version": 1, "id": "wall", "fps": 24, "cast": [], "shots": [],
            "props": [ { "id": "wall", "at": [0, -5], "size": [12, 0.2, 8] } ] }"#;
        scene.props.extend(from_json(wall.as_bytes()).unwrap().props);
        assert_eq!(check(&Stage::new(&scene)), []);
    }

    #[test]
    fn from_the_side_no_roll_helps() {
        let side = check(&Stage::new(&turning([7.0, 0.0, 1.0], 0.0)));
        assert!(side.len() == 1 && side[0].fix.starts_with("film it along the line"), "{side:?}");
    }
}
