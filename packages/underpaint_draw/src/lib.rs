//! Frames, contact sheets and overhead plans, drawn on the processor.
//!
//! The same scene gives the same picture on every system. Frames do not depend on each other,
//! so a film is drawn on every core at once.

mod clay;
mod frame;
mod ink;
mod lamp;
mod material;
mod mesh;
mod num;
mod picture;
mod plan;
mod raster;
mod shadow;
mod sheet;
mod sky;
mod soft;
mod surface;

pub use clay::{COLOURS, clay};
pub use frame::{Detail, frame};
pub use picture::{DrawError, Picture};
pub use plan::plan;
pub use sheet::sheet;

#[cfg(test)]
mod tests {
    use underpaint_camera::view;
    use underpaint_motion::Stage;
    use underpaint_schema::from_json;

    use super::{Detail, frame};

    /// The same number on Linux, macOS and Windows. When a change to the look is meant, the
    /// test prints the new one.
    #[test]
    fn a_frame_is_the_same_everywhere() {
        let scene = from_json(&std::fs::read("../../examples/gate.scene.json").unwrap()).unwrap();
        let stage = Stage::new(&scene);
        let mut sum = 0xcbf2_9ce4_8422_2325_u64;
        for shot in &scene.shots {
            let time = shot.from + 1.0;
            let camera = view(&stage, shot, time, 2.0).unwrap();
            for byte in frame(&scene, &stage.at(time), &camera, 320, 160, Detail::Quick).rgb {
                sum = (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
            }
        }
        assert_eq!(sum, 0xc584_c212_55ba_cb67, "{sum:#x}");
    }
}
