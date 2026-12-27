//! Who hangs from what, and which hand holds which wrist. The same words come back in every shot, because a hand that is
//! told in two ways changes places at the cut.

use block_in_motion::{Moment, Stage};
use block_in_schema::{Action, Hand, Performer, Pose, Shot, Spot};

use crate::deed::{Craft, Deed, MINE};
use crate::deeds::side;
use crate::words::{named, subject};

/// Seconds that it takes to come up over an edge.
const UP: f32 = 1.5;
/// Seconds of it that a shot has to show.
const RIM: f32 = 0.2;

/// "the left hand closed tight round the right wrist of Red". The wrist is the one that the guide shows in that hand.
/// Two people who hold each other are one sentence, told of the one who does not hang.
pub(crate) fn grip(stage: &Stage<'_>, person: &Performer, at: &str, hand: Hand, time: f32) -> Option<String> {
    let moment = stage.at(time);
    let find = |name: &str| moment.people.iter().find(|one| one.id == name);
    let mine = find(&person.id)?.hands[usize::from(hand == Hand::Right)];
    let [left, right] = find(at)?.hands.map(|other| other.distance_squared(mine));
    let theirs = if left < right { Hand::Left } else { Hand::Right };
    let other = stage.scene().cast.iter().find(|one| one.id == at)?;
    let back = holds(other, &person.id, time + BOTH) || holds(other, &person.id, time);
    let place = |name: &str| stage.scene().cast.iter().position(|one| one.id == name);
    let rank = |name: &str| (stage.hung(name, time).is_some(), place(name));
    if back && rank(&person.id) > rank(at) {
        return None;
    }
    if !stage.scene().direction.is_empty() && !back {
        return Some(format!("a {}-hand grip on {}'s {} wrist", side(hand), named(at), side(theirs)));
    }
    let back = if back { format!(", and {} holds on to the same arm", named(at)) } else { String::new() };
    Some(format!("the {} hand closed tight round the {} wrist of {}{back}", side(hand), side(theirs), named(at)))
}

/// Seconds between two hands that belong to one grip.
const BOTH: f32 = 0.3;

/// Whether somebody has another one by the wrist.
fn holds(who: &Performer, name: &str, time: f32) -> bool {
    who.actions.iter().any(|action| {
        matches!(action, Action::Reach { at, spot: Spot::Wrist, start, end, .. }
            if at == name && *start <= time && *end > time)
    })
}

/// A second at which somebody hangs with the hands on the edge, from `from` on. A short hang has no whole second.
pub(crate) fn hanging((start, end): (f32, f32), from: f32) -> f32 {
    from.max(start + 1.0).min(start.max(end - 0.05))
}

/// Seconds until the hands are on the edge.
const CATCH: f32 = 0.5;

/// The words of a drop for one frame. Before the hands are there, a picture of somebody who hangs is a wrong picture.
pub(crate) fn midair(does: &str, since: f32) -> Option<String> {
    let edge = does.strip_prefix(DROPS)?.split(" and hangs ").next()?;
    let words = "drops feet first, the floor gone from under both boots, the arms flung up to catch the edge of";
    (since < CATCH).then(|| format!("{words} {edge}"))
}

/// How the words of a drop begin.
pub(crate) const DROPS: &str = "drops, catches the edge of ";

/// How somebody hangs at one second: by which hands, and where the feet are.
pub(crate) fn hangs(stage: &Stage<'_>, person: &Performer, time: f32) -> Option<String> {
    let hung = stage.hung(&person.id, time)?;
    let by = match hung.hands {
        [true, true] => "by both hands, the arms straight",
        [true, false] => "by the left hand, that arm straight",
        [false, true] => "by the right hand, that arm straight",
        // Whoever has them by the wrist is in a sentence of its own.
        [false, false] => "over the drop, the arms straight",
    };
    let feet = if hung.wall {
        "the chest close against the wall and both feet braced on it"
    } else {
        "the legs loose in the air"
    };
    Some(format!("{by}, {feet}"))
}

/// Those who come up over an edge in this shot, and those who haul them.
pub(crate) fn hauls<'a>(stage: &'a Stage<'_>, shot: &'a Shot) -> impl Iterator<Item = Deed> + 'a {
    let cast = &stage.scene().cast;
    let ends = cast.iter().flat_map(|person| {
        person.actions.iter().filter_map(move |action| {
            let Action::Pose { pose: Pose::Hang, on: Some(on), end, .. } = action else { return None };
            Some((person, on, *end))
        })
    });
    // Whoever is halfway up at a cut goes on in the next shot. A moment at the rim of a shot says nothing.
    let last = shot.from + shot.seconds;
    let ends = ends.filter(move |(_, _, end)| last.min(end + UP) - end.max(shot.from) >= RIM);
    ends.flat_map(move |(person, on, end)| {
        let deed = |who: &Performer, does: String| Deed {
            who: named(&who.id),
            does,
            craft: Craft::Blocking,
            line: None,
            start: end,
            end: Some(end + UP),
            weight: MINE + 1,
            pace: None,
        };
        let hauler = cast.iter().find(|one| holds(one, &person.id, end));
        let edge = subject(stage.scene(), on);
        let on = if end < shot.from { "still " } else { "" };
        let comes = if hauler.is_some() && !stage.scene().direction.is_empty(){
            format!("comes over {edge}, chest then knee")
        } else if hauler.is_some() {
            format!("is {on}hauled up over the edge of {edge}, elbow first, then the chest, then one knee")
        } else {
            format!("{on}pulls themselves up over the edge of {edge}, the chest first, then one knee")
        };
        let low = hauler.filter(|one| moment_low(&stage.at(end), &one.id) &&
            !one.actions.iter().any(|action|matches!(action,Action::Pose{pose:Pose::Crouch,start,end:until,..} if *start<=end && end<*until)));
        let hauls = hauler.map(|one| {
            let body = if low.is_some() {
                ", back arched and shoulders heaving, the hips and legs still flat on the floor"
            } else {
                ", leaning back with the whole body"
            };
            deed(one, format!("{on}hauls {} up over the edge{body}", named(&person.id)))
        });
        hauls.into_iter().chain([deed(person, comes)])
    })
}

/// Whether somebody lies.
fn moment_low(moment: &Moment, name: &str) -> bool {
    let person = moment.people.iter().find(|one| one.id == name);
    person.is_some_and(|one| (one.marks.shoulders.z - one.marks.feet.z).abs() < 0.5 * one.height)
}

#[cfg(test)]
mod tests {
    use block_in_motion::Stage;
    use block_in_schema::from_json;

    use super::{Action, Pose, midair};
    use crate::deeds::deeds;

    #[test]
    fn a_grip_has_the_same_words_on_both_sides_of_a_cut() {
        let scene = from_json(&std::fs::read("../../../../../examples/ledge.scene.json").unwrap()).unwrap();
        let stage = Stage::new(&scene);
        let told = |shot: usize| -> Vec<String> {
            deeds(&stage, &scene.shots[shot]).iter().map(|deed| format!("{} {}", deed.who, deed.does)).collect()
        };
        let all =
            |shot: usize, words: &str| assert!(told(shot).iter().any(|one| one.contains(words)), "{:#?}", told(shot));
        all(0, "Red drops, catches the edge of");
        all(0, "by both hands, the arms straight, the chest close against the wall");
        let round = "the left hand closed tight round the right wrist of Red";
        all(0, &format!("Blue gets {round}"));
        all(1, &format!("keeps {round}"));
        all(1, "by the left hand, that arm straight");
        all(1, "Red hangs from the edge of the ledge by the left hand");
        all(1, "Blue hauls Red up over the edge, back arched and shoulders heaving, the hips and legs still flat");
    }

    #[test]
    fn a_cut_halfway_up_and_a_short_hang_keep_their_words() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/ledge.scene.json").unwrap()).unwrap();
        // The hang ends at 5 seconds, and the cut is half a second later.
        (scene.shots[0].seconds, scene.shots[1].from, scene.shots[1].seconds) = (5.5, 5.5, 2.5);
        let told = |scene: &block_in_schema::Scene, shot: usize| -> Vec<String> {
            let stage = Stage::new(scene);
            deeds(&stage, &scene.shots[shot]).iter().map(|deed| format!("{} {}", deed.who, deed.does)).collect()
        };
        let has = |told: &[String], words: &str| assert!(told.iter().any(|one| one.contains(words)), "{told:#?}");
        has(&told(&scene, 0), "Blue hauls Red up");
        has(&told(&scene, 1), "Blue still hauls Red up");
        has(&told(&scene, 1), "Red is still hauled up");
        if let Action::Pose { end, .. } = &mut scene.cast[0].actions[0] {
            *end = 1.2;
        }
        has(&told(&scene, 0), "Red drops, catches the edge of the ledge and hangs by both hands");
        has(&told(&scene, 0), "her weight snaps the arms straight");
    }

    #[test]
    fn a_frame_of_the_drop_does_not_say_that_they_hang() {
        let does = "drops, catches the edge of the ledge and hangs by both hands, the arms straight";
        let falls = midair(does, 0.2).unwrap();
        assert!(falls.ends_with("to catch the edge of the ledge") && !falls.contains("hangs"), "{falls}");
        assert_eq!(midair(does, 0.6), None);
        assert_eq!(midair("sits down", 0.2), None);
    }

    #[test]
    fn who_lay_gets_up_on_the_knees_and_does_not_walk_there() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/ledge.scene.json").unwrap()).unwrap();
        let red = &mut scene.cast[0];
        let up = red.actions.iter().find_map(|action| {
            let Action::Pose { pose: Pose::Prone, end, .. } = action else { return None };
            Some(*end)
        });
        let up = up.unwrap();
        red.actions.push(Action::Pose { pose: Pose::Kneel, on: None, start: up, end: up + 2.0, how: None });
        let last = scene.shots.len() - 1;
        scene.shots[last].seconds = up + 1.0 - scene.shots[last].from;
        let stage = Stage::new(&scene);
        let told: Vec<String> =
            deeds(&stage, &scene.shots[last]).iter().map(|deed| format!("{} {}", deed.who, deed.does)).collect();
        assert!(told.iter().any(|one| one == "Red gets up on both knees"), "{told:#?}");
        assert!(!told.iter().any(|one| one.starts_with("Red walks")), "{told:#?}");
    }
}
