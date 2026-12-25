//! A frame whose people are only soft shapes in a sharp room. An image model copies a stiff body from its plan. A soft one
//! says where somebody is and how large, and leaves the body to the words.

use glam::Vec4;
use underpaint_camera::View;
use underpaint_motion::{Moment, Stage};

use crate::clay::{Guide, dots};
use crate::frame::{Detail, frame};
use crate::mesh::Owner;
use crate::num::{byte, real, whole};
use crate::picture::Picture;
use crate::soft::spread_mask;

/// How far the edge of a body spreads, as a share of its height in the picture.
const SPREAD: f32 = 0.035;

/// Draws what this camera sees, with everybody as a soft shape. Their shadows stay.
pub fn hint(stage: &Stage<'_>, moment: &Moment, view: &View, width: usize, height: usize) -> Picture {
    let draw = |moment: &Moment| frame(stage.scene(), moment, view, width, height, Detail::Fine);
    let full = draw(moment);
    let mut empty = moment.clone();
    empty.people.clear();
    let empty = draw(&empty);
    let (front, back) = (full.rgb.as_chunks::<3>().0, empty.rgb.as_chunks::<3>().0);
    let covered = dots(moment, view, width, height, Guide::Jointed, &[]);
    let covered: Vec<bool> = covered.iter().map(|dot| matches!(dot.owner, Some(Owner::Person(_)))).collect();
    let mask: Vec<Vec4> = front
        .iter()
        .zip(&covered)
        .map(
            |([red, green, blue], own)| {
                if *own { Vec4::new(f32::from(*red), f32::from(*green), f32::from(*blue), 1.0) } else { Vec4::ZERO }
            },
        )
        .collect();
    // Beside a body stands the full frame, with the shadows.
    let back = back.iter().zip(front).zip(&covered).map(|((empty, full), own)| if *own { empty } else { full });
    let rows = mask.chunks_exact(width.max(1)).enumerate().filter(|(_, row)| row.iter().any(|dot| dot.w > 0.0));
    let (first, last) = rows.fold((height, 0), |(first, last), (row, _)| (first.min(row), last.max(row)));
    let reach = whole(real(last.saturating_sub(first)) * SPREAD).clamp(1, width / 30 + 1);
    let soft = spread_mask(&mask, width, height, reach);
    // Half covered is enough: the gap between two legs closes, and the outline stays as large as it was.
    let rgb = soft.iter().zip(back).flat_map(|(soft, back)| {
        let share = ((soft.w - 0.25) * 2.0).clamp(0.0, 1.0);
        let own = soft.truncate() / soft.w.max(1e-4);
        [(own.x, back[0]), (own.y, back[1]), (own.z, back[2])]
            .map(|(own, back)| byte((f32::from(back) * (1.0 - share) + own * share) / 255.0))
    });
    Picture { width, height, rgb: rgb.collect() }
}

#[cfg(test)]
mod tests {
    use underpaint_camera::view;
    use underpaint_motion::Stage;
    use underpaint_schema::from_json;

    use super::hint;
    use crate::{Detail, frame};

    #[test]
    fn people_go_soft_and_the_room_stays() {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let stage = Stage::new(&scene);
        let shot = scene.shots.iter().find(|shot| shot.id == "denies").unwrap();
        let (moment, camera) = (stage.filmed(shot, shot.from), view(&stage, shot, shot.from, 2.0).unwrap());
        let sharp = frame(&scene, &moment, &camera, 320, 160, Detail::Fine);
        let soft = hint(&stage, &moment, &camera, 320, 160);
        let kept = sharp.rgb.iter().zip(&soft.rgb).filter(|(one, other)| one == other).count();
        let share = kept * 100 / sharp.rgb.len();
        assert!((20..95).contains(&share), "{share}% of the picture stayed as it was");
    }
}
