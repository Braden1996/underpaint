//! Positions and aiming points before the first cue.

use block_in_motion::{Moment, Stage, forward, weighed};
use block_in_schema::{CameraAnchor, CameraBase, CameraHorizon, Scene, Shot};
use glam::{Mat3, Quat, Vec3};

use crate::{View, group, subject, travel};

pub(super) fn start(
    stage: &Stage<'_>,
    shot: &Shot,
    base: &CameraBase,
    time: f32,
    aspect: f32,
) -> Option<(View, Vec3, f32)> {
    let current = subject(&stage.at(time), shot)?;
    let setup = |eye: Vec3, at: Vec3, roll| {
        (eye.distance_squared(at) > 1e-10).then(|| (View::new(eye, at, shot.lens, aspect, 0.0), at, roll))
    };
    match base {
        CameraBase::Subject => {
            let (eye, at, _, roll) = crate::setup(stage, shot, time, aspect)?;
            setup(eye, at, roll)
        }
        CameraBase::Fixed { eye, at } => setup((*eye).into(), (*at).into(), 0.0),
        CameraBase::Route { offset, smoothing, look_ahead, delay } => {
            let eye_time = (time - delay).max(shot.from);
            let offset = Vec3::from(*offset);
            let (mut eye, mut at) = (Vec3::ZERO, Vec3::ZERO);
            let times = sample(shot, eye_time, *smoothing);
            let airborne = simulated(stage.scene(), &shot.of);
            for &when in &times {
                let target = subject(&stage.at(when), shot)?;
                let ahead = tangent(stage, shot, when, target.facing, airborne)?;
                let (right, up) = if airborne {
                    let right = across(ahead, Vec3::Z, Vec3::X);
                    (right, right.cross(ahead))
                } else {
                    (ahead.cross(Vec3::Z), Vec3::Z)
                };
                eye += target.centre + ahead * offset.y + right * offset.x + up * offset.z;
                let look = (when + look_ahead).min(shot.from + shot.seconds);
                at += subject(&stage.at(look), shot)?.centre;
            }
            let scale = f32::from(u8::try_from(times.len()).ok()?);
            let (mut camera, at, roll) = setup(eye / scale, at / scale, 0.0)?;
            if airborne {
                level(&mut camera, Vec3::Z, Vec3::X);
            }
            Some((camera, at, roll))
        }
        CameraBase::Mount { host, anchor, offset, aim, horizon, smoothing } => {
            let times = sample(shot, time, *smoothing);
            let frame = |when| anchor_frame(&stage.at(when), host, *anchor);
            if simulated(stage.scene(), host) {
                let (place, basis) = stabilise(&times, frame)?;
                let eye = place + basis * Vec3::from(*offset);
                let at = aim.map_or(current.centre, |local| place + basis * Vec3::from(local));
                let (mut camera, at, roll) = setup(eye, at, 0.0)?;
                let horizon = if *horizon == CameraHorizon::Host { basis } else { Mat3::IDENTITY };
                level(&mut camera, horizon.z_axis, horizon.x_axis);
                return Some((camera, at, roll));
            }
            let mut eye = Vec3::ZERO;
            let mut at = Vec3::ZERO;
            let mut up = Vec3::ZERO;
            for &when in &times {
                let (place, basis) = frame(when)?;
                eye += place + basis * Vec3::from(*offset);
                at += aim.map_or(current.centre, |local| place + basis * Vec3::from(local));
                up += basis.z_axis;
            }
            let scale = f32::from(u8::try_from(times.len()).ok()?);
            let (mut camera, at, roll) = setup(eye / scale, at / scale, 0.0)?;
            if *horizon == CameraHorizon::Host {
                camera.right = camera.ahead.cross(up).normalize_or(camera.right);
                camera.up = camera.right.cross(camera.ahead);
            }
            Some((camera, at, roll))
        }
        CameraBase::Group { targets, margin, headroom, screen } => {
            let fit = group::Fit { targets, margin: *margin, headroom: *headroom, screen: *screen };
            let (camera, pivot) = fit.camera(stage, shot, time, aspect)?;
            Some((camera, pivot, 0.0))
        }
    }
}

/// A simulated prop, a part carried by one, or somebody riding one.
fn simulated(scene: &Scene, name: &str) -> bool {
    let support = scene.cast.iter().find(|p| p.id == name).and_then(|p| p.on.as_deref()).unwrap_or(name);
    scene.props.iter().find(|p| p.id == support).and_then(|p| weighed(scene, p)).is_some()
}

/// Looking along the up axis gives no horizon. Use the host or world right instead of amplifying roundoff.
fn across(ahead: Vec3, up: Vec3, right: Vec3) -> Vec3 {
    let axis = ahead.cross(up);
    if axis.length_squared() > 1e-6 {
        axis.normalize()
    } else {
        right.reject_from_normalized(ahead).normalize_or(Vec3::X)
    }
}

fn level(camera: &mut View, up: Vec3, right: Vec3) {
    camera.right = across(camera.ahead, up, right);
    camera.up = camera.right.cross(camera.ahead);
}

/// Smooth the rigid transform before applying the local offset. Averaging the ends of a rotating arm
/// would draw the camera into its host. Weight rotations by their alignment with the centre sample,
/// so opposite representations of one quaternion contribute equally and a half-turn cannot cancel it.
fn stabilise(times: &[f32], frame: impl Fn(f32) -> Option<(Vec3, Mat3)>) -> Option<(Vec3, Mat3)> {
    let middle = times.len() / 2;
    let (mut place, basis) = frame(times[middle])?;
    if times.len() == 1 {
        return Some((place, basis));
    }
    let centre = Quat::from_mat3(&basis);
    let mut total = centre;
    for (index, &when) in times.iter().enumerate() {
        if index != middle {
            let (position, axes) = frame(when)?;
            let turn = Quat::from_mat3(&axes);
            place += position;
            total += turn * centre.dot(turn);
        }
    }
    let count = f32::from(u8::try_from(times.len()).ok()?);
    Some((place / count, Mat3::from_quat(total.normalize())))
}

/// Use the last direction of travel at a stop, the next at a standing start and facing if stationary.
fn tangent(stage: &Stage<'_>, shot: &Shot, time: f32, facing: f32, airborne: bool) -> Option<Vec3> {
    let place = |when| {
        if !airborne {
            return travel::place(stage, shot, when).map(|at| at.extend(0.0));
        }
        let moment = stage.at(when);
        moment
            .people
            .iter()
            .find(|p| p.id == shot.of)
            .map(|p| p.place)
            .or_else(|| moment.props.iter().find(|p| p.id == shot.of).map(|p| p.centre))
    };
    let here = place(time)?;
    // A collision can leave a resting body creeping by millimetres. Do not turn the camera
    // to follow that drift or let it choose a horizon on a vertical drop.
    let minimum = if airborne { 0.02 } else { 0.005 };
    let heading = |mut way: Vec3| {
        if airborne && way.z.abs() > minimum && way.truncate().length() <= minimum {
            way = Vec3::Z * way.z;
        }
        (way.length() > minimum).then(|| way.normalize())
    };
    let motion = |span: f32| -> Option<Vec3> {
        let from = place((time - span).max(shot.from))?;
        let to = place((time + span).min(shot.from + shot.seconds))?;
        heading(to - from).or_else(|| heading(here - from))
    };
    if let Some(direction) = motion(0.12) {
        return Some(direction);
    }
    for sign in [-1.0_f32, 1.0] {
        let mut span = 0.24;
        for _ in 0..24 {
            let when = sign.mul_add(span, time).clamp(shot.from, shot.from + shot.seconds);
            let way = (place(when)? - here) * sign;
            if let Some(direction) = heading(way) {
                return Some(direction);
            }
            if span >= shot.seconds {
                break;
            }
            span *= 1.5;
        }
    }
    Some(forward(facing))
}

fn sample(shot: &Shot, time: f32, window: f32) -> Vec<f32> {
    if window <= 0.0 {
        return vec![time];
    }
    [-1.0_f32, -0.5, 0.0, 0.5, 1.0]
        .into_iter()
        .map(|share| share.mul_add(window, time).clamp(shot.from, shot.from + shot.seconds))
        .collect()
}

/// Props use their centre. Actors have separate centres for eye and head mounts.
fn anchor_frame(moment: &Moment, host: &str, anchor: CameraAnchor) -> Option<(Vec3, Mat3)> {
    if anchor == CameraAnchor::Prop {
        let prop = moment.props.iter().find(|prop| prop.id == host)?;
        let [right, ahead, up] = prop.axes;
        return Some((prop.centre, Mat3::from_cols(right, ahead, up)));
    }
    let person = moment.people.iter().find(|person| person.id == host)?;
    let marks = &person.marks;
    let (place, ahead, up) = match anchor {
        CameraAnchor::Eyes => (marks.eyes, person.face, marks.crown - marks.chin),
        CameraAnchor::Head => (marks.eyes - person.face * (0.05 * person.skull), person.face, marks.crown - marks.chin),
        CameraAnchor::Chest => (marks.chest, person.chest, marks.shoulders - marks.chest),
        CameraAnchor::Prop => return None,
    };
    let right = ahead.cross(up).try_normalize()?;
    let up = right.cross(ahead).try_normalize()?;
    Some((place, Mat3::from_cols(right, up.cross(right), up)))
}
