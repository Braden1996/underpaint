//! One take of a scene that is too full for one. A video model that reads more than it plays leaves something out, and nobody
//! chooses what. Two takes that share a frame look like one, when nothing changes at the join.

use std::collections::BTreeMap;

use block_in_camera::view;
use block_in_draw::Guide;
use block_in_motion::Stage;
use block_in_schema::{Action, Operator, Scene, Shot, Stand};
use rayon::prelude::*;

use crate::Video;

/// How many times more words than it plays a model gets before the scene is too full for one take.
const FULL: f32 = 1.2;
/// Up to so many seconds a film may be cut into takes at every whole second, and beyond it only at its cuts.
const SHORT: f32 = 30.0;
/// What one more take costs. Words too many cost their square over the words that the model plays, because one take that is far
/// too full is worse than two that are a little too full.
const TAKE: f32 = 10.0;
/// What a join inside a shot costs, and one in the middle of a change or a hard action.
const JOIN: f32 = 10.0;
const BUSY: f32 = 200.0;
/// Seconds around a join in which nothing should change.
const CALM: f32 = 0.15;
/// The share of a guess at the words of a take that is surely not too much.
const LOW: f32 = 0.8;
/// Keys a second for a camera whose shot is cut in two.
const KEYS: f32 = 12.0;

/// How long the film of a scene is.
pub(crate) fn long(scene: &Scene) -> f32 {
    scene.shots.iter().map(|shot| shot.seconds).sum()
}

/// The scene from one second of the film to another, with what is true there from the start. People, things and the camera
/// are at every moment where they are in the whole.
#[must_use]
pub fn part(scene: &Scene, [from, to]: [f32; 2]) -> Scene {
    let mut part = scene.clone();
    let mut film = 0.0;
    part.shots = Vec::new();
    for shot in &scene.shots {
        let (first, last) = ((from - film).clamp(0.0, shot.seconds), (to - film).clamp(0.0, shot.seconds));
        film += shot.seconds;
        if last - first < 0.5 / f32::from(scene.fps.max(1)) {
            continue;
        }
        let mut own = shot.clone();
        if last - first < shot.seconds {
            if let Some(rig) = &mut own.rig {
                // Keep the original progress, midpoint and smoothing window through nested slices.
                rig.clock.get_or_insert([shot.from, shot.seconds]);
            } else if own.path.is_empty() {
                (own.path, own.operator) = (way(scene, shot), Operator::Locked);
            }
        }
        (own.from, own.seconds) = (shot.from + first, last - first);
        own.events.retain(|event| (own.from..own.from + own.seconds).contains(&event.time));
        part.shots.push(own);
    }
    // What is over before the first frame is how things are, and what comes after the last one is nobody's business here.
    let start = part.shots.iter().map(|shot| shot.from).fold(f32::MAX, f32::min);
    let end = part.shots.iter().map(|shot| shot.from + shot.seconds).fold(0.0, f32::max);
    for person in &mut part.cast {
        let done = person.outfits.iter().filter(|one| one.end <= start).count();
        let worn = person
            .worn()
            .nth(done)
            .map(|worn| (worn.look.map(str::to_owned), worn.image.map(str::to_owned), worn.wears));
        if let Some((look, image, wears)) = worn.filter(|_| done > 0) {
            // "The same officer in a jacket" is the same as nobody when the first clothes are not told.
            let look = look.map(|look| look.replacen("The same ", "The ", 1).replacen("the same ", "the ", 1));
            (person.look, person.image, person.wears) = (look, image, wears);
        }
        person.outfits.drain(..done);
        person.outfits.retain(|one| one.start < end);
    }
    let gone = part.scenery.iter().filter(|one| one.end <= start).count().saturating_sub(1);
    part.scenery.drain(..gone);
    part.scenery.retain(|one| one.start < end);
    if let Some(first) = part.scenery.first_mut().filter(|one| one.end <= start) {
        (first.start, first.end) = (start, start);
    }
    part.blurs.retain(|one| one.start < end && one.end > start);
    let left = |name: &String| {
        scene.shots.iter().any(|shot| shot.id == *name) && !part.shots.iter().any(|shot| shot.id == *name)
    };
    part.guide.retain(|one| !one.shot.as_ref().is_some_and(left));
    part.sounds.retain(|one| one.start < end);
    // What the whole scene has proved.
    part.expect.clear();
    part
}

/// The camera of a shot, written down second by second: a half of it no longer knows how the whole one moves.
fn way(scene: &Scene, shot: &Shot) -> Vec<Stand> {
    let stage = Stage::new(scene);
    let aspect = f32::from(scene.picture[0]) / f32::from(scene.picture[1].max(1));
    let keys = (0_u16..).map(f32::from).take_while(|key| *key <= (shot.seconds * KEYS).ceil());
    let seen = keys.filter_map(|key| {
        let time = shot.from + (key / KEYS).min(shot.seconds);
        let view = view(&stage, shot, time, aspect)?;
        let level = block_in_camera::View::new(view.eye, view.eye + view.ahead, view.lens, aspect, 0.0);
        let roll = libm::atan2f(-view.right.dot(level.up), view.right.dot(level.right)).to_degrees();
        let at = view.eye + view.ahead * 4.0;
        Some(Stand { time, eye: view.eye.into(), at: at.into(), lens: Some(view.lens), roll: Some(roll) })
    });
    seen.collect()
}

/// The words that nobody may leave out, however many the model plays.
fn told(scene: &Scene, guide: Guide, words: usize) -> usize {
    crate::prompt::prompt(scene, &crate::pictures(scene), guide, words).text.split_whitespace().count()
}

/// Whether this model would leave out what somebody wrote, and nobody could say what.
pub fn full(scene: &Scene, guide: Guide, model: &Video) -> bool {
    number(told(scene, guide, model.words)) > number(model.words) * FULL
}

fn number(words: usize) -> f32 {
    f32::from(u16::try_from(words).unwrap_or(u16::MAX))
}

/// The takes to film this scene in, by the seconds of the film: one, when it fits. Joins lie on cuts where they can, and
/// never in a change of clothes or place, or in an action that is soft in the guide, when there is a way round it.
pub fn takes(scene: &Scene, guide: Guide, model: &Video) -> Vec<[f32; 2]> {
    let end = long(scene);
    let [least, most] = model.seconds.map(f32::from);
    if end <= most && !full(scene, guide, model) {
        return vec![[0.0, end]];
    }
    let mut cuts = vec![0.0];
    for shot in &scene.shots {
        cuts.push(cuts.last().copied().unwrap_or(0.0) + shot.seconds);
    }
    let mut joins = cuts.clone();
    if end <= SHORT || scene.shots.iter().any(|shot| shot.seconds > most) {
        joins.extend((1_u16..).map(f32::from).take_while(|second| *second < end));
    }
    joins.sort_by(f32::total_cmp);
    joins.dedup_by(|a, b| (*a - *b).abs() < 0.02);
    // The words of every stretch would take a minute to write. Those of the pieces between two joins do not: a stretch has the
    // words of its pieces, and what every piece repeats, such as who is who, only once.
    let pieces: Vec<f32> =
        joins.par_windows(2).map(|pair| number(told(&part(scene, [pair[0], pair[1]]), guide, 0))).collect();
    let every = pieces.iter().sum::<f32>() - number(told(scene, guide, 0));
    let same = (every / number(pieces.len().max(2) - 1)).max(0.0);
    let mut known: BTreeMap<(usize, usize), f32> = BTreeMap::new();
    loop {
        let words = |from: usize, to: usize| {
            let guess = || LOW * (pieces[from..to].iter().map(|piece| piece - same).sum::<f32>() + same);
            known.get(&(from, to)).copied().unwrap_or_else(guess)
        };
        let way = cheapest(&joins, |from, to| {
            let seconds = joins[to] - joins[from];
            let whole = (seconds - seconds.round()).abs() < 0.02;
            let join = if to + 1 == joins.len() { 0.0 } else { seam(scene, &cuts, joins[to]) };
            let much = (words(from, to) - number(model.words)).max(0.0);
            (whole && seconds > least - 0.02 && seconds < most + 0.02)
                .then_some((much / number(model.words)).mul_add(much, TAKE + join))
        });
        // The guess is too low, so no good take is passed over. What it chooses is written out, until all of it is.
        let new: Vec<(usize, usize)> = way.iter().copied().filter(|take| !known.contains_key(take)).collect();
        if new.is_empty() {
            let takes: Vec<[f32; 2]> = way.iter().map(|(from, to)| [joins[*from], joins[*to]]).collect();
            return if takes.is_empty() { vec![[0.0, end]] } else { takes };
        }
        for (from, to) in new {
            let words = told(&part(scene, [joins[from], joins[to]]), guide, model.words);
            known.insert((from, to), number(words));
        }
    }
}

/// The joins of these takes that no cut hides. Both takes need the same picture there: one ends on it, and the other begins.
pub fn shared(scene: &Scene, takes: &[[f32; 2]]) -> Vec<f32> {
    let cuts = scene.shots.iter().scan(0.0, |film, shot| {
        *film += shot.seconds;
        Some(*film)
    });
    let cuts: Vec<f32> = cuts.collect();
    let joins = takes.iter().skip(1).map(|[from, _]| *from);
    joins.filter(|join| cuts.iter().all(|cut| (cut - join).abs() >= 0.02)).collect()
}

/// The cheapest way from the first join to the last, as pairs of joins. It is empty when there is none. `cost` says what one
/// take costs, or that there is no such take.
fn cheapest(joins: &[f32], cost: impl Fn(usize, usize) -> Option<f32>) -> Vec<(usize, usize)> {
    // The cost of the way to each join, and the join before it.
    let mut best: Vec<Option<(f32, usize)>> = vec![None; joins.len()];
    best[0] = Some((0.0, 0));
    for to in 1..joins.len() {
        for from in 0..to {
            let all = best[from].and_then(|(so_far, _)| Some(so_far + cost(from, to)?));
            if let Some(all) = all.filter(|all| best[to].is_none_or(|(least, _)| *all < least)) {
                best[to] = Some((all, from));
            }
        }
    }
    let (mut way, mut to) = (Vec::new(), joins.len() - 1);
    while let Some((_, from)) = best[to].filter(|_| to > 0) {
        way.push((from, to));
        to = from;
    }
    way.reverse();
    way
}

/// How much a join at this second of the film shows.
fn seam(scene: &Scene, cuts: &[f32], film: f32) -> f32 {
    if cuts.iter().any(|cut| (cut - film).abs() < 0.02) {
        return 0.0;
    }
    let shot = cuts.iter().rposition(|cut| *cut < film).unwrap_or(0);
    let Some(time) = scene.shots.get(shot).map(|own| own.from + film - cuts[shot]) else { return 0.0 };
    let busy = |start: f32, end: f32| start - CALM < time && time < end + CALM;
    let changes = scene.cast.iter().flat_map(|one| &one.outfits).any(|one| busy(one.start, one.end))
        || scene.scenery.iter().any(|one| busy(one.start, one.end))
        || scene.blurs.iter().any(|one| busy(one.start, one.end))
        || scene.cast.iter().flat_map(|one| &one.actions).any(|one| {
            // Half a line in each of two takes is no line.
            matches!(one, Action::Say { start, end, .. } if busy(*start, *end))
        });
    if changes { BUSY } else { JOIN }
}

#[cfg(test)]
mod tests {
    use block_in_camera::view;
    use block_in_draw::Guide;
    use block_in_motion::Stage;
    use block_in_schema::{Detail, Scene, from_json};

    use super::{part, takes};
    use crate::SEEDANCE_2_5;

    fn letter() -> Scene {
        from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap()
    }

    #[test]
    fn a_sliced_rig_keeps_every_frame_through_a_pole_and_a_full_turn() {
        let scene = from_json(
            br#"{
            "version":1,"id":"loop","fps":24,"props":[{"id":"post","at":[0,0],"size":[1,1,2]}],
            "shots":[{"id":"pole","from":3,"seconds":6,"of":"post","size":"wide","lens":36,
            "operator":"handheld","rig":{"base":{"kind":"fixed","eye":[0,-4,1],"at":[0,0,1]},
            "cues":[{"kind":"verticalArc","degrees":180},{"kind":"roll","degrees":540},
            {"kind":"orbit","degrees":360},{"kind":"zoom","lens":55,"span":[0.45,0.9]}]}}]
        }"#,
        )
        .unwrap();
        let slice = part(&part(&scene, [1.0, 5.0]), [0.5, 3.5]);
        let (first, second) = (Stage::new(&scene), Stage::new(&slice));
        for frame in 0..72_u8 {
            let time = 4.5 + f32::from(frame) / 24.0;
            let a = view(&first, &scene.shots[0], time, 2.39).unwrap();
            let b = view(&second, &slice.shots[0], time, 2.39).unwrap();
            assert_eq!(a, b);
        }
        assert!(crate::prompt(&slice, Guide::Plain).contains("25.0–75.0%"));
    }

    #[test]
    fn an_early_slice_keeps_the_original_performance_for_a_locked_subject_rig() {
        let scene = from_json(
            br#"{
            "version":1,"id":"wait","fps":24,
            "cast":[{"id":"red","at":[0,0],"height":1.7,"facing":0}],
            "shots":[{"id":"pause","from":2,"seconds":12,"of":"red","size":"close","lens":65,
            "operator":"locked","rig":{"base":{"kind":"subject"}}}]
        }"#,
        )
        .unwrap();
        let slice = part(&scene, [0.0, 1.0]);
        let (whole, early) = (Stage::new(&scene), Stage::new(&slice));
        // The locked camera takes its aim at 8 s, well after this one-second clip ends.
        for frame in 0..24_u8 {
            let time = 2.0 + f32::from(frame) / 24.0;
            let a = view(&whole, &scene.shots[0], time, 2.39).unwrap();
            let b = view(&early, &slice.shots[0], time, 2.39).unwrap();
            assert_eq!(a, b);
        }
        assert!((whole.end() - early.end()).abs() < 1e-5);
    }

    #[test]
    fn a_half_of_a_shot_is_seen_by_the_same_camera() {
        let whole = letter();
        for shot in &whole.shots {
            let before: f32 =
                whole.shots.iter().take_while(|other| other.id != shot.id).map(|other| other.seconds).sum();
            let half = part(&whole, [before + shot.seconds / 2.0, before + shot.seconds]);
            let (first, second) = (Stage::new(&whole), Stage::new(&half));
            for share in [0.55, 0.8, 0.98] {
                let time = shot.seconds.mul_add(share, shot.from);
                let (a, b) =
                    (view(&first, shot, time, 2.39).unwrap(), view(&second, &half.shots[0], time, 2.39).unwrap());
                assert!(a.eye.distance(b.eye) < 0.03, "{} at {time}: {} and {}", shot.id, a.eye, b.eye);
                assert!(a.ahead.dot(b.ahead) > 0.9995 && a.up.dot(b.up) > 0.9995, "{} at {time}", shot.id);
            }
        }
    }

    #[test]
    fn what_is_set_for_another_shot_stays_behind() {
        let mut whole = letter();
        let of = |shot: &str| Detail { shot: Some(shot.to_owned()), blur: Some(0.5), ..Detail::default() };
        let (first, last) = (whole.shots[0].clone(), whole.shots.last().unwrap().id.clone());
        whole.guide = vec![of(&first.id), of(&last), of("nowhere")];
        // A name that no shot ever had is still a mistake.
        assert_eq!(part(&whole, [0.0, first.seconds]).guide, [of(&first.id), of("nowhere")]);
    }

    #[test]
    fn a_change_that_is_over_is_how_things_are() {
        let run = from_json(
            br#"{ "version": 1, "id": "run", "fps": 24,
              "scenery": [{ "look": "a station", "start": 0, "end": 0 }, { "look": "a hotel", "start": 4, "end": 5 }],
              "cast": [{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "look": "a suit",
                "outfits": [{ "look": "The same woman in a gown", "start": 4.5, "end": 5.5 }] }],
              "shots": [{ "id": "runs", "from": 0, "seconds": 10, "of": "red", "size": "full", "lens": 24 }] }"#,
        )
        .unwrap();
        let after = part(&run, [6.0, 10.0]);
        assert_eq!((after.cast[0].look.as_deref(), after.cast[0].outfits.len()), (Some("The woman in a gown"), 0));
        assert_eq!((after.scenery.len(), after.scenery[0].look.as_deref()), (1, Some("a hotel")));
        let before = part(&run, [0.0, 4.0]);
        assert_eq!((before.cast[0].look.as_deref(), before.cast[0].outfits.len()), (Some("a suit"), 0));
        assert_eq!(before.scenery.len(), 1);
    }

    #[test]
    fn a_scene_that_is_too_full_is_filmed_in_takes_that_the_model_makes() {
        let mut full = letter();
        full.shots.truncate(4);
        full.shots[3].seconds = 1.0;
        for shot in &mut full.shots {
            shot.story = Some(format!("The {} beats on the shutters. ", shot.id).repeat(40));
        }
        let takes = takes(&full, Guide::Plain, &SEEDANCE_2_5);
        assert!(takes.len() > 1, "{takes:?}");
        assert!((takes[0][0], takes[takes.len() - 1][1]) == (0.0, 8.0), "{takes:?}");
        assert!(takes.windows(2).all(|pair| (pair[0][1] - pair[1][0]).abs() < 1e-3), "{takes:?}");
        assert!(takes.iter().all(|[from, to]| to - from > 3.9), "{takes:?}");
    }
}
