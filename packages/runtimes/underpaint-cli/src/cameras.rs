//! Nearby camera alternatives. Change an entire shot coherently. Never move an actor or alter a cut.
use block_in_camera::View;
use block_in_schema::{Angle, Shot, Side};

pub(crate) struct Trial {
    pub shot: Shot,
    pub why: String,
}

/// Preference order breaks ties. No change to a zoom curve except one common scale.
pub(crate) fn alternatives(shot: &Shot, aspect: f32) -> Vec<Trial> {
    if shot.rig.is_some() {
        return Vec::new();
    }
    let mut trials = vec![];
    let mut offer = |mut trial: Shot, factor: f32, why: &str| {
        trial.lens *= factor;
        for lens in trial.path.iter_mut().filter_map(|s| s.lens.as_mut()) {
            *lens *= factor;
        }
        if std::iter::once(trial.lens)
            .chain(trial.path.iter().filter_map(|s| s.lens))
            .all(|mm| (10.0..=250.0).contains(&mm))
        {
            trials.push(Trial { shot: trial, why: format!("{why}, lens ×{factor:.2}") });
        }
    };
    for factor in [0.94, 0.86, 0.75, 1.1, 1.25, 0.68] {
        offer(shot.clone(), factor, "same angle");
    }
    if shot.path.is_empty() {
        // A declarative camera changes distance with lens. Try nearby sides on the same side of the line.
        for side in adjacent(shot.side) {
            let mut trial = shot.clone();
            trial.side = *side;
            for factor in [1.0, 0.8, 1.2] {
                offer(trial.clone(), factor, &format!("from {side:?}"));
            }
        }
        if !matches!(shot.angle, Angle::Overhead | Angle::Dutch | Angle::GroundLevel) {
            for angle in [Angle::EyeLevel, Angle::LowAngle, Angle::HighAngle] {
                if angle == shot.angle {
                    continue;
                }
                let mut trial = shot.clone();
                trial.angle = angle;
                offer(trial, 1.0, &format!("{angle:?}"));
            }
        }
    } else {
        for (x, y, why) in [(-1.0, 0.0, "left"), (1.0, 0.0, "right"), (0.0, 1.0, "up"), (0.0, -1.0, "down")] {
            for (eye, amount) in [(false, 0.07), (false, 0.16), (false, 0.30), (true, 0.12), (true, 0.24)] {
                let mut trial = shot.clone();
                for key in &mut trial.path {
                    let view = View::new(
                        key.eye.into(),
                        key.at.into(),
                        key.lens.unwrap_or(shot.lens),
                        aspect,
                        key.roll.unwrap_or(0.0),
                    );
                    let distance = view.eye.distance(key.at.into());
                    let span = distance * 36.0 / view.lens.max(1.0);
                    let offset = (view.right * x + view.up * (y / aspect)) * span * amount;
                    let target = if eye { &mut key.eye } else { &mut key.at };
                    for (value, delta) in target.iter_mut().zip(offset.to_array()) {
                        *value += delta;
                    }
                }
                let change = if eye { "move" } else { "aim" };
                for factor in [1.0, 0.85] {
                    offer(trial.clone(), factor, &format!("{change} {why} by {:.0}% of frame", amount * 100.0));
                }
            }
        }
    }
    trials
}

/// Keep the camera move but shift it toward the front of the speaker, including vertical gaze.
/// Keeping the offset constant avoids making the camera follow every tiny head movement.
pub(crate) fn dialogue(stage: &block_in_motion::Stage<'_>, shot: &Shot) -> Vec<Trial> {
    if shot.rig.is_some() || shot.path.is_empty() {
        return vec![];
    }
    let time = shot.from + shot.seconds * 0.5;
    let moment = stage.filmed(shot, time);
    let Some(actor) = moment.people.iter().find(|p| p.id == shot.of) else {
        return vec![];
    };
    let Ok(view) = crate::film::camera(stage, shot, time) else {
        return vec![];
    };
    let eyes = actor.marks.eyes;
    let offset = view.eye - eyes;
    let distance = offset.length();
    let mut trials = vec![];
    for share in [0.35, 0.5, 0.65, 0.8] {
        let toward = offset.lerp(actor.face * distance, share).normalize_or_zero();
        if toward.length_squared() < 0.5 {
            continue;
        }
        for height in [0.0, 0.2, -0.2] {
            let delta = (toward + view.up * height).normalize_or_zero() * distance - offset;
            let mut trial = shot.clone();
            for key in &mut trial.path {
                for (value, d) in key.eye.iter_mut().zip(delta.to_array()) {
                    *value += d;
                }
            }
            for factor in [1.0, 1.12, 1.25] {
                let mut framed = trial.clone();
                framed.lens *= factor;
                for lens in framed.path.iter_mut().filter_map(|k| k.lens.as_mut()) {
                    *lens *= factor;
                }
                if framed.lens <= 250.0 && framed.path.iter().all(|k| k.lens.is_none_or(|l| l <= 250.0)) {
                    trials.push(Trial {
                        shot: framed,
                        why: format!("toward face {:.0}%, rise {height:.1}, lens ×{factor:.2}", share * 100.0),
                    });
                }
            }
        }
    }
    // Explore a lower or higher reverse without crossing a listener on the line of action.
    for vertical in [-0.45, -0.75, -1.0, 0.45, 0.75, 1.0] {
        for across in [0.0, 0.25, -0.25, 0.5, -0.5] {
            let delta = (view.up * vertical + view.right * across) * distance;
            let mut trial = shot.clone();
            for key in &mut trial.path {
                for (value, d) in key.eye.iter_mut().zip(delta.to_array()) {
                    *value += d;
                }
            }
            trials.push(Trial {
                shot: trial,
                why: format!("reverse across {across:.2}, rise {vertical:.2} in units of subject distance"),
            });
        }
    }
    trials
}

/// Shift only the aim at existing keys. A smooth window anticipates a sudden change of height
/// and keeps the picture from chasing each individual footstep.
pub(crate) fn follow(stage: &block_in_motion::Stage<'_>, shot: &Shot, aspect: f32) -> Vec<Trial> {
    if shot.rig.is_some() || shot.path.len() < 2 || matches!(shot.operator, block_in_schema::Operator::Locked) {
        return vec![];
    }
    let mut corrections = vec![];
    for key in &shot.path {
        let moment = stage.filmed(shot, key.time);
        let Some(person) = moment.people.iter().find(|p| p.id == shot.of) else {
            return vec![];
        };
        let view =
            View::new(key.eye.into(), key.at.into(), key.lens.unwrap_or(shot.lens), aspect, key.roll.unwrap_or(0.0));
        let span = view.eye.distance(key.at.into()) * 18.0 / view.lens;
        let [top, bottom] = [person.marks.crown, person.marks.feet].map(|p| view.project(p));
        if top.z < 0.05 || bottom.z < 0.05 {
            return vec![];
        }
        let overflow = |a: f32, b: f32| (a.max(b) - 0.72).max(0.0) + (a.min(b) + 0.72).min(0.0);
        let shift = view.right * overflow(top.x, bottom.x).clamp(-0.5, 0.5)
            + view.up * overflow(top.y, bottom.y).clamp(-0.8, 0.8) / aspect;
        corrections.push((key.time, shift * span));
    }
    let mut trials = vec![];
    for follow in [0.7, 1.0] {
        for factor in [1.0, 0.92, 0.84, 0.76] {
            let mut trial = shot.clone();
            if trial.lens * factor < 10.0 || trial.path.iter().any(|k| k.lens.is_some_and(|l| l * factor < 10.0)) {
                continue;
            }
            trial.lens *= factor;
            for key in &mut trial.path {
                if let Some(lens) = &mut key.lens {
                    *lens *= factor;
                }
                let mut total = 0.0;
                let mut sum = corrections[0].1 * 0.0;
                for &(time, offset) in &corrections {
                    let weight = (1.0 - (key.time - time).abs() / 0.65).max(0.0);
                    sum += offset * weight;
                    total += weight;
                }
                for (v, d) in key.at.iter_mut().zip((sum * (follow / total)).to_array()) {
                    *v += d;
                }
            }
            trials.push(Trial {
                shot: trial,
                why: format!("follow projected body {:.0}%, lens ×{factor:.2}", follow * 100.0),
            });
        }
    }
    trials
}

const fn adjacent(side: Side) -> &'static [Side] {
    use Side::{BackLeft, BackRight, Behind, Front, FrontLeft, FrontRight, Left, Right};
    match side {
        Front => &[FrontLeft, FrontRight],
        FrontLeft => &[Front, Left],
        Left => &[FrontLeft, BackLeft],
        BackLeft => &[Left, Behind],
        Behind => &[BackLeft, BackRight],
        BackRight => &[Behind, Right],
        Right => &[FrontRight, BackRight],
        FrontRight => &[Front, Right],
    }
}
