//! A whole body that rolls, slides, dives or stumbles.
//!
//! The body is first worked out as one that crouches, and is then turned as one piece and put on the ground. That is
//! enough for the plain guide, which shows how low somebody is and which way they go. The words carry the rest.

use std::f32::consts::{FRAC_PI_2, TAU};

use block_in_schema::Stunt;
use glam::{Quat, Vec3};

use crate::act::Posture;
use crate::body::{Figure, Loose, Part};
use crate::joint::{forward, right_of};
use crate::ride::Base;
use crate::time::{lerp, smooth};

/// Metres that a body goes over the ground in one turn.
const ROUND: f32 = 1.6;
/// The part of a roll in which the body goes round.
const FIRST: f32 = 0.08;
const LAST: f32 = 0.7;
/// Seconds in which a body gets low before the stunt, and up again after it.
const DOWN: f32 = 0.25;
const UP: f32 = 0.7;
/// Seconds in which the solid turns into the room that a stunt takes up, and back.
const MELT: f32 = 0.5;

/// One stunt of one person.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Tumble {
    pub stunt: Stunt,
    pub start: f32,
    pub end: f32,
    pub length: f32,
}

impl Tumble {
    /// How far the body is into it, from 0 to 1. It is upright again at the end.
    fn share(&self, time: f32) -> f32 {
        let whole = (self.end - self.start).max(0.1);
        smooth((time - self.start) / (whole * 0.3).min(0.3)) * smooth((self.end - time) / (whole * 0.4).min(0.45))
    }

    /// Bends the body, so that it gets low before it goes over and stands up from there.
    pub(crate) fn bend(&self, posture: &mut Posture, time: f32) {
        let low = smooth((time - self.start + DOWN) / DOWN) * (1.0 - smooth((time - self.end) / UP));
        let (crouch, bow) = match self.stunt {
            // Tucked in on the way down and up, and long while it goes round, or the legs swing about like a hinge.
            Stunt::Roll => (lerp(0.9, 0.15, self.share(time)), lerp(0.55, 0.05, self.share(time))),
            Stunt::Slide => (0.75, 0.0),
            Stunt::Dive => (0.35, 0.3),
            Stunt::Stumble => {
                let share = self.share(time);
                (0.3 * share, 0.75 * share)
            }
        };
        if self.stunt == Stunt::Stumble {
            (posture.crouch, posture.bow) = (posture.crouch.max(crouch), posture.bow.max(bow));
        } else {
            (posture.crouch, posture.bow) = (posture.crouch.max(crouch * low), posture.bow.max(bow * low));
        }
    }

    /// The room that the stunt takes up. It comes out of the solid while the body goes down, and goes back into it.
    pub(crate) fn loose(&self, figure: &Figure, time: f32) -> Option<Loose> {
        // Metres to the right, ahead and up, for each metre of the person.
        let (size, front) = match self.stunt {
            Stunt::Roll => (Vec3::new(1.05, 0.6, 0.45), 1.0),
            // As high as a crouch, and a model films a crouch. This is too low for one, and long enough to lean back in.
            Stunt::Slide => (Vec3::new(0.5, 1.15, 0.42), 0.4),
            Stunt::Dive => (Vec3::new(0.55, 1.15, 0.5), 1.0),
            Stunt::Stumble => return None,
        };
        let share = smooth((time - self.start + DOWN) / MELT) * (1.0 - smooth((time - self.end + 0.15) / MELT));
        let size = size * figure.height * Vec3::new(figure.wide, 1.0, 1.0);
        let centre = figure.place + Vec3::Z * (size.z / 2.0);
        (share > 0.0).then_some(Loose {
            share,
            soft: share,
            centre,
            size,
            front,
            turn: Quat::from_rotation_z(-figure.facing.to_radians()),
            head: None,
        })
    }

    /// Turns the body as one piece, and puts its lowest part on the ground.
    pub(crate) fn turn(&self, figure: Figure, time: f32) -> Figure {
        let share = self.share(time);
        if self.stunt == Stunt::Stumble || share <= 0.0 {
            return figure;
        }
        let gone = ((time - self.start) / (self.end - self.start).max(0.1)).clamp(0.0, 1.0);
        let (ahead, right) = (forward(figure.facing), right_of(figure.facing));
        let turn = match self.stunt {
            Stunt::Roll => {
                // Over the right shoulder: the body lies across the way and goes round its own length.
                // It has gone round before it starts to stand up.
                let rounds = (self.length * (LAST - FIRST) / ROUND).round().clamp(1.0, 4.0);
                Quat::from_axis_angle(right, -TAU * rounds * smooth((gone - FIRST) / (LAST - FIRST)))
                    * Quat::from_axis_angle(ahead, 1.4 * share)
            }
            // The chest is turned to one side, so that nobody lies flat with both feet to the camera.
            Stunt::Slide => Quat::from_axis_angle(Vec3::Z, -0.9 * share) * Quat::from_axis_angle(right, 0.85 * share),
            Stunt::Dive => Quat::from_axis_angle(right, -FRAC_PI_2 * 0.92 * share),
            Stunt::Stumble => Quat::IDENTITY,
        };
        let middle = figure.marks.waist;
        let hop = if self.stunt == Stunt::Dive {
            0.22 * figure.trunk * smooth(gone * 4.0) * smooth(1.6 - gone * 3.2)
        } else {
            0.0
        };
        let (place, facing, gaze) = (figure.place, figure.facing, figure.gaze);
        let mut turned = Base { place: middle - turn * middle, turn }.carry(figure);
        let lowest = turned.bones.iter().filter(|bone| !matches!(bone.part, Part::Hand | Part::Forearm));
        let lowest = lowest
            .flat_map(|bone| [bone.from.z - bone.from_radius, bone.to.z - bone.to_radius])
            .fold(f32::INFINITY, f32::min);
        let down = Vec3::Z * (lerp(0.0, -lowest, share) + hop);
        turned = Base { place: down, turn: Quat::IDENTITY }.carry(turned);
        // Where they are and which way they go does not turn over with them.
        (turned.place, turned.facing, turned.gaze) = (place, facing, gaze);
        turned
    }
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Detail, Likeness, Scene, from_json};

    use crate::{Figure, Stage};

    /// Somebody who runs 10 m and then does this for 4 m, seen this long after it starts.
    fn body(stunt: &str, after: f32) -> Figure {
        Stage::new(&scene(stunt)).at(3.0 + after).people.remove(0)
    }

    fn scene(stunt: &str) -> Scene {
        let text = format!(
            r#"{{ "version": 1, "id": "run", "fps": 24, "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0,
            "actions": [ {{ "kind": "walk", "to": [0, 10], "pace": "run", "start": 0, "end": 3 }},
            {{ "kind": "stunt", "stunt": "{stunt}", "to": [0, 14], "start": 3, "end": 4.2 }} ] }} ],
            "shots": [ {{ "id": "runs", "from": 0, "seconds": 8, "of": "red", "size": "full", "lens": 28 }} ] }}"#
        );
        from_json(text.as_bytes()).unwrap()
    }

    fn top(figure: &Figure) -> f32 {
        figure.bones.iter().flat_map(|bone| [bone.from.z, bone.to.z]).fold(0.0, f32::max)
    }

    #[test]
    fn a_roll_is_low_and_lies_across_the_way() {
        for after in [0.4, 0.5, 0.6, 0.7] {
            let red = body("roll", after);
            assert!(top(&red) < 0.9, "{after}: {}", top(&red));
            let (crown, feet) = (red.marks.crown, red.marks.feet);
            assert!((crown.x - feet.x).abs() > 1.5 * (crown.y - feet.y).abs(), "{after}: {crown} {feet}");
        }
    }

    #[test]
    fn a_dive_goes_head_first_and_a_slide_feet_first() {
        let ahead = |stunt| {
            let red = body(stunt, 0.6);
            red.marks.crown.y - red.marks.feet.y
        };
        assert!(ahead("dive") > 0.6, "{}", ahead("dive"));
        assert!(ahead("slide") < -0.2, "{}", ahead("slide"));
    }

    #[test]
    fn everybody_is_on_their_feet_again_after_it() {
        for stunt in ["roll", "slide", "dive", "stumble"] {
            let red = body(stunt, 3.0);
            assert!(red.marks.crown.z > 1.55, "{stunt}: {}", red.marks.crown);
            assert!((red.place.y - 14.0).abs() < 0.3, "{stunt}: {}", red.place);
        }
    }

    #[test]
    fn the_room_of_a_stunt_comes_and_goes_without_a_jump() {
        for stunt in ["roll", "slide", "dive"] {
            let scene = scene(stunt);
            let stage = Stage::new(&scene);
            let loose = |after: f32| stage.at(3.0 + after).people.remove(0).loose;
            assert_eq!(loose(2.5), None);
            let mut last = 0.0;
            for frame in -12_i8..48 {
                let share = loose(f32::from(frame) / 24.0).map_or(0.0, |loose| loose.share);
                assert!((share - last).abs() < 0.2, "{stunt} {frame}: {last} {share}");
                last = share;
            }
            assert!(loose(0.6).unwrap().share > 0.99);
        }
        assert_eq!(body("stumble", 0.6).loose, None);
        // Whoever is set as a blob stays one.
        let mut set = scene("dive");
        set.guide = vec![Detail { shape: Some(Likeness::Blob), ..Detail::default() }];
        assert_eq!(Stage::new(&set).at(3.6).people[0].loose, None);
    }
}
