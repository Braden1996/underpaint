//! Geometry of a sharp guide, before shading, blur, resampling and compression.
use block_in_camera::View;
use block_in_motion::Moment;

use crate::clay::{Guide, guide_mesh, rays};
use crate::mesh::Owner;
use crate::num::side;
use crate::surface::{surfaces, surfaces_with};

/// The nearest surface at each pixel centre, in rows from the top left.
#[derive(Debug, Clone, PartialEq)]
pub struct Measurement {
    /// Sky 0, ground 1, then everyone in `moment.people` starting at 2, followed by `moment.props`.
    /// An omitted person or prop keeps its number. Each form of a prop belongs to that prop.
    pub ids: Vec<u32>,
    /// Metres along the forward axis of the camera. The sky has positive infinity.
    pub depth: Vec<f32>,
}

/// Measure visible surfaces without computing shadows, lighting or colour.
pub fn measure(moment: &Moment, view: &View, width: usize, height: usize, guide: Guide) -> Measurement {
    measure_with_masks(moment, view, width, height, guide, &[]).0
}

/// Measure visible surfaces and record the in-frame silhouette of each requested object **before** occlusion.
///
/// Each mask is in the same row order as the visible IDs. Masks follow the requested order, including duplicates.
/// Objects omitted by the guide, unknown IDs, sky and ground give all-false masks. An empty silhouette cannot
/// give a visible fraction. Off-screen geometry is clipped even in the isolated silhouettes.
pub fn measure_with_masks(
    moment: &Moment,
    view: &View,
    width: usize,
    height: usize,
    guide: Guide,
    ids: &[u32],
) -> (Measurement, Vec<Vec<bool>>) {
    let mesh = guide_mesh(moment, view, guide, &[]);
    let owners: Vec<_> = mesh
        .parts
        .iter()
        .map(|part| match part.owner {
            Owner::Person(i) => side(2 + i),
            Owner::Prop(i) => side(2 + moment.people.len() + i),
        })
        .collect();
    let mut masks: Vec<_> = ids.iter().map(|_| vec![false; width * height]).collect();
    let covers = if ids.is_empty() {
        surfaces(&mesh, view, width, height)
    } else {
        // Resolve the short list once per part. Many triangles cover the same pixel of a single object.
        let slots: Vec<Vec<_>> = owners
            .iter()
            .map(|owner| ids.iter().enumerate().filter_map(|(slot, id)| (id == owner).then_some(slot)).collect())
            .collect();
        surfaces_with(&mesh, view, width, height, |part, pixel| {
            for &slot in &slots[part] {
                masks[slot][pixel] = true;
            }
        })
    };
    let (ids, depth) = rays(&mesh, view, width, height, covers)
        .map(|(_, hit)| match hit {
            None => (0, f32::INFINITY),
            Some(hit) => (hit.part.map_or(1, |part| owners[part]), hit.far),
        })
        .unzip();
    (Measurement { ids, depth }, masks)
}

#[cfg(test)]
mod tests {
    use super::{Guide, measure, measure_with_masks};
    use crate::clay::dots;
    use crate::mesh::Owner;
    use block_in_camera::View;
    use block_in_motion::Stage;
    use block_in_schema::from_json;
    use glam::Vec3;

    #[test]
    fn same_depth_and_owner_as_the_sharp_guide_even_when_a_prop_matches_the_actor() {
        let scene = from_json(
            br##"{
            "version":1, "id":"red", "fps":24,
            "cast":[{"id":"ada","at":[-0.6,0],"facing":180,"height":1.7}],
            "props":[{"id":"box","at":[0.6,0],"size":[0.8,0.7,1],
            "guide":[{"size":[0.8,0.7,1],"colour":"#ff3d33"},{"size":[0.4,0.4,1.5],"colour":"#ff3d33"}]}]
        }"##,
        )
        .unwrap();
        let moment = Stage::new(&scene).at(0.0);
        for aspect in [2.0, 0.8] {
            let view = View::new(Vec3::new(0.0, -3.0, 1.1), Vec3::Z, 30.0, aspect, 12.0);
            for guide in [Guide::Plain, Guide::Jointed, Guide::Empty] {
                let (seen, masks) = measure_with_masks(&moment, &view, 128, 72, guide, &[2, 3]);
                assert_eq!(seen.ids.len(), 128 * 72);
                assert_eq!(seen.depth.len(), 128 * 72);
                assert_eq!(seen.ids.contains(&2), guide != Guide::Empty);
                assert!(seen.ids.contains(&3));
                for (i, dot) in dots(&moment, &view, 128, 72, guide, &[]).iter().enumerate() {
                    assert_eq!(seen.depth[i].to_bits(), dot.far.to_bits());
                    let id = match dot.owner {
                        Some(Owner::Person(_)) => 2,
                        Some(Owner::Prop(_)) => 3,
                        None => u32::from(dot.far.is_finite()),
                    };
                    assert_eq!(seen.ids[i], id);
                    if id == 2 {
                        assert!(masks[0][i]);
                    }
                    if id == 3 {
                        assert!(masks[1][i]);
                    }
                }
            }
        }
    }

    #[test]
    fn omitting_a_prop_hides_all_its_guide_forms_but_preserves_their_shadows() {
        let scene = from_json(
            br#"{"version":1,"id":"remove","fps":24,"cast":[],
                "props":[{"id":"screen","at":[0,0],"size":[2,1,2],
                          "guide":[{"at":[-0.5,0],"size":[0.7,1,2]},{"at":[0.5,0],"size":[0.7,1,2]}]},
                         {"id":"door","at":[0,2],"size":[3,1,2]}],
                "shots":[{"id":"reverse","from":0,"seconds":1,"of":"door","size":"wide","lens":24,"without":["screen"]}]}"#,
        )
        .unwrap();
        let stage = Stage::new(&scene);
        let before = stage.at(0.0);
        let after = stage.filmed(&scene.shots[0], 0.0);
        let view = View::new(Vec3::new(0.0, -4.0, 1.0), Vec3::Z, 24.0, 1.0, 0.0);
        for guide in [Guide::Plain, Guide::Empty, Guide::Jointed] {
            assert!(measure(&before, &view, 64, 64, guide).ids.contains(&2));
            let (seen, masks) = measure_with_masks(&after, &view, 64, 64, guide, &[2]);
            assert!(!seen.ids.contains(&2));
            assert!(!masks[0].contains(&true));
            assert!(seen.ids.contains(&3));
            let mesh = crate::clay::guide_mesh(&after, &view, guide, &[]);
            let shadows = mesh.parts.iter().filter(|p| p.owner == Owner::Prop(0) && p.away);
            assert_eq!(shadows.count(), if guide == Guide::Jointed { 1 } else { 2 });
        }
    }

    #[test]
    fn an_extra_beyond_the_palette_and_a_grey_prop_still_have_different_ids() {
        let mut scene = from_json(
            br#"{"version":1,"id":"crowd","fps":24,
                "cast":[{"id":"extra","at":[0,0],"height":1.7,"facing":180}],
                "props":[{"id":"wall","at":[0,2],"size":[8,1,3]}]}"#,
        )
        .unwrap();
        for index in 0..crate::COLOURS.len() {
            let mut extra = scene.cast[0].clone();
            extra.id = format!("extra-{index}");
            extra.at = [-10.0, 0.0];
            scene.cast.insert(0, extra);
        }
        let moment = Stage::new(&scene).at(0.0);
        let view = View::new(Vec3::new(0.0, -4.0, 1.0), Vec3::Z, 35.0, 2.0, 0.0);
        let extra = 2 + u32::try_from(crate::COLOURS.len()).unwrap();
        let wall = extra + 1;
        let (seen, masks) = measure_with_masks(&moment, &view, 96, 48, Guide::Plain, &[wall]);
        assert!(seen.ids.contains(&wall));
        let mut blocked = seen.ids.iter().zip(&masks[0]).filter(|&(id, mask)| *mask && *id != wall);
        assert_eq!(blocked.next(), Some((&extra, &true)));
        assert!(blocked.all(|(id, _)| *id == extra));
    }

    #[test]
    fn the_hidden_object_keeps_its_silhouette_and_depth_is_axial() {
        let scene = from_json(
            br#"{
            "version":1,"id":"overlap","fps":24,"cast":[],
            "props":[{"id":"rear","at":[0,2],"size":[1.6,1,1.6]},
                     {"id":"front","at":[0,0],"size":[2,1,2]},
                     {"id":"absent","at":[0,-1],"size":[1,1,1],"guide":[]}]
        }"#,
        )
        .unwrap();
        let mut moment = Stage::new(&scene).at(0.0);
        let view = View::new(Vec3::new(0.0, -4.0, 1.0), Vec3::Z, 24.0, 1.0, 0.0);
        let (seen, masks) = measure_with_masks(&moment, &view, 101, 101, Guide::Plain, &[3, 2, 4, 2, 0, 1, 137]);
        assert_eq!(seen, measure(&moment, &view, 101, 101, Guide::Plain));
        assert_eq!(seen.ids[0], 0);
        assert!(seen.depth[0].is_infinite());
        assert_eq!(seen.ids[100 * 101], 1);
        assert!(!seen.ids.contains(&2));
        assert!(!seen.ids.contains(&4));
        for col in [35, 50, 65] {
            let i = 50 * 101 + col;
            assert_eq!(seen.ids[i], 3);
            assert!((seen.depth[i] - 3.5).abs() < 1e-5);
        }
        assert!(masks[1].contains(&true));
        assert_eq!(masks[1], masks[3]);
        for index in [2, 4, 5, 6] {
            assert!(!masks[index].contains(&true));
        }
        moment.props[1].away = true;
        let (alone, off) = measure_with_masks(&moment, &view, 101, 101, Guide::Plain, &[3]);
        assert!(!off[0].contains(&true));
        assert!(alone.ids.iter().zip(&masks[1]).all(|(&id, &mask)| (id == 2) == mask));
    }
}
