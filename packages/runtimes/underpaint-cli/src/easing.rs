//! Reduce acceleration spikes on the actual interpolated path, between keys as well as at keys.
use block_in_motion::glide;
use block_in_schema::{Key, Scene};

use crate::{film, kinematics::Check};

fn position(key: &Key, check: Check) -> [f32; 2] {
    if check == Check::Floor { [key.lift.unwrap_or_default(), 0.0] } else { key.at.unwrap_or_default() }
}

fn put(key: &mut Key, check: Check, point: [f32; 2]) {
    if check == Check::Floor {
        key.lift = Some(point[0]);
    } else {
        key.at = Some(point);
    }
}

/// Cubic interpolation reads the neighbours of each bounding key. Only this small window changes.
fn cost(keys: &[Key], times: &[f32], step: f32, check: Check) -> f32 {
    let point = |time| glide(keys.iter().map(|key| (key.time, position(key, check))), time).unwrap_or_default();
    let mut cost = 0.0;
    for &time in times {
        let [prior, here, next] = [time - step, time, time + step].map(point);
        let [x, y] = [0, 1].map(|d| (next[d] - here[d]) - (here[d] - prior[d]));
        let push = x.hypot(y) / (step * step * check.limit());
        cost += (push - 0.72).max(0.0).powi(2) + 5.0 * (push - 1.0).max(0.0).powi(2);
    }
    cost
}

pub(crate) fn ease(keys: &mut [Key], check: Check, events: &[f32], scene: &Scene) -> usize {
    let original = keys.to_vec();
    let step = 1.0 / f32::from(scene.fps);
    let mut times = Vec::new();
    for shot in &scene.shots {
        let frames = film::times(scene, shot).map(|t| t + shot.from).collect::<Vec<_>>();
        times.extend(frames.windows(3).map(|triple| triple[1]));
    }
    times.sort_by(f32::total_cmp);
    let bound = if check == Check::Floor { 0.075 } else { 0.14 };
    // Keep exact stops and all four interpolation keys at each named cause. Never turn an impact into a glide.
    let mut work = Vec::new();
    for i in 1..keys.len().saturating_sub(1) {
        let (left, right) = (keys[i - 1].time, keys[i + 1].time);
        let start = keys[i.saturating_sub(2)].time;
        let end = keys[(i + 2).min(keys.len() - 1)].time;
        if left < 0.0 || right - left > 0.32 || events.iter().any(|t| (start..=end).contains(t)) {
            continue;
        }
        let from = times.partition_point(|t| *t < start - step);
        let to = times.partition_point(|t| *t <= end + step);
        if from == to {
            continue;
        }
        let range = i.saturating_sub(4)..(i + 5).min(keys.len());
        work.push((i, range, &times[from..to]));
    }

    // A carrier changes all the passengers at once. Diffuse a cusp across adjacent keys together.
    if check == Check::Floor {
        for _ in 0..5 {
            let last = keys.to_vec();
            for &(i, _, _) in &work {
                let [a, b, c] = [i - 1, i, i + 1].map(|j| last[j].lift.unwrap_or_default());
                let (early, late) = (last[i].time - last[i - 1].time, last[i + 1].time - last[i].time);
                if early.min(late) < 0.001 || early.max(late) > 0.16 || (a - b).abs() < 1e-6 || (b - c).abs() < 1e-6 {
                    continue;
                }
                let push = (c - b) / late - (b - a) / early;
                if push.abs() < 0.45 * check.limit() * f32::midpoint(early, late) {
                    continue;
                }
                let middle = (a * late + c * early) / (early + late);
                let start = original[i].lift.unwrap_or_default();
                keys[i].lift = Some((b + (middle - b) * 0.55).clamp(start - bound, start + bound));
            }
        }
        return keys.iter().zip(original).filter(|(a, b)| **a != *b).count();
    }
    for scale in [0.4, 0.25, 0.16, 0.1, 0.06, 0.03, 0.015, 0.008, 0.005, 0.003] {
        for &(i, ref range, samples) in &work {
            let loss = |keys: &[Key]| cost(&keys[range.clone()], samples, step, check);
            let mut score = loss(keys);
            if score < 0.00001 {
                continue;
            }
            let start = position(&original[i], check);
            let mut best = position(&keys[i], check);
            for axis in 0..2 {
                let [a, b] = [i - 1, i + 1].map(|j| position(&keys[j], check)[axis]);
                let here = best[axis];
                if (here - a).abs() < 1e-6
                    || (here - b).abs() < 1e-6
                    || (check == Check::Drive && (a - here) * (b - here) > 0.0)
                {
                    continue;
                }
                for sign in [-1.0, 1.0] {
                    let value = here + sign * bound * scale;
                    let mut trial = best;
                    trial[axis] = value;
                    let drift = (trial[0] - start[0]).hypot(trial[1] - start[1]);
                    if drift > bound || (check == Check::Drive && !(a.min(b)..a.max(b)).contains(&value)) {
                        continue;
                    }
                    put(&mut keys[i], check, trial);
                    let proposed = loss(keys);
                    if proposed + 1e-6 < score {
                        score = proposed;
                        best = trial;
                    }
                }
                put(&mut keys[i], check, best);
            }
        }
    }
    keys.iter().zip(original).filter(|(a, b)| **a != *b).count()
}
