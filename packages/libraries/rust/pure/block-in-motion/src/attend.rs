//! Where somebody looks: the eyes and the head go first, and the body follows.

use block_in_schema::Performer;
use glam::Vec3;

use crate::act::Posture;
use crate::joint::{bearing_of, turn_between};
use crate::time::smooth;
use crate::track::{BACK, Track, turning};

/// How far the head turns before the body has to follow, and how far it can turn at all.
const HEAD_EASY: f32 = 35.0;
pub(crate) const HEAD_MOST: f32 = 70.0;
/// Seconds that the head takes, and seconds after which the body follows.
const HEAD: f32 = 0.45;
const LATER: f32 = 0.15;
/// Metres within which a thing is in somebody's own hands.
const OWN: f32 = 0.2;

/// Which way somebody faces and looks.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Attention {
    /// The bearing of the body.
    pub facing: f32,
    /// The bearing of the face.
    pub gaze: f32,
    /// How far the face is up, in radians.
    pub nod: f32,
    /// How completely they look at something, from 0 to 1.
    pub share: f32,
}

/// `look` is the place looked at, the seconds since it was first looked at, and the seconds that are left. `lower` is where
/// the eyes are of somebody who is on the front or hangs, and how far they are there.
pub(crate) fn attend(
    person: &Performer,
    track: &Track,
    time: f32,
    posture: &Posture,
    look: Option<(Vec3, f32, f32)>,
    lower: Option<(Vec3, f32)>,
) -> Attention {
    let heading = track.heading(time);
    let Some((at, since, left)) = look else {
        return Attention { facing: heading, gaze: heading, nod: 0.0, share: 0.0 };
    };
    let low = posture.sit.max(posture.kneel).max(posture.lie);
    let eyes = track.place(time).extend(person.height * (0.93 - 0.35 * low));
    let lying = lower.map_or(0.0, |(_, share)| share);
    let eyes = lower.map_or(eyes, |(low, share)| eyes.lerp(low, share));
    let low = low.max(lying);
    let gap = at - eyes;
    // What is in their own hands is in front of them: only the head goes down to it.
    let near = gap.truncate().length() < OWN;
    let turn = if near { 0.0 } else { turn_between(heading, bearing_of(gap.truncate())) };
    let share = smooth(since / HEAD) * smooth((left + BACK) / BACK) * (1.0 - posture.lie);
    let excess = (turn.abs() - HEAD_EASY).max(0.0).copysign(turn);
    let followed = smooth((since - LATER) / turning(excess));
    let body = excess * followed * track.stands(time) * (1.0 - low);
    let head = ((turn - body) * share).clamp(-HEAD_MOST, HEAD_MOST);
    let nod = libm::atan2f(gap.z, gap.truncate().length().max(0.3))
        .clamp(-0.5 * lying.mul_add(1.2, 1.0), 0.4 * lying.mul_add(1.2, 1.0))
        * share;
    Attention { facing: heading + body, gaze: heading + body + head, nod, share }
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Action, from_json};

    use crate::Stage;

    #[test]
    fn nobody_turns_away_from_what_is_in_their_hands_or_at_their_feet() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let facing = |scene: &block_in_schema::Scene| Stage::new(scene).at(9.6).people[1].facing;
        let before = facing(&scene);
        assert_eq!(scene.cast[1].id, "osric");
        scene.cast[1].actions.push(Action::Look { at: "letter".to_owned(), start: 8.6, end: None, how: None });
        let turned = crate::turn_between(before, facing(&scene)).abs();
        assert!(turned < 3.0, "{turned}");
        // The letter falls at 10.95 seconds, and is still looked at.
        assert!(Stage::new(&scene).at(14.0).people[1].gaze.is_finite());
    }

    #[test]
    fn a_glance_goes_there_and_comes_back_while_the_feet_run_on() {
        let text = r#"{ "version": 1, "id": "run", "fps": 24, "props": [ { "id": "wolf", "at": [2, -6], "size": [1, 1, 1] } ],
            "cast": [ { "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "actions": [
            { "kind": "walk", "to": [0, 24], "pace": "run", "start": 0, "end": 8 },
            { "kind": "look", "at": "wolf", "start": 3, "end": 3.8 } ] } ],
            "shots": [ { "id": "runs", "from": 0, "seconds": 9, "of": "red", "size": "full", "lens": 28 } ] }"#;
        let scene = from_json(text.as_bytes()).unwrap();
        let stage = Stage::new(&scene);
        let head = |time: f32| {
            let red = stage.at(time).people.remove(0);
            crate::turn_between(red.facing, red.gaze).abs()
        };
        assert!(head(2.5) < 15.0 && head(3.6) > 50.0 && head(4.8) < 15.0, "{} {} {}", head(2.5), head(3.6), head(4.8));
        assert!(stage.at(3.8).people[0].place.y - stage.at(3.0).people[0].place.y > 1.8);
    }
}
