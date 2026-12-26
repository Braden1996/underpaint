//! How soft things are in the guide film, moment by moment.

use block_in_schema::{Blur, Scene};
use glam::{Mat3, Quat, Vec3};

use crate::body::{Figure, Loose};
use crate::stage::Stage;
use crate::time::smooth;

/// The room of somebody whose pose does not count: across, from back to front and from foot to crown, for each metre
/// of their height.
const ROOM: Vec3 = Vec3::new(0.55, 0.5, 1.0);

/// Things that are soft together at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Haze {
    /// Nobody is the whole picture.
    pub of: Vec<String>,
    /// From 0 to 1.
    pub share: f32,
    /// Whether it is one thing that falls, and not a group of the scene.
    pub falls: bool,
}

/// How soft this blur is at one moment, from 0 to 1.
pub fn softness(blur: &Blur, time: f32) -> f32 {
    let ease = blur.ease.max(0.01);
    let comes = smooth((time - blur.start + ease) / ease);
    let goes = 1.0 - smooth((time - blur.end) / ease);
    comes * goes * blur.amount.clamp(0.0, 1.0)
}

/// These names, and those of all that stands on them or hangs from them.
fn whole(scene: &Scene, of: &[String]) -> Vec<String> {
    let mut names = of.to_vec();
    let mut next = 0;
    while let Some(name) = names.get(next).cloned() {
        let on = scene.props.iter().filter(|prop| prop.on.as_ref() == Some(&name));
        let new: Vec<String> = on.map(|prop| prop.id.clone()).filter(|id| !names.contains(id)).collect();
        names.extend(new);
        next += 1;
    }
    names
}

/// Everything that is soft now.
pub(crate) fn hazes(stage: &Stage<'_>, time: f32) -> Vec<Haze> {
    let scene = stage.scene;
    let told =
        scene.blurs.iter().map(|blur| Haze { of: whole(scene, &blur.of), share: softness(blur, time), falls: false });
    let falling =
        stage.falling(time).map(|(name, share)| Haze { of: whole(scene, &[name.to_owned()]), share, falls: true });
    told.chain(falling).filter(|haze| haze.share > 0.0).collect()
}

impl Stage<'_> {
    /// How soft each thing with a weight is now, from 0 to 1, in the order of the scene.
    pub fn falling(&self, time: f32) -> impl Iterator<Item = (&str, f32)> {
        let falls = self.falls.as_deref();
        let bodies = self.scene.props.iter().filter(|prop| prop.body.is_some());
        bodies.map(move |prop| (prop.id.as_str(), falls.map_or(0.0, |falls| falls.soft(&prop.id, time))))
    }
}

/// The block of room for somebody who is soft. It stands or lies as they do.
pub(crate) fn room(scene: &Scene, figure: &Figure, time: f32) -> Option<Loose> {
    let own = scene.blurs.iter().filter(|blur| blur.of.contains(&figure.id));
    let share = own.map(|blur| softness(blur, time)).fold(0.0, f32::max);
    if share <= 0.0 {
        return None;
    }
    let (foot, crown) = (figure.marks.feet, figure.marks.crown);
    let up = (crown - foot).normalize_or(Vec3::Z);
    let right = figure.chest.cross(up).normalize_or(up.any_orthonormal_vector());
    let turn = Quat::from_mat3(&Mat3::from_cols(right, up.cross(right), up));
    let size = ROOM * figure.height * Vec3::new(figure.wide, figure.wide, 1.0);
    Some(Loose { share, centre: foot.midpoint(crown), size, front: 1.0, turn })
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Scene, from_json};

    use crate::Stage;

    /// A cart with a lamp on it, and somebody who runs past, soft from 2 to 3 seconds.
    fn scene() -> Scene {
        let text = r#"{ "version": 1, "id": "cart", "fps": 24,
            "props": [ { "id": "cart", "at": [2, 4], "size": [1, 2, 1] }, { "id": "lamp", "on": "cart", "at": [0, 0], "size": [0.2, 0.2, 0.3] } ],
            "cast": [ { "id": "red", "height": 1.7, "at": [0, 0], "facing": 0,
                "actions": [ { "kind": "walk", "to": [0, 14], "pace": "run", "start": 0, "end": 5 } ] } ],
            "blurs": [ { "of": ["red", "cart"], "start": 2, "end": 3, "amount": 0.8, "does": "the cart goes over, and she jumps it" },
                { "start": 2.5, "end": 2.6, "amount": 0.4, "does": "dust" } ] }"#;
        from_json(text.as_bytes()).unwrap()
    }

    #[test]
    fn softness_comes_and_goes_without_a_jump() {
        let scene = scene();
        let stage = Stage::new(&scene);
        let share = |time: f32| stage.at(time).people[0].loose.map_or(0.0, |loose| loose.share);
        assert!(share(1.4) <= 0.0 && share(3.6) <= 0.0);
        assert!((share(2.0) - 0.8).abs() < 1e-3 && (share(3.0) - 0.8).abs() < 1e-3);
        let mut last = share(1.4);
        for step in 1_u8..=55 {
            let now = share(f32::from(step).mul_add(0.04, 1.4));
            assert!((now - last).abs() < 0.11, "{step}: {last} to {now}");
            last = now;
        }
    }

    #[test]
    fn a_group_is_as_soft_as_one_and_takes_along_what_stands_on_it() {
        let scene = scene();
        let moment = Stage::new(&scene).at(2.2);
        assert_eq!(moment.hazes[0].of, ["red", "cart", "lamp"]);
        assert!(moment.people[0].loose.is_some_and(|loose| (loose.share - moment.hazes[0].share).abs() < 1e-6));
        // The whole picture is a second layer over them.
        assert!(moment.hazes[1].of.is_empty() && moment.hazes[1].share < moment.hazes[0].share);
    }
}
