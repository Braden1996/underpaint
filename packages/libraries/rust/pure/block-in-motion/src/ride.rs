//! Things that move by themselves, and what is carried by something else.

use block_in_schema::{Form, Key, Prop, Spot};
use glam::{Quat, Vec2, Vec3};

use crate::Stage;
use crate::body::Figure;
use crate::joint::bearing_of;
use crate::solid::{Guise, Solid, resting};
use crate::time::glide;

/// Where something is and how it is turned. Seen from it, x is to the right, y is ahead and z is up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Base {
    pub place: Vec3,
    pub turn: Quat,
}

impl Base {
    /// The middle of the lower end of a prop.
    pub(crate) fn of(solid: &Solid) -> Self {
        let turn = Quat::from_mat3(&glam::Mat3::from_cols(solid.axes[0], solid.axes[1], solid.axes[2]));
        Self { place: solid.centre - solid.axes[2] * (solid.size.z / 2.0), turn }
    }

    /// A place on somebody, turned as this part of them is.
    pub(crate) fn body(figure: &Figure, spot: Spot) -> Self {
        let marks = &figure.marks;
        let (place, ahead, up) = match spot {
            Spot::Head => (marks.eyes - figure.face * (0.05 * figure.skull), figure.face, marks.crown - marks.chin),
            Spot::Chest => (marks.chest, figure.chest, marks.shoulders - marks.chest),
            Spot::Shoulder => (marks.shoulders, figure.chest, marks.shoulders - marks.chest),
            Spot::Waist => (marks.waist, figure.chest, marks.chest - marks.waist),
            Spot::Hand | Spot::Wrist => (figure.hands[1], figure.chest, Vec3::Z),
        };
        let right = ahead.cross(up).normalize_or(Vec3::X);
        let up = right.cross(ahead).normalize_or(Vec3::Z);
        Self { place, turn: Quat::from_mat3(&glam::Mat3::from_cols(right, up.cross(right), up)) }
    }

    /// A place that is given from here.
    pub(crate) fn out(&self, place: Vec3) -> Vec3 {
        self.place + self.turn * place
    }

    /// A place on the stage, as it is seen from here.
    pub(crate) fn into(self, place: Vec3) -> Vec3 {
        self.turn.inverse() * (place - self.place)
    }

    /// The bearing of somebody who faces this bearing as it is seen from here.
    fn bearing(&self, facing: f32) -> f32 {
        bearing_of((self.turn * crate::forward(facing)).truncate())
    }

    /// Somebody who was worked out as if this were the middle of the stage.
    pub(crate) fn carry(&self, mut figure: Figure) -> Figure {
        let marks = &mut figure.marks;
        let places = [
            &mut marks.crown,
            &mut marks.brow,
            &mut marks.eyes,
            &mut marks.chin,
            &mut marks.shoulders,
            &mut marks.chest,
            &mut marks.waist,
            &mut marks.thighs,
            &mut marks.feet,
            &mut figure.place,
        ];
        for place in places.into_iter().chain(&mut figure.hands) {
            *place = self.out(*place);
        }
        for bone in &mut figure.bones {
            (bone.from, bone.to) = (self.out(bone.from), self.out(bone.to));
        }
        for way in figure.points.iter_mut().chain([&mut figure.chest, &mut figure.face]) {
            *way = self.turn * *way;
        }
        if let Some(loose) = &mut figure.loose {
            (loose.centre, loose.turn) = (self.out(loose.centre), self.turn * loose.turn);
        }
        (figure.facing, figure.gaze) = (self.bearing(figure.facing), self.bearing(figure.gaze));
        figure
    }
}

/// A prop as its keys say, before anything carries it.
pub(crate) fn keyed(prop: &Prop, time: f32) -> (Prop, f32) {
    let mut now = Prop { moves: Vec::new(), ..prop.clone() };
    let keys = || prop.moves.iter();
    let one = |pick: fn(&Key) -> Option<f32>| {
        glide(keys().filter_map(|key| Some((key.time, [pick(key)?]))), time).map(|[value]| value)
    };
    now.at = glide(keys().filter_map(|key| Some((key.time, key.at?))), time).unwrap_or(prop.at);
    now.tilt = glide(keys().filter_map(|key| Some((key.time, key.tilt?))), time).unwrap_or(prop.tilt);
    now.size = glide(keys().filter_map(|key| Some((key.time, key.size?))), time).unwrap_or(prop.size);
    now.lift = one(|key| key.lift).unwrap_or(prop.lift);
    now.facing = one(|key| key.facing).unwrap_or(prop.facing);
    (now, one(|key| key.shine).unwrap_or(1.0))
}

/// A prop where the scene and its keys put it. `carrier` is what it is on.
pub(crate) fn stood(prop: &Prop, time: f32, carrier: Option<(&str, Base)>) -> Solid {
    if prop.moves.is_empty() && prop.tilt.iter().all(|degrees| *degrees == 0.0) && carrier.is_none() {
        return resting(prop);
    }
    let (now, shine) = keyed(prop, time);
    let mut solid = Solid { shine, ..resting(&now) };
    let [pitch, roll] = now.tilt.map(f32::to_radians);
    let own =
        Quat::from_rotation_z(-now.facing.to_radians()) * Quat::from_rotation_x(-pitch) * Quat::from_rotation_y(roll);
    let foot = Vec2::from(now.at).extend(now.lift);
    let (root, base) = carrier
        .map_or((None, Base { place: Vec3::ZERO, turn: Quat::IDENTITY }), |(root, base)| (Some(root.to_owned()), base));
    let turn = base.turn * own;
    solid.axes = [turn * Vec3::X, turn * Vec3::Y, turn * Vec3::Z];
    solid.centre = base.out(foot) + solid.axes[2] * (solid.size.z / 2.0);
    // What points up or down has no bearing. It keeps that of what it is on.
    let flat = (base.turn * crate::forward(now.facing)).truncate();
    solid.facing = if flat.length() > 0.1 { bearing_of(flat) } else { now.facing };
    solid.root = root;
    solid
}

/// A form of the plain guide, where its prop is now.
pub(crate) fn formed(form: &Form, on: &Solid) -> Solid {
    let base = Base::of(on);
    let [pitch, roll] = form.tilt.map(f32::to_radians);
    let turn = base.turn * Quat::from_rotation_x(-pitch) * Quat::from_rotation_y(roll);
    let axes = [turn * Vec3::X, turn * Vec3::Y, turn * Vec3::Z];
    let size = Vec3::from(form.size);
    let foot = base.out(Vec2::from(form.at).extend(form.lift));
    let centre = foot + axes[2] * (size.z / 2.0);
    Solid { centre, size, shape: form.shape, axes, tint: form.colour, guise: Guise::Itself, ..on.clone() }
}

impl Stage<'_> {
    /// Where a person stands on the ground, without working out the body.
    pub fn place(&self, name: &str, time: f32) -> Option<Vec2> {
        let index = self.scene.cast.iter().position(|person| person.id == name)?;
        let place = self.tracks.get(index)?.place(time);
        Some(self.raft(index, time).map_or(place, |raft| raft.out(place.extend(0.0)).truncate()))
    }

    /// Where the prop is that carries somebody.
    pub(crate) fn raft(&self, index: usize, time: f32) -> Option<Base> {
        let name = self.scene.cast[index].on.as_ref()?;
        let prop = self.scene.props.iter().find(|prop| prop.id == *name)?;
        Some(Base::of(&self.solid(prop, time, &[])))
    }

    /// Whether two people are on the same thing, so that their places can be compared.
    pub(crate) fn beside(&self, one: usize, other: usize) -> bool {
        self.scene.cast[one].on == self.scene.cast[other].on
    }
}

#[cfg(test)]
mod tests {
    use block_in_schema::from_json;
    use glam::Vec3;

    use crate::{Guise, Stage};

    const SCENE: &str = r#"{ "version": 1, "id": "ride", "fps": 24, "props": [
        { "id": "ship", "at": [0, 0], "size": [4, 10, 1], "moves": [
            { "time": 0, "at": [0, 0], "facing": 0 }, { "time": 4, "at": [0, 20], "facing": 90 } ] },
        { "id": "mast", "on": "ship", "at": [0, 3], "lift": 1, "size": [0.3, 0.3, 6] },
        { "id": "flag", "on": "mast", "at": [0, 0], "lift": 6, "size": [0.1, 0.1, 2], "tilt": [90, 0] },
        { "id": "hat", "on": "mate", "spot": "head", "at": [0, 0], "lift": 0.1, "size": [0.3, 0.3, 0.1] }
      ], "cast": [ { "id": "mate", "height": 1.8, "on": "ship", "at": [1, 0], "facing": 0,
        "actions": [ { "kind": "look", "at": "flag", "start": 0 } ] } ] }"#;

    fn near(a: Vec3, b: Vec3) -> bool {
        a.distance(b) < 0.02
    }

    #[test]
    fn what_a_ship_carries_goes_with_it_and_turns_with_it() {
        let scene = from_json(SCENE.as_bytes()).unwrap();
        let end = Stage::new(&scene).at(5.0);
        let find = |name: &str| end.props.iter().find(|prop| prop.id == name).unwrap();
        // The ship faces east now, so what was ahead of its middle is east of it.
        assert!(near(find("mast").centre, Vec3::new(3.0, 20.0, 4.0)), "{:?}", find("mast"));
        assert!(near(find("flag").centre, Vec3::new(4.0, 20.0, 7.0)), "{:?}", find("flag"));
        let mate = &end.people[0];
        assert!(near(mate.place, Vec3::new(0.0, 19.0, 0.0)), "{mate:?}");
        assert!((mate.facing - 90.0).abs() < 60.0, "{}", mate.facing);
        assert!(find("hat").centre.distance(mate.marks.crown) < 0.25, "{:?} {:?}", find("hat"), mate.marks);
        assert_eq!(find("flag").root.as_deref(), Some("ship"));
    }

    #[test]
    fn a_thing_starts_and_stops_softly_and_never_goes_past_a_key() {
        let scene = from_json(SCENE.as_bytes()).unwrap();
        let stage = Stage::new(&scene);
        let north = |time: f32| stage.at(time).props[0].centre.y;
        assert!(north(0.1) < 0.1 && north(3.9) > 19.9);
        assert!((0_u8..40).all(|step| north(f32::from(step) / 10.0) <= 20.0 + 1e-3));
        assert!((north(2.0) - 10.0).abs() < 1e-3);
    }

    #[test]
    fn a_stand_in_goes_along_with_its_prop_and_covers_what_is_on_it() {
        let forms = r#""guide": [ { "at": [0, 5], "size": [1, 1, 2] } ], "moves""#;
        let scene = from_json(SCENE.replacen(r#""moves""#, forms, 1).as_bytes()).unwrap();
        let end = Stage::new(&scene).at(4.0);
        let [ship, mast, flag, hat] = [0, 1, 2, 3].map(|index| &end.props[index].guise);
        let Guise::Forms(forms) = ship else { panic!("the ship has forms: {ship:?}") };
        // The ship faces east now, so ahead of its middle is east of it.
        assert!(near(forms[0].centre, Vec3::new(5.0, 20.0, 1.0)), "{:?}", forms[0].centre);
        assert_eq!((mast, flag, hat), (&Guise::Covered, &Guise::Covered, &Guise::Itself));
    }
}
