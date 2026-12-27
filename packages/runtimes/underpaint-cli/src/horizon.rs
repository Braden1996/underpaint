//! Follow a performer's moving ground through the roll of a keyed camera.

use block_in_camera::View;
use block_in_draw::{Guide, measure_with_masks};
use block_in_motion::{Stage, bearing_of, glide, smooth, turn_between};
use block_in_schema::{Operator, Scene, Shot, Stand};

/// Degrees per second of added roll between stands. The orbit can pass right over the subject.
const RATE: f32 = 280.0;
/// Do not try to read the floor while looking almost along its normal.
const INTO: f32 = 0.7;
const WINDOW: f32 = 0.14;

/// Split the cost of a fast reversal between the approach and the recovery. Propagating
/// the limits both ways avoids a camera that follows the subject half a second late.
fn balance(path: &[Stand], offsets: &[f32]) -> Vec<f32> {
    let mut limits: Vec<_> = offsets.iter().map(|&value| [value, value]).collect();
    let mut limit = |here: usize, near: usize| {
        let budget = RATE * (path[near].time - path[here].time).abs();
        limits[here][0] = limits[here][0].min(limits[near][0] + budget);
        limits[here][1] = limits[here][1].max(limits[near][1] - budget);
    };
    for index in 1..path.len() {
        limit(index, index - 1);
    }
    for index in (1..path.len()).rev() {
        limit(index - 1, index);
    }
    path.iter()
        .map(|key| {
            let start = path.partition_point(|k| k.time < key.time - WINDOW);
            let end = path.partition_point(|k| k.time <= key.time + WINDOW);
            let (mut sum, mut total) = (0.0, 0.0);
            for (other, [low, high]) in path[start..end].iter().zip(&limits[start..end]) {
                let weight = smooth(1.0 - (key.time - other.time).abs() / WINDOW);
                sum += weight * (low + high) * 0.5;
                total += weight;
            }
            sum / total
        })
        .collect()
}

pub(crate) fn level(scene: &Scene, shot_index: usize) -> Option<Scene> {
    let shot = scene.shots.get(shot_index)?;
    let path = &shot.path;
    if shot.rig.is_some()
        || path.len() < 2
        || shot.image.is_some()
        || !shot.allow.is_empty()
        || shot.operator == Operator::Locked
    {
        return None;
    }
    let floor = scene.cast.iter().find(|person| person.id == shot.of)?.on.as_ref()?;
    let stage = Stage::new(scene);
    let authored = |time| glide(path.iter().filter_map(|k| Some((k.time, [k.roll?]))), time).map_or(0.0, |[roll]| roll);
    let modest = path.iter().all(|k| k.roll.unwrap_or_default().abs() <= 5.0);
    let mut needed = false;
    let mut offsets = Vec::with_capacity(path.len());
    let mut previous = 0.0;
    for (i, key) in path.iter().enumerate() {
        let time = key.time;
        let up = stage.at(time).props.iter().find(|prop| prop.id == *floor)?.axes[2];
        let camera = crate::film::camera(&stage, shot, time).ok()?;
        if up.dot(camera.ahead).abs() > INTO || camera.ahead.z.abs() > 0.98 {
            continue;
        }
        let level = View::new(camera.eye, camera.eye + camera.ahead, camera.lens, camera.aspect, 0.0);
        let right = camera.ahead.cross(up).normalize_or(level.right);
        let ideal = bearing_of([-right.dot(level.up), right.dot(level.right)].into());
        let delta = turn_between(key.roll.unwrap_or_else(|| authored(time)), ideal);
        needed |= up.z < 0.766_044_44 && delta.abs() > 40.0;
        let correction = if up.z > 0.999_99 {
            0.0
        } else if modest {
            ideal
        } else {
            delta
        };
        let value = previous + turn_between(previous, correction);
        // Bridge only a short passage through the pole, with reliable readings on both sides.
        if offsets.len() < i {
            let start = offsets.len().checked_sub(1)?;
            let span = time - path[start].time;
            if span <= 0.0 || span > 0.5 {
                return None;
            }
            for missing in &path[start + 1..i] {
                offsets.push(previous + (value - previous) * (missing.time - path[start].time) / span);
            }
        }
        offsets.push(value);
        previous = value;
    }
    if !needed || offsets.len() != path.len() {
        return None;
    }
    let mut proposal = scene.clone();
    let shifts = balance(path, &offsets);
    for (i, key) in proposal.shots[shot_index].path.iter_mut().enumerate() {
        // The camera interpolates only keys that actually have a roll. Pin a neighbour
        // on either side even if the author left that key's roll implicit.
        if shifts[i.saturating_sub(1)..(i + 2).min(path.len())].iter().any(|v| v.abs() > 0.001) {
            key.roll = Some(key.roll.unwrap_or_else(|| authored(key.time)) + shifts[i]);
        }
    }
    Some(proposal)
}

/// Include the whole silhouette, even where it would spill past the rolled frame.
/// Half the focal length measures twice the intended field in each direction.
fn margins(stage: &Stage<'_>, shot: &Shot, time: f32, factor: f32) -> Option<([f32; 3], f32)> {
    const WIDTH: usize = 240;
    const HEIGHT: usize = 120;
    let view = crate::film::camera(stage, shot, time).ok()?;
    let moment = stage.filmed(shot, time);
    let floor = stage.scene().cast.iter().find(|actor| actor.id == shot.of)?.on.as_ref()?;
    let up = moment.props.iter().find(|prop| prop.id == *floor)?.axes[2];
    let primary = moment.people.iter().position(|person| person.id == shot.of)?;
    let mut ids = vec![u32::try_from(primary).ok()? + 2];
    for (index, person) in moment.people.iter().enumerate() {
        let waist = view.project(person.marks.waist);
        if index != primary && waist.z > 0.1 && waist.x.abs() <= 1.5 && waist.y.abs() <= 1.5 {
            ids.push(u32::try_from(index).ok()? + 2);
        }
    }
    let wide = View { lens: view.lens * 0.5, ..view };
    let (_, masks) = measure_with_masks(&moment, &wide, WIDTH, HEIGHT, Guide::Plain, &ids);
    let mut low = [2.0_f32; 2];
    let mut high = [-2.0_f32; 2];
    let mut hero = None;
    for mask in masks {
        for (index, _) in mask.iter().enumerate().filter(|(_, inside)| **inside) {
            let x = f32::from(u16::try_from(index % WIDTH).ok()?) + 0.5;
            let y = f32::from(u16::try_from(index / WIDTH).ok()?) + 0.5;
            for (axis, value) in [x / 60.0 - 2.0, 2.0 - y / 30.0].into_iter().enumerate() {
                low[axis] = low[axis].min(value);
                high[axis] = high[axis].max(value);
            }
        }
        if hero.is_none() {
            hero = Some((low, high));
        }
    }
    // Close to the pole, changing aim would change which frames can measure the horizon.
    let pan = smooth((INTO - up.dot(view.ahead).abs()) / 0.22);
    let (first, last) = hero?;
    let mut span = 0.0_f32;
    for axis in 0..2 {
        let radius = (high[axis] - low[axis]) * 0.5;
        let centre = f32::midpoint(high[axis], low[axis]);
        span = span.max(radius + centre.abs() * (1.0 - pan));
    }
    let scale = (0.88 / span.max(0.01)).min(1.0) * factor;
    // The area guard requires nearly half the previous screen area.
    let scale = scale.clamp(0.74, 1.0);
    let shift = |axis: usize| {
        let room = 0.86 / scale;
        let centre = f32::midpoint(high[axis], low[axis]);
        let group = centre.signum() * (high[axis].max(-low[axis]) - room).clamp(0.0, centre.abs());
        let left = last[axis] - room;
        let right = first[axis] + room;
        let target = if left <= right { group.clamp(left, right) } else { f32::midpoint(left, right) };
        pan * target.clamp(-0.55, 0.55)
    };
    let angle = (view.right * shift(0) + view.up * (shift(1) / view.aspect)) * (18.0 / view.lens);
    Some((angle.to_array(), scale))
}

/// Try a wider roll without moving the camera across the action.
pub(crate) fn framed(scene: &Scene, shot_index: usize, factor: f32, share: f32) -> Option<Scene> {
    let mut proposal = level(scene, shot_index)?;
    let path = &scene.shots[shot_index].path;
    for (old, key) in path.iter().zip(&mut proposal.shots[shot_index].path) {
        if let Some(roll) = key.roll
            && old.roll != key.roll
        {
            let from = glide(path.iter().filter_map(|k| Some((k.time, [k.roll?]))), key.time).unwrap_or_default()[0];
            key.roll = Some((roll - from).mul_add(share, from));
        }
    }
    let guide = block_in_lint::guided(&proposal);
    let stage = Stage::new(&guide);
    let shot = &guide.shots[shot_index];
    let path = &shot.path;
    let mut adjustments = vec![];
    for (old, key) in scene.shots[shot_index].path.iter().zip(path) {
        let change = if old.roll == key.roll { ([0.0; 3], 1.0) } else { margins(&stage, shot, key.time, factor)? };
        adjustments.push(change);
    }
    for (i, key) in proposal.shots[shot_index].path.iter_mut().enumerate() {
        let range = i.saturating_sub(1)..(i + 2).min(path.len());
        if range.clone().all(|j| scene.shots[shot_index].path[j].roll == path[j].roll) {
            continue;
        }
        let mut shift = [0.0; 3];
        let mut total = 0.0;
        let mut scale = 1.0_f32;
        for j in range {
            let weight = smooth(1.0 - (key.time - path[j].time).abs() / WINDOW);
            total += weight;
            for (sum, delta) in shift.iter_mut().zip(adjustments[j].0) {
                *sum += delta * weight;
            }
            scale = scale.min(1.0 + weight * (adjustments[j].1 - 1.0));
        }
        let view = crate::film::camera(&stage, shot, key.time).ok()?;
        let distance = view.eye.distance(key.at.into());
        for (value, delta) in key.at.iter_mut().zip(shift) {
            *value += delta * distance / total;
        }
        key.lens = Some((view.lens * scale).max(10.0));
    }
    Some(proposal)
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::{Scene, from_json};

    use super::{framed, level};

    fn turning() -> Scene {
        from_json(
            br#"{"version":1,"id":"turn","fps":24,
            "props":[{"id":"deck","at":[0,0],"size":[4,4,0.1],"moves":[
                {"time":1,"tilt":[0,0]},{"time":2,"tilt":[0,90]}]}],
            "cast":[{"id":"runner","height":1.7,"at":[0,0],"facing":0,"on":"deck"}],
            "shots":[{"id":"still","from":0,"seconds":1,"of":"runner","size":"full","lens":24},
                {"id":"follow","from":1,"seconds":2,"of":"runner","size":"full","lens":24,
                 "path":[{"time":1,"eye":[0,-6,1],"at":[0,0,1],"roll":2},
                         {"time":1.5,"eye":[0,-6,1],"at":[0,0,1]},
                         {"time":2,"eye":[0,-6,1],"at":[0,0,1]},
                         {"time":3,"eye":[0,-6,1],"at":[0,0,1],"roll":2}]},
                {"id":"after","from":3,"seconds":1,"of":"runner","size":"full","lens":24}]}"#,
        )
        .unwrap()
    }

    #[test]
    fn roll_follows_the_ground_keeps_the_operators_offset_and_stops_at_the_cut() {
        let source = turning();
        let proposal = level(&source, 1).unwrap();
        assert_eq!(source.shots[0], proposal.shots[0]);
        assert_eq!(source.shots[2], proposal.shots[2]);
        let shot = &proposal.shots[1];
        assert_eq!(shot.path[0].roll, Some(2.0));
        assert!((shot.path[2].roll.unwrap() - 92.0).abs() < 0.01);
        let stage = Stage::new(&proposal);
        for time in [1.0, 1.5, 2.0, 2.5] {
            let up = stage.at(time).props[0].axes[2];
            let view = crate::film::camera(&stage, shot, time).unwrap();
            assert!(up.dot(view.up) > 0.999);
        }
        assert!(level(&proposal, 1).is_none());
    }

    #[test]
    fn no_roll_for_an_exception_a_plate_or_a_view_down_the_normal() {
        let mut scene = turning();
        scene.shots[1].image = Some("background.jpg".into());
        assert!(level(&scene, 1).is_none());
        scene.shots[1].image = None;
        scene.shots[1].allow.insert("seems-to-float".into(), "Deliberate".into());
        assert!(level(&scene, 1).is_none());
        scene.shots[1].allow.clear();
        for key in &mut scene.shots[1].path {
            key.eye = [-6.0, 0.0, 1.0];
        }
        assert!(level(&scene, 1).is_none());
    }

    #[test]
    fn reframing_keeps_the_eye_on_the_same_side_and_leaves_other_shots_alone() {
        let source = turning();
        let framed = framed(&source, 1, 0.85, 1.0).unwrap();
        let shot = &framed.shots[1];
        assert_eq!(framed.shots[0], source.shots[0]);
        assert_eq!(framed.shots[2], source.shots[2]);
        assert!(shot.path[2].lens.unwrap() < shot.lens);
        for (before, after) in source.shots[1].path.iter().zip(&shot.path) {
            assert_eq!(before.eye, after.eye);
            assert_eq!(before.time.to_bits(), after.time.to_bits());
        }
    }
}
