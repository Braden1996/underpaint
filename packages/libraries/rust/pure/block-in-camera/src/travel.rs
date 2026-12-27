//! A camera that goes the way of its subject, ahead of it or behind it.

use block_in_motion::{Stage, forward};
use block_in_schema::{Move, Shot};
use glam::{Vec2, Vec3};

/// Seconds between two looks at the way.
const STEP: f32 = 0.1;
/// How many of them are enough: somebody who has not gone far by then stands.
const LOOKS: u8 = 80;
/// Seconds on each side over which the way of the camera is rounded off, so that it swings round a corner.
const CALM: f32 = 0.4;

/// 1 for a camera that goes ahead, and -1 for one that goes behind. Other shots have neither.
pub(crate) fn goes(shot: &Shot) -> Option<f32> {
    let has = |one: Move| shot.moves.contains(&one);
    if has(Move::Lead) { Some(1.0) } else { has(Move::Chase).then_some(-1.0) }
}

/// The way from the subject to its camera over the ground: `distance` metres along the way that the subject takes.
pub(crate) fn away(stage: &Stage<'_>, shot: &Shot, time: f32, distance: f32, facing: f32) -> Option<Vec3> {
    let ahead = goes(shot)?;
    let mut sum = Vec2::ZERO;
    for share in [-1.0_f32, -0.5, 0.0, 0.5, 1.0] {
        let near = share.mul_add(CALM, time);
        sum += along(stage, shot, near, distance, ahead, facing)? - place(stage, shot, near)?;
    }
    // A corner that is cut brings the camera nearer. It never comes so near that the subject fills the lens.
    let way = sum / 5.0;
    let way = if way.length() < distance * 0.55 {
        way.normalize_or(forward(facing).truncate() * ahead) * distance * 0.55
    } else {
        way
    };
    Some(way.extend(0.0))
}

/// The place this far along the way, or straight on from where it ends.
fn along(stage: &Stage<'_>, shot: &Shot, time: f32, distance: f32, ahead: f32, facing: f32) -> Option<Vec2> {
    let mut here = place(stage, shot, time)?;
    let mut way = kept(stage, shot, time, ahead).unwrap_or_else(|| forward(facing).truncate() * ahead);
    let mut left = distance;
    for look in 1..=LOOKS {
        let next = place(stage, shot, (ahead * STEP).mul_add(f32::from(look), time))?;
        let gone = here.distance(next);
        if gone >= left {
            return Some(here.lerp(next, left / gone));
        }
        if gone > 0.02 {
            way = (next - here) / gone;
        }
        left -= gone;
        here = next;
    }
    Some(here + way * left)
}

/// The way that somebody who stands has come, so that the camera stays where the run left it.
fn kept(stage: &Stage<'_>, shot: &Shot, time: f32, ahead: f32) -> Option<Vec2> {
    let mut here = place(stage, shot, time)?;
    for look in 1..=LOOKS {
        let before = place(stage, shot, (-ahead * STEP).mul_add(f32::from(look), time))?;
        if here.distance(before) > 0.02 {
            return Some((here - before).normalize());
        }
        here = before;
    }
    None
}

pub(super) fn place(stage: &Stage<'_>, shot: &Shot, time: f32) -> Option<Vec2> {
    // Nothing goes on before the scene starts.
    let time = time.max(0.0);
    stage.place(&shot.of, time).or_else(|| {
        let moment = stage.at(time);
        moment.props.iter().find(|prop| prop.id == shot.of).map(|prop| prop.centre.truncate())
    })
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::{Scene, from_json};

    use crate::view;

    /// Somebody who runs north, takes a corner to the east, and stops.
    fn corner(way: &str) -> Scene {
        let text = format!(
            r#"{{ "version": 1, "id": "run", "fps": 24, "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0,
            "actions": [ {{ "kind": "walk", "to": [0, 12], "pace": "run", "start": 0, "end": 4 }},
            {{ "kind": "walk", "to": [12, 12], "pace": "run", "start": 4, "end": 8 }} ] }} ],
            "shots": [ {{ "id": "runs", "from": 0, "seconds": 11, "of": "red", "size": "full", "lens": 28, "move": ["{way}"] }} ] }}"#
        );
        from_json(text.as_bytes()).unwrap()
    }

    #[test]
    fn the_camera_takes_the_corner_with_its_subject() {
        for (way, side) in [("lead", 1.0), ("chase", -1.0)] {
            let scene = corner(way);
            let stage = Stage::new(&scene);
            let at = |time: f32| {
                let red = stage.at(time).people[0].place;
                let camera = view(&stage, &scene.shots[0], time, 2.39).unwrap();
                ((camera.eye - red) * side, camera.project(red))
            };
            // Beside the way north at first, on the way east after it, and still there when the run is over.
            assert!(at(2.0).0.y > 2.0 && at(2.0).0.x.abs() < 0.5, "{way}: {}", at(2.0).0);
            for time in [7.0, 10.0] {
                assert!(at(time).0.x > 2.0 && at(time).0.y.abs() < 0.5, "{way} at {time}: {}", at(time).0);
            }
            for tenth in 0_u8..110 {
                let time = f32::from(tenth) / 10.0;
                assert!(at(time).1.x.abs() < 0.5, "{way} at {time}: {}", at(time).1);
            }
        }
    }
}
