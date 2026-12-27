//! Sharing an existing simulation is safe for coverage changes on the same frame schedule.
//! A new cut can change fitted feet and a sliced rig can extend the recording clock.
use block_in_schema::{Scene, Shot};

use crate::Stage;

fn timing(shot: &Shot) -> (u32, u32, Option<[u32; 2]>) {
    let clock = shot.rig.as_ref().and_then(|r| r.clock);
    (shot.from.to_bits(), shot.seconds.to_bits(), clock.map(|t| t.map(f32::to_bits)))
}

impl<'a> Stage<'a> {
    /// Reuse the recordings and shared physics history when only the camera changes.
    #[must_use]
    pub fn refilm(&self, scene: &'a Scene) -> Self {
        if self.scene.shots.iter().map(timing).eq(scene.shots.iter().map(timing)) {
            let mut performance = self.scene.clone();
            performance.shots.clone_from(&scene.shots);
            if &performance == scene {
                return Self { scene, ..self.clone() };
            }
        }
        Self::new(scene)
    }
}

#[cfg(test)]
mod tests {
    use super::Stage;
    use block_in_schema::from_json;
    use std::sync::Arc;

    #[test]
    fn only_a_camera_change_reuses_the_simulation() {
        let original = from_json(
            br#"{"version":1,"id":"drop","fps":24,
          "props":[{"id":"stone","at":[0,0],"lift":2,"size":[1,1,1],"body":{}}],
          "shots":[{"id":"a","from":0,"seconds":2,"of":"stone","size":"wide","lens":28}]}"#,
        )
        .unwrap();
        let source = Stage::new(&original);
        let mut other = original.clone();
        other.shots[0].lens = 52.0;
        let check = |scene: &block_in_schema::Scene, reuse| {
            let changed = source.refilm(scene);
            assert_eq!(Arc::ptr_eq(source.falls.as_ref().unwrap(), changed.falls.as_ref().unwrap()), reuse);
            assert_eq!(changed.scene(), scene);
            let fresh = Stage::new(scene);
            for time in [1.1, 0.25, 0.7] {
                assert_eq!(changed.filmed(&scene.shots[0], time), fresh.filmed(&scene.shots[0], time));
            }
        };
        check(&other, true);
        other.shots[0].seconds = 3.0;
        check(&other, false);
        other.shots[0].seconds = 2.0;
        other.props[0].at = [0.0, 1.0];
        check(&other, false);
    }
}
