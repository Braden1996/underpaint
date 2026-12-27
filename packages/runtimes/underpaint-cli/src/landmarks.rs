//! Camera calibration and rig landmarks for the guide. A mark is on the underlying performer.
//! Owner and depth are separate evidence from the surface at the centre of the containing pixel.

use block_in_camera::View;
use block_in_draw::{Measurement, NEAR, eyes};
use block_in_motion::{Figure, Guise, Moment, Part, Solid};
use serde_json::{Value, json};

/// The camera looks along +Z. Rows act on a column [x, y, z, 1] in metres.
struct Camera<'a> {
    width: usize,
    size: [f64; 2],
    raster: &'a Measurement,
    extrinsic: [[f64; 4]; 3],
    intrinsic: [[f64; 3]; 3],
    projection: [[f64; 4]; 3],
}

impl<'a> Camera<'a> {
    fn new(view: &View, width: usize, height: usize, raster: &'a Measurement) -> Self {
        let size = [width, height].map(|n| f64::from(u32::try_from(n).unwrap_or(u32::MAX)));
        let [cx, cy] = size.map(|n| n / 2.0);
        let scale = f64::from(view.lens) / 18.0;
        let (fx, fy) = (cx * scale, cy * scale * f64::from(view.aspect));
        let intrinsic = [[fx, 0.0, cx], [0.0, fy, cy], [0.0, 0.0, 1.0]];
        let extrinsic = [view.right, -view.up, view.ahead].map(|axis| {
            let axis = axis.as_dvec3();
            [axis.x, axis.y, axis.z, -axis.dot(view.eye.as_dvec3())]
        });
        let projection = intrinsic.map(|row| {
            std::array::from_fn(|i| row[0] * extrinsic[0][i] + row[1] * extrinsic[1][i] + row[2] * extrinsic[2][i])
        });
        Self { width, size, raster, extrinsic, intrinsic, projection }
    }

    fn sample(&self, world: [f32; 3]) -> (f64, Option<[f64; 2]>, Option<usize>) {
        let [x, y, z] = world.map(f64::from);
        let [across, down, depth] = self.projection.map(|row| row[0] * x + row[1] * y + row[2] * z + row[3]);
        let pixel = (depth > NEAR).then(|| [across / depth, down / depth]);
        let sample = pixel.filter(|[u, v]| (0.0..self.size[0]).contains(u) && (0.0..self.size[1]).contains(v));
        let index = sample.map(|[u, v]| whole(v) * self.width + whole(u));
        (depth, pixel, index)
    }

    fn mark(&self, world: [f32; 3]) -> Value {
        let (depth, pixel, index) = self.sample(world);
        json!({
            "world_m": world, "depth_m": depth, "pixel": pixel, "on_screen": index.is_some(),
            "owner_at_pixel": index.map(|i| self.raster.ids[i]),
            "sample_depth_m": index.map(|i| self.raster.depth[i]).filter(|d| d.is_finite())
        })
    }

    fn person(&self, owner: usize, person: &Figure) -> Value {
        let m = person.marks;
        let mut marks = json!({});
        for (name, place) in [
            ("crown", m.crown),
            ("brow", m.brow),
            ("eyes", m.eyes),
            ("chin", m.chin),
            ("shoulders", m.shoulders),
            ("chest", m.chest),
            ("waist", m.waist),
            ("thighs", m.thighs),
            ("feet", m.feet),
            ("left_hand", person.hands[0]),
            ("right_hand", person.hands[1]),
        ] {
            marks[name] = self.mark(place.to_array());
        }
        for (name, piece) in ["left_eye", "right_eye", "mouth"].into_iter().zip(eyes(person)) {
            marks[name] = self.mark(piece.from.midpoint(piece.to).to_array());
        }
        // The rig builds each pair in anatomical left, right order. A foot has heel-to-ball and ball-to-toe bones.
        let limbs = |part| person.bones.iter().filter(move |b| b.part == part);
        for (i, side) in ["left", "right"].into_iter().enumerate() {
            let mut add = |part: &str, place| marks[format!("{side}_{part}")] = self.mark(place);
            if let Some(arm) = limbs(Part::UpperArm).nth(i) {
                add("shoulder", arm.from.to_array());
                add("elbow", arm.to.to_array());
            }
            if let Some(arm) = limbs(Part::Forearm).nth(i) {
                add("wrist", arm.to.to_array());
            }
            if let Some(leg) = limbs(Part::Thigh).nth(i) {
                add("hip", leg.from.to_array());
                add("knee", leg.to.to_array());
            }
            if let Some(leg) = limbs(Part::Shin).nth(i) {
                add("ankle", leg.to.to_array());
            }
            let mut foot = limbs(Part::Foot).skip(i * 2);
            if let Some(heel) = foot.next() {
                add("heel", heel.from.to_array());
                add("ball", heel.to.to_array());
            }
            if let Some(toe) = foot.next() {
                add("toe", toe.to.to_array());
            }
        }
        let block = person.loose.map(|b| {
            json!({
                "centre_m": b.centre.to_array(), "size_m": b.size.to_array(), "rotation_xyzw": b.turn.to_array(),
                "share": b.share, "soft": b.soft, "front": b.front,
            })
        });
        let mut track = json!({
            "owner":owner, "kind":"person", "name":person.id, "height_m":person.height,
            "face":person.face.to_array(), "chest":person.chest.to_array(), "jaw":person.jaw,
            "gaze_deg":person.gaze, "facing_deg":person.facing,
            "plain_body":person.bare, "plain_block":block
        });
        track["marks"] = marks;
        track
    }

    fn solid(&self, prop: &Solid) -> Value {
        json!({
            "shape":prop.shape, "size_m":prop.size.to_array(), "axes":prop.axes.map(|axis| axis.to_array()),
            "marks":{"centre":self.mark(prop.centre.to_array())}, "away":prop.away
        })
    }

    fn prop(&self, owner: usize, prop: &Solid) -> Value {
        let mut track = self.solid(prop);
        track["owner"] = json!(owner);
        track["kind"] = json!("prop");
        track["name"] = json!(prop.id);
        track["root"] = json!(prop.root);
        track["plain_forms"] = match &prop.guise {
            Guise::Itself => Value::Null,
            Guise::Covered => json!([]),
            Guise::Forms(forms) => Value::Array(forms.iter().map(|form| self.solid(form)).collect()),
        };
        track
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "already inside the image, drop the fraction of a pixel"
)]
const fn whole(pixel: f64) -> usize {
    pixel as usize
}

/// Which surface covers this point in the guide?
pub(crate) fn owner(view: &View, size: [usize; 2], raster: &Measurement, world: [f32; 3]) -> Option<u32> {
    let (_, _, index) = Camera::new(view, size[0], size[1], raster).sample(world);
    Some(raster.ids[index?])
}

/// Does another object stand between both projected facial landmarks and the camera?
pub(crate) fn blocked(
    view: &View,
    width: usize,
    height: usize,
    raster: &Measurement,
    person: &Figure,
    owner: u32,
) -> bool {
    let camera = Camera::new(view, width, height, raster);
    let [_, _, mouth] = eyes(person);
    [person.marks.eyes, mouth.from.midpoint(mouth.to)].iter().all(|place| {
        let mark = camera.mark(place.to_array());
        mark["owner_at_pixel"].as_u64().is_some_and(|front| front != u64::from(owner))
            && mark["sample_depth_m"].as_f64().is_some_and(|front| front < mark["depth_m"].as_f64().unwrap_or_default())
    })
}

/// Each track keeps its owner number even when the guide omits it.
pub(crate) fn describe(moment: &Moment, view: &View, width: usize, height: usize, raster: &Measurement) -> Value {
    let camera = Camera::new(view, width, height, raster);
    let people = moment.people.iter().zip(2..).map(|(person, id)| camera.person(id, person));
    let props = moment.props.iter().zip(2 + moment.people.len()..).map(|(prop, id)| camera.prop(id, prop));
    let mut frame = json!({
        "camera":{
            "eye_m":view.eye.to_array(), "lens_mm":view.lens, "aspect":view.aspect, "near_m":NEAR,
            "world_to_camera":camera.extrinsic, "intrinsics":camera.intrinsic, "world_to_pixel":camera.projection
        }
    });
    frame["tracks"] = Value::Array(people.chain(props).collect());
    frame
}

#[cfg(test)]
mod tests {
    use block_in_camera::View;
    use block_in_draw::{Guide, Measurement, measure};
    use block_in_motion::Stage;
    use block_in_schema::from_json;
    use serde_json::json;

    use super::{Camera, describe};

    #[test]
    fn projection_agrees_with_rays_even_when_rolled_or_resampled() {
        let raster = Measurement { ids: vec![0; 160 * 91], depth: vec![f32::INFINITY; 160 * 91] };
        for (aspect, roll) in [(2.39, 39.0), (0.6, -90.0)] {
            let view = View::new([1.0, -4.0, 1.6].into(), [2.0, 0.0, 1.2].into(), 37.0, aspect, roll);
            let view = view.turned((2.0, -1.0));
            let camera = Camera::new(&view, 160, 91, &raster);
            let point = view.eye + view.ray(0.4, -0.3) * 6.0;
            let mark = camera.mark(point.to_array());
            assert!((mark["pixel"][0].as_f64().unwrap() - 112.0).abs() < 1e-4);
            assert!((mark["pixel"][1].as_f64().unwrap() - 59.15).abs() < 1e-4);
            assert!((mark["depth_m"].as_f64().unwrap() - 6.0).abs() < 1e-5);
            assert_eq!(mark["owner_at_pixel"], 0);
            assert!(mark["sample_depth_m"].is_null());
        }
    }

    #[test]
    fn edges_are_half_open_and_clipped_marks_have_no_pixel() {
        let raster = Measurement { ids: vec![5, 6, 7, 8], depth: vec![2.0; 4] };
        let view = View::new([0.0; 3].into(), [0.0, 1.0, 0.0].into(), 18.0, 1.0, 0.0);
        let camera = Camera::new(&view, 2, 2, &raster);
        assert_eq!(camera.mark([-1.0, 1.0, 1.0])["owner_at_pixel"], 5);
        assert_eq!(camera.mark([0.0, 1.0, 0.0])["owner_at_pixel"], 8);
        let side = camera.mark([1.0, 1.0, 0.0]);
        assert_eq!(side["on_screen"], false);
        assert!(side["owner_at_pixel"].is_null());
        assert_eq!(side["pixel"], json!([2.0, 1.0]));
        for depth in [-1.0, 0.0, 0.04] {
            assert!(camera.mark([0.0, depth, 0.0])["pixel"].is_null());
        }
    }

    #[test]
    fn a_wall_hides_a_projected_face_but_the_track_survives() {
        let scene = from_json(
            br#"{"version":1,"id":"room","fps":24,
            "cast":[{"id":"actor","at":[0,0],"height":1.8,"facing":180}],
            "props":[{"id":"wall","at":[0,-1],"size":[3,0.2,3]}]}"#,
        )
        .unwrap();
        let moment = Stage::new(&scene).at(0.0);
        let view = View::new([0.0, -3.0, 1.0].into(), [0.0, 0.0, 1.0].into(), 24.0, 1.0, 0.0);
        let raster = measure(&moment, &view, 64, 64, Guide::Jointed);
        let frame = describe(&moment, &view, 64, 64, &raster);
        let tracks = &frame["tracks"];
        assert_eq!(tracks[0]["owner"], 2);
        assert_eq!(tracks[1]["name"], "wall");
        for name in ["mouth", "eyes", "left_wrist", "right_hand", "left_heel", "right_toe"] {
            let mark = &tracks[0]["marks"][name];
            assert_eq!(mark["on_screen"], true);
            assert_eq!(mark["owner_at_pixel"], tracks[1]["owner"]);
            assert!(mark["depth_m"].as_f64().unwrap() > mark["sample_depth_m"].as_f64().unwrap());
        }
    }
}
