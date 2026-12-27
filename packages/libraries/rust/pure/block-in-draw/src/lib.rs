//! Frames, contact sheets and overhead plans, drawn on the processor.
//!
//! The same scene gives the same picture on every system. Frames do not depend on each other,
//! so a film is drawn on every core at once.

mod clay;
mod cutout;
mod dress;
mod frame;
mod hint;
mod ink;
mod lamp;
mod material;
mod measure;
mod melt;
mod mesh;
mod num;
mod picture;
mod plan;
mod raster;
mod shadow;
mod sheet;
mod sky;
mod slate;
mod soft;
mod surface;

pub use clay::{COLOURS, Guide, clay};
pub use cutout::{Crop, Cutout, cutout};
pub use dress::{Hoop, Piece, eyes, skirt, worn};
pub use frame::{Detail, frame, usual_top};
pub use hint::hint;
pub use material::usual;
pub use measure::{Measurement, measure, measure_with_masks};
pub use mesh::Skin;
pub use picture::{DrawError, Picture};
pub use plan::plan;
pub use sheet::{Beside, Board, FRAME, Mark, TIMES, compare, sheet};
pub use sky::Air;
pub use slate::{Slate, slate, slate_height};
pub use surface::NEAR;

#[cfg(test)]
mod tests {
    use block_in_camera::{View, view};
    use block_in_motion::Stage;
    use block_in_schema::{Shot, from_json};

    use super::{Detail, Guide, Picture, clay, frame};

    fn sum(draw: impl Fn(&Stage<'_>, &Shot, f32, &View) -> Picture) -> u64 {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let stage = Stage::new(&scene);
        let mut sum = 0xcbf2_9ce4_8422_2325_u64;
        for shot in &scene.shots {
            let time = shot.from + 1.0;
            let camera = view(&stage, shot, time, 2.0).unwrap();
            for byte in draw(&stage, shot, time, &camera).rgb {
                sum = (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
            }
        }
        sum
    }

    /// The same number on Linux, macOS and Windows. When a change to the look is meant, the
    /// test prints the new one.
    #[test]
    fn a_frame_is_the_same_everywhere() {
        let sum = sum(|stage, shot, time, camera| {
            frame(stage.scene(), &stage.filmed(shot, time), camera, 320, 160, Detail::Quick)
        });
        assert_eq!(sum, 0x6b28_6fff_bfa0_aca2, "{sum:#x}");
    }

    #[test]
    fn a_clay_frame_is_the_same_everywhere() {
        let sum = sum(|stage, shot, time, camera| clay(&stage.filmed(shot, time), camera, 320, 160, Guide::Jointed));
        assert_eq!(sum, 0x4df8_d171_ee1a_d6d8, "{sum:#x}");
    }
}
