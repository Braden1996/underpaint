//! Sample the original shot at any time, including in the middle of a take.
//! Moving the entire basis through a vertical arc avoids rebuilding it from an undefined horizon at the pole.

use block_in_motion::{Stage, lerp, smooth};
use block_in_schema::{CameraCue, CameraEase, CameraRig, Shot};
use glam::{Quat, Vec2, Vec3};

use crate::{View, bases, follow, sway};

#[derive(Default)]
struct Motion {
    orbit: f32,
    arc: f32,
    pan: f32,
    tilt: f32,
    roll: f32,
    distance: f32,
    lens: f32,
    translation: Vec2,
    reframe: Vec2,
}

impl Motion {
    fn apply(&mut self, cue: CameraCue, progress: f32) {
        let ([from, to], ease) = cue.timing();
        if progress <= from || to <= from {
            return;
        }
        let x = ((progress - from) / (to - from)).min(1.0);
        let share = if ease == CameraEase::Smooth { smooth(x) } else { x };
        let value = cue.amount() * share;
        match cue {
            CameraCue::Orbit { .. } => self.orbit += value,
            CameraCue::VerticalArc { .. } => self.arc += value,
            CameraCue::Pan { .. } => self.pan += value,
            CameraCue::Tilt { .. } => self.tilt += value,
            CameraCue::Roll { .. } => self.roll += value,
            CameraCue::Dolly { distance_ratio, .. } => self.distance *= lerp(1.0, distance_ratio, share),
            CameraCue::DollyZoom { distance_ratio, .. } => {
                let ratio = lerp(1.0, distance_ratio, share);
                self.distance *= ratio;
                self.lens *= ratio;
            }
            CameraCue::Zoom { lens, .. } => self.lens = lerp(self.lens, lens, share),
            CameraCue::Truck { hold_aim, .. } | CameraCue::Pedestal { hold_aim, .. } => {
                let axis = usize::from(matches!(cue, CameraCue::Pedestal { .. }));
                self.translation[axis] += value;
                if hold_aim {
                    self.reframe[axis] += value;
                }
            }
        }
    }

    fn camera(&self, mut camera: View, pivot: Vec3) -> Option<View> {
        let around = Quat::from_rotation_z(-self.orbit.to_radians());
        let above = Quat::from_axis_angle(camera.right, -self.arc.to_radians());
        let orbit = around * above;
        let offset = orbit * (camera.eye - pivot) * self.distance;
        let shift = |delta: Vec2| orbit * (camera.right * delta.x + camera.up * delta.y);
        // An off-centre group has a pivot beside the optical axis. Preserve its screen position.
        let aim = (-offset - shift(self.reframe)).try_normalize()?;
        let turn = Quat::from_rotation_arc((-offset).try_normalize()?, aim) * orbit;
        camera.eye = pivot + offset + shift(self.translation);

        let pan = Quat::from_axis_angle(camera.up, -self.pan.to_radians());
        let tilt = Quat::from_axis_angle(camera.right, self.tilt.to_radians());
        let lean = Quat::from_axis_angle(camera.ahead, self.roll.to_radians());
        let final_turn = (turn * pan * tilt * lean).normalize();
        camera.ahead = final_turn * camera.ahead;
        camera.right = final_turn * camera.right;
        camera.up = final_turn * camera.up;
        camera.lens = self.lens;
        (camera.eye.is_finite() && camera.ahead.is_finite() && self.lens.is_finite() && self.lens > 0.0)
            .then_some(camera)
    }
}

pub(super) fn solve(stage: &Stage<'_>, shot: &Shot, rig: &CameraRig, time: f32, aspect: f32) -> Option<View> {
    if !shot.moves.is_empty() || !shot.path.is_empty() {
        return None;
    }
    let original;
    let shot = if let Some([from, seconds]) = rig.clock {
        original = Shot { from, seconds, ..shot.clone() };
        &original
    } else {
        shot
    };
    if shot.seconds <= 0.0 || shot.lens <= 0.0 || !shot.from.is_finite() || !(shot.from + shot.seconds).is_finite() {
        return None;
    }
    let (view, pivot, roll) = bases::start(stage, shot, &rig.base, time, aspect)?;
    let mut motion = Motion { lens: shot.lens, distance: 1.0, roll, ..Motion::default() };
    let progress = (time - shot.from) / shot.seconds;
    for cue in &rig.cues {
        motion.apply(*cue, progress);
    }
    let camera = motion.camera(view, pivot)?;
    let result = camera.turned(sway(time, follow(shot.operator).sway * 50.0 / camera.lens));
    (result.ahead.is_finite() && result.right.is_finite() && result.up.is_finite()).then_some(result)
}
