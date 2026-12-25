//! A picture of one person or one thing, for the desk to show beside a name.

use glam::Vec3;
use underpaint_draw::{Crop, Cutout, cutout, usual_top};
use underpaint_motion::{Stage, forward};
use underpaint_pack::handled;
use underpaint_schema::{Light, Prop, Scene, Sky};

/// What the picture is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Portrait {
    /// A small square: the face of a person, or all of a thing.
    Face,
    /// All of them from the front, from the side at an angle, from the side and from behind.
    Sheet,
}

/// Pixels across and up for one side of them.
const FACE: usize = 112;
const SHEET: [usize; 2] = [240, 400];
const BROAD: [usize; 2] = [320, 320];

/// Everybody and everything in a scene that has a picture: the cast, and the props that play a part or are described.
pub fn portrayed(scene: &Scene) -> Vec<String> {
    let handled = handled(scene);
    let props = scene.props.iter().filter(|prop| prop.look.is_some() || handled.contains(prop.id.as_str()));
    scene.cast.iter().map(|person| person.id.clone()).chain(props.map(|prop| prop.id.clone())).collect()
}

/// Them alone, at rest, in plain daylight, or nothing when the scene has nobody and nothing with this name.
pub fn portrait(scene: &Scene, of: &str, what: Portrait) -> Option<Cutout> {
    let alone = alone(scene, of)?;
    let stage = Stage::new(&alone);
    let moment = stage.at(0.0);
    let from = |bearing: f32, up: f32| forward(bearing) + Vec3::Z * up;
    if let Some(person) = moment.people.first() {
        let Portrait::Face = what else {
            let ways = [0.0, 40.0, 90.0, 180.0].map(|bearing| from(bearing, 0.06));
            return Some(cutout(&alone, &moment, &ways, Crop::Whole, SHEET[0], SHEET[1]));
        };
        // From the chin to over the hair, with room for ears and a hat.
        let middle = person.marks.eyes.lerp(person.marks.crown, 0.1);
        let crop = Crop::Round(middle, person.skull * 0.185);
        return Some(cutout(&alone, &moment, &[from(24.0, 0.05)], crop, FACE, FACE));
    }
    let size = moment.props.first()?.size;
    // What lies flat is seen from higher up.
    let up = if size.z < 0.2 * size.x.max(size.y) { 1.5 } else { 0.42 };
    match what {
        Portrait::Face => Some(cutout(&alone, &moment, &[from(32.0, up)], Crop::Whole, FACE, FACE)),
        Portrait::Sheet => {
            let ways = [from(0.0, 0.06), from(38.0, up), from(90.0, 0.06), from(180.0, 0.06)];
            Some(cutout(&alone, &moment, &ways, Crop::Whole, BROAD[0], BROAD[1]))
        }
    }
}

/// The scene with nobody and nothing in it but them, and what they wear or are made of.
fn alone(scene: &Scene, of: &str) -> Option<Scene> {
    let person = scene.cast.iter().position(|person| person.id == of);
    let thing = scene.props.iter().find(|prop| prop.id == of);
    let mut kept: Vec<Prop> = if person.is_none() { vec![still(thing?)] } else { Vec::new() };
    if let Some(first) = kept.first_mut() {
        (first.on, first.spot, first.at, first.lift, first.facing) = (None, None, [0.0, 0.0], 0.0, 0.0);
    }
    // What hangs on something that hangs on them comes along too.
    let mut last = 0;
    while last < scene.props.len() {
        last += 1;
        let holds = |name: &str| (person.is_some() && name == of) || kept.iter().any(|prop| prop.id == name);
        let more: Vec<Prop> = (scene.props.iter())
            .filter(|prop| prop.on.as_deref().is_some_and(holds) && !holds(&prop.id))
            .map(still)
            .collect();
        if more.is_empty() {
            break;
        }
        kept.extend(more);
    }
    let cast = person.map(|index| {
        let mut one = scene.cast[index].clone();
        one.actions.clear();
        (one.on, one.at, one.facing) = (None, [0.0, 0.0], 0.0);
        one.wears.top = Some(one.wears.top.unwrap_or_else(|| usual_top(index)));
        one
    });
    Some(Scene {
        light: Light { sky: Sky::Day, sun: None, haze: 0.0 },
        props: kept,
        cast: cast.into_iter().collect(),
        shots: Vec::new(),
        expect: Vec::new(),
        ..scene.clone()
    })
}

fn still(prop: &Prop) -> Prop {
    Prop { moves: Vec::new(), ..prop.clone() }
}

#[cfg(test)]
mod tests {
    use underpaint_schema::from_json;

    use super::{Portrait, portrait, portrayed};

    #[test]
    fn everybody_has_a_picture_with_nothing_behind_them() {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let all = portrayed(&scene);
        assert!(all.iter().any(|one| one == "wren"), "{all:?}");
        for of in all {
            let picture = portrait(&scene, &of, Portrait::Face).unwrap();
            let full = picture.rgba.iter().skip(3).step_by(4).filter(|alpha| **alpha == 255).count();
            let whole = picture.width * picture.height;
            assert!(full > whole / 50 && full < whole, "{of}: {full} of {whole}");
        }
        assert!(portrait(&scene, "nobody", Portrait::Face).is_none());
    }
}
