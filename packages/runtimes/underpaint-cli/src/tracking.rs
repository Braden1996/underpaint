//! Tracking alternatives for moving groups. Plan the dolly on the floor the actors stand on.
//! In the world that floor may be moving faster than the actors, or rolling onto its side.

#[cfg(test)]
mod tests;

use block_in_camera::{View, span};
use block_in_motion::{Stage, bearing_of, glide, lerp, smooth, turn_between};
use block_in_schema::{Move, Operator, Scene, Shot, Size, Stand};
use glam::{Mat3, Vec3};

use crate::cameras::Trial;

const RATE: f32 = 10.0;

struct Sample {
    time: f32,
    origin: Vec3,
    axes: Mat3,
    // Ground track of the subject and middle of the visible group, in floor coordinates.
    root: Vec3,
    aim: Vec3,
    // Posed joints and their radii, in world coordinates.
    joints: Vec<(Vec3, f32)>,
}

fn sample(stage: &Stage<'_>, shot: &Shot, time: f32) -> Option<Sample> {
    let moment = stage.filmed(shot, time);
    let subject = moment.people.iter().find(|person| person.id == shot.of)?;
    let cast = &stage.scene().cast;
    let floor = &cast.iter().find(|person| person.id == shot.of)?.on;
    let (origin, axes) = if let Some(name) = floor {
        let base = moment.props.iter().find(|prop| prop.id == *name)?;
        let [right, forward, up] = base.axes;
        (base.centre, Mat3::from_cols(right, forward, up))
    } else {
        (Vec3::ZERO, Mat3::IDENTITY)
    };
    let local = |place: Vec3| axes.transpose() * (place - origin);
    let mut aim = Vec3::ZERO;
    let mut total = 0.0;
    let mut joints = vec![];
    for person in &moment.people {
        if !cast.iter().any(|actor| actor.id == person.id && &actor.on == floor) {
            continue;
        }
        let distance = subject.place.distance(person.place) / subject.height;
        let weight = smooth(2.6 - distance);
        if weight <= 0.0 {
            continue;
        }
        let marks = person.marks;
        let bottom = if shot.size == Size::MediumFull { marks.thighs } else { marks.feet };
        aim += local(bottom.midpoint(marks.crown)) * weight;
        total += weight;
        if weight > 0.5 {
            joints.extend([(marks.crown, 0.0), (bottom, 0.0)]);
            if shot.size != Size::MediumFull {
                for bone in &person.bones {
                    joints.extend([(bone.from, bone.from_radius), (bone.to, bone.to_radius)]);
                }
            }
        }
    }
    Some(Sample { time, origin, axes, root: local(subject.place).with_z(0.0), aim: aim / total, joints })
}

/// Symmetric filter. Reflect around the cut so tracking starts at running speed.
fn calm(points: &[Vec3], radius: usize) -> Vec<Vec3> {
    let last = points.len() - 1;
    (0..=last)
        .map(|index| {
            let mut sum = points[index];
            let mut weight = 1.0;
            for step in 1..=radius.min(last) {
                let before = if step > index { 2.0 * points[0] - points[step - index] } else { points[index - step] };
                let after = if index + step > last {
                    2.0 * points[last] - points[2 * last - index - step]
                } else {
                    points[index + step]
                };
                sum += before + after;
                weight += 2.0;
            }
            sum / weight
        })
        .collect()
}

/// Travel in metres around corners. A pause holds the dolly still. A cut partway
/// through a run extends the track along its tangent without borrowing the next shot.
struct Track {
    points: Vec<Vec3>,
    metres: Vec<f32>,
}

impl Track {
    fn new(samples: &[Sample]) -> Self {
        let points = calm(&samples.iter().map(|frame| frame.root).collect::<Vec<_>>(), 3);
        let mut metres = vec![0.0];
        for pair in points.windows(2) {
            metres.push(metres[metres.len() - 1] + pair[0].distance(pair[1]));
        }
        Self { points, metres }
    }

    fn at(&self, distance: f32) -> Vec3 {
        let last = self.points.len() - 1;
        let pair = if distance <= 0.0 {
            (0, self.metres.partition_point(|value| *value < 1.2).min(last))
        } else if distance >= self.metres[last] {
            (self.metres.partition_point(|value| *value < self.metres[last] - 1.2), last)
        } else {
            let end = self.metres.partition_point(|value| *value < distance);
            (end - 1, end)
        };
        let (start, end) = pair;
        let share = (distance - self.metres[start]) / (self.metres[end] - self.metres[start]).max(0.001);
        self.points[start].lerp(self.points[end], share)
    }

    fn dolly(&self, aim: &[Vec3], lead: f32, across: f32, rise: f32) -> Vec<Vec3> {
        let mut eyes = vec![];
        for (&metres, centre) in self.metres.iter().zip(aim) {
            let along = metres + lead;
            let position = self.at(along);
            let right = (self.at(along + 1.2) - self.at(along - 1.2)).cross(Vec3::Z).normalize_or_zero();
            eyes.push(position.with_z(centre.z + rise) + right * across);
        }
        calm(&eyes, 4)
    }

    /// Keep the side of the opening composition, including a camera travelling
    /// parallel to the runners. Pure lead and chase moves have no authored offset.
    fn offsets(&self, shot: &Shot, axes: Mat3) -> (f32, f32) {
        let Some(first) = shot.path.first() else {
            return if shot.moves.contains(&Move::Chase) { (-1.0, 0.0) } else { (1.0, 0.0) };
        };
        let offset = (axes.transpose() * (Vec3::from(first.eye) - Vec3::from(first.at))).with_z(0.0);
        let forward = (self.at(1.5) - self.at(0.0)).normalize_or(Vec3::Y);
        let toward = offset.normalize_or(forward);
        (toward.dot(forward), toward.dot(forward.cross(Vec3::Z)))
    }
}

/// Leave room for the nearest limb, including its thickness. Work at 18 mm so that
/// horizontal and vertical sensor coordinates scale linearly with focal length.
fn frame(sample: &Sample, eye: Vec3, aim: Vec3, aspect: f32, fill: f32) -> Option<Stand> {
    let world = |point: Vec3| sample.origin + sample.axes * point;
    let (eye, at) = (world(eye), world(aim));
    let level = View::new(eye, at, 18.0, aspect, 0.0);
    if (eye - at).length() < 1.0 || level.ahead.dot(sample.axes.z_axis).abs() > 0.65 {
        return None;
    }
    let right = level.ahead.cross(sample.axes.z_axis).normalize_or(level.right);
    let roll = bearing_of([-right.dot(level.up), right.dot(level.right)].into());
    let camera = View::new(eye, at, 18.0, aspect, roll);
    let mut bound = 0.01_f32;
    for &(joint, radius) in &sample.joints {
        let away = joint - eye;
        let depth = away.dot(camera.ahead) - radius;
        if depth < 0.1 {
            return None;
        }
        let width = away.dot(camera.right).abs() + radius;
        let height = away.dot(camera.up).abs() + radius;
        bound = bound.max(width.max(height * aspect) / depth);
    }
    let lens = Some((18.0 * fill / bound).clamp(10.0, 250.0));
    Some(Stand { time: sample.time, eye: eye.to_array(), at: at.to_array(), roll: Some(roll), lens })
}

/// A lens can open before a corner. Limit its rate in both directions so the
/// picture does not zoom in and out on every stride.
fn anticipate(path: &mut [Stand]) {
    let mut limit = 250.0_f32;
    for key in path.iter_mut().rev() {
        limit = key.lens.unwrap_or(limit).min(limit + 5.0 / RATE);
        key.lens = Some(limit);
    }
    for key in path {
        limit = key.lens.unwrap_or(limit).min(limit + 5.0 / RATE);
        key.lens = Some(limit);
    }
}

/// A soft guide stands in for the room swept out by a stunt. During a gravity
/// change it can project well beyond the joints. Allow extra space before the
/// floor starts turning, then ease the original framing back in after it settles.
fn reserve(path: &mut [Stand], samples: &[Sample]) {
    let mut margins = vec![0.0_f32; samples.len()];
    for (i, sample) in samples.iter().enumerate() {
        if sample.axes.z_axis.z < 0.96 {
            let from = i.saturating_sub(10);
            let end = (i + 11).min(samples.len());
            for (margin, other) in margins[from..end].iter_mut().zip(&samples[from..end]) {
                let near = (sample.time - other.time).abs();
                *margin = margin.max(smooth((1.0 - near) / 0.8));
            }
        }
    }
    for (key, margin) in path.iter_mut().zip(margins) {
        if let Some(lens) = &mut key.lens {
            *lens = (*lens * (1.0 - 0.29 * margin)).max(10.0);
        }
    }
}

/// Rejoin the authored path outside a change of gravity. Move the join out past
/// any crossing of the runners, so blending never sends the camera through them.
fn rejoin(shot: &Shot, path: &mut Vec<Stand>, samples: &[Sample]) -> Option<()> {
    let tipped = |sample: &Sample| sample.axes.z_axis.z < 0.98;
    let mut start = samples.iter().position(tipped)?;
    let mut end = samples.iter().rposition(tipped)?;
    let mut old = vec![];
    for key in path.iter() {
        let time = key.time;
        let eye = glide(shot.path.iter().map(|key| (key.time, key.eye)), time)?;
        let at = glide(shot.path.iter().map(|key| (key.time, key.at)), time)?;
        let lens = glide(shot.path.iter().filter_map(|key| Some((key.time, [key.lens?]))), time);
        let roll = glide(shot.path.iter().filter_map(|key| Some((key.time, [key.roll?]))), time);
        old.push((Vec3::from(eye), Vec3::from(at), lens.map_or(shot.lens, |v| v[0]), roll.map_or(0.0, |v| v[0])));
    }
    let aligned = |i: usize| {
        let at = Vec3::from(path[i].at);
        let offset = Vec3::from(path[i].eye) - at;
        (old[i].0 - at).dot(offset) > 0.55 * offset.length_squared()
    };
    while start > 0 && !aligned(start) {
        start -= 1;
    }
    while end + 1 < path.len() && !aligned(end) {
        end += 1;
    }
    let (from, to) = (path[start].time, path[end].time);
    if from < shot.from + 0.9 && to > shot.from + shot.seconds - 0.9 {
        return None;
    }
    let begin = if from < shot.from + 0.9 { shot.from } else { from - 0.9 };
    let finish = if to > shot.from + shot.seconds - 0.9 { shot.from + shot.seconds } else { to + 0.9 };
    let mut joined: Vec<_> = shot.path.iter().copied().take_while(|key| key.time < begin - 0.01).collect();
    for (mut key, (eye, at, lens, roll)) in path.iter().copied().zip(old) {
        if key.time < begin - 0.01 || key.time > finish + 0.01 {
            continue;
        }
        let before = if from < shot.from + 0.9 { 0.0 } else { from - key.time };
        let after = if to > shot.from + shot.seconds - 0.9 { 0.0 } else { key.time - to };
        let amount = smooth(before.max(after) / 0.9);
        key.eye = Vec3::from(key.eye).lerp(eye, amount).to_array();
        key.at = Vec3::from(key.at).lerp(at, amount).to_array();
        key.lens = Some(lerp(key.lens.unwrap_or(lens), lens, amount));
        let level = key.roll.unwrap_or(roll);
        key.roll = Some(level + turn_between(level, roll) * amount);
        joined.push(key);
    }
    joined.extend(shot.path.iter().copied().filter(|key| key.time > finish + 0.01));
    *path = joined;
    Some(())
}

pub(crate) fn alternatives(scene: &Scene, stage: &Stage<'_>, index: usize) -> Vec<Trial> {
    let Some(shot) = scene.shots.get(index) else { return vec![] };
    if scene.image.is_some()
        || shot.rig.is_some()
        || shot.image.is_some()
        || shot.operator == Operator::Locked
        || !matches!(shot.size, Size::Full | Size::Wide | Size::MediumFull)
        || (shot.path.is_empty() && !matches!(shot.moves.as_slice(), [Move::Lead | Move::Chase]))
        || shot
            .path
            .first()
            .is_some_and(|first| shot.path.iter().all(|key| Vec3::from(key.eye).distance(first.eye.into()) < 0.25))
        || !(0.5..=180.0).contains(&shot.seconds)
    {
        return vec![];
    }
    let times =
        (0..1800_u16).map(|i| f32::from(i) / RATE).take_while(|time| *time < shot.seconds - 0.04).chain([shot.seconds]);
    let Some(samples) = times.map(|time| sample(stage, shot, shot.from + time)).collect::<Option<Vec<_>>>() else {
        return vec![];
    };
    let track = Track::new(&samples);
    if track.metres.last().is_none_or(|length| *length < 1.5) {
        return vec![];
    }
    let (along, aside) = track.offsets(shot, samples[0].axes);
    let aspect = crate::film::aspect(scene);
    let aim = calm(&samples.iter().map(|sample| sample.aim).collect::<Vec<_>>(), 3);
    let mut trials = vec![];
    let fill = span(shot.size).share;
    for (distance, shift, rise, extra) in
        [(5.5, 0.0, 0.2, 0.0), (4.8, -0.8, 0.1, 0.08), (5.3, -0.25, 0.15, 0.08), (5.5, -0.12, 0.3, 0.12)]
    {
        let lead = along * distance - aside * shift;
        let across = aside * distance + along * shift;
        let eyes = track.dolly(&aim, lead, across, rise);
        let Some(mut path) = samples
            .iter()
            .zip(eyes)
            .zip(&aim)
            .map(|((sample, eye), &at)| frame(sample, eye, at, aspect, fill + extra))
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        anticipate(&mut path);
        reserve(&mut path, &samples);
        for patch in [false, true] {
            let mut trial = shot.clone();
            trial.path.clone_from(&path);
            if patch && rejoin(shot, &mut trial.path, &samples).is_none() {
                continue;
            }
            let mut previous = 0.0;
            for key in &mut trial.path {
                if let Some(roll) = &mut key.roll {
                    previous += turn_between(previous, *roll);
                    *roll = previous;
                }
            }
            trial.moves.clear();
            let part = if patch { "through the floor turn" } else { "throughout" };
            let why = format!("track group {part}, lead {lead:.1} m, offset {across:.1} m, rise {rise:.2} m");
            trials.push(Trial { shot: trial, why });
        }
    }
    trials
}
