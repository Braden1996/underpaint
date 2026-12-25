//! All sounds of a scene in one, as loud and from the side that the camera hears them.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};

use glam::Vec3;
use rayon::prelude::*;
use underpaint_camera::{View, view};
use underpaint_motion::{Moment, Stage};
use underpaint_schema::{Level, Scene, Shot, Sound};

use crate::make::make;
use crate::room::echo;
use crate::tool::{Chance, Filter, RATE_F, count, ease, second};

/// Seconds between two looks at where a sound comes from.
const LOOK: f32 = 0.125;
/// How much of the other sounds is left while somebody speaks.
const UNDER: f32 = 0.42;
/// The longest that a voice goes on after a cut to finish its word, in seconds.
const SPILL: f32 = 0.4;
/// How weak a voice is between two words, beside its loudest moment near the cut.
const WEAK: f32 = 0.12;

/// Sounds from files, by the path that the scene gives.
pub type Recordings = BTreeMap<String, Vec<f32>>;

/// A line that somebody speaks.
#[derive(Debug, Clone, PartialEq)]
pub struct Spoken {
    pub who: String,
    /// The scene's clock.
    pub start: f32,
    pub samples: Vec<f32>,
}

/// The sound of a film, for two ears.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stereo {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

impl Stereo {
    /// Goes on with another sound.
    pub fn add(&mut self, next: &Self) {
        self.left.extend(&next.left);
        self.right.extend(&next.right);
    }

    /// Exactly this long, so that sound and picture stay together over many scenes.
    pub fn last(&mut self, seconds: f64) {
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a film is a few hours at most")]
        let samples = (seconds.max(0.0) * f64::from(crate::tool::RATE)).round() as usize;
        self.left.resize(samples, 0.0);
        self.right.resize(samples, 0.0);
    }
}

fn last_of(scene: &Scene) -> f32 {
    scene.shots.iter().map(|shot| shot.from + shot.seconds).fold(0.0, f32::max)
}

/// The second at which a sound has ended.
pub(crate) fn end_of(scene: &Scene, sound: &Sound) -> f32 {
    let goes_on = sound.file.is_some() || sound.like.iter().any(|noise| noise.goes_on());
    sound.end.unwrap_or_else(|| if goes_on { last_of(scene) } else { sound.start + 1.2 })
}

/// Everything that is heard in a scene, cut together like its shots.
pub fn mix(scene: &Scene, lines: &[Spoken], recordings: &Recordings) -> Stereo {
    let stage = Stage::new(scene);
    let looks = looks(&stage);
    let long = count(last_of(scene));
    let sounds: Vec<(Option<&str>, Vec<f32>)> = (scene.sounds.par_iter().enumerate())
        .map(|(index, sound)| (sound.of.as_deref(), sounding(scene, sound, index, recordings, long)))
        .collect();
    let mut noise = Stereo::default();
    noise.last(f64::from(film_of(scene)));
    let mut speech = noise.clone();
    for (of, samples) in &sounds {
        cut(scene, &looks, *of, samples, Kind::Noise, &mut noise);
    }
    for line in lines {
        let mut samples = vec![0.0; long];
        lay_at(&mut samples, line.start, &loudness(line.samples.clone(), 0.13));
        // A voice stays near the middle, where people listen for it.
        cut(scene, &looks, Some(&line.who), &samples, Kind::Voice, &mut speech);
    }
    let room = [echo(&noise.left, 0.0), echo(&noise.right, 0.0007)];
    let mut under = 1.0;
    let mut talk = 0.0_f32;
    let mut out = noise;
    for index in 0..out.left.len() {
        let voice = [speech.left[index], speech.right[index]];
        talk = (voice[0].abs() + voice[1].abs()).max(talk * (1.0 - 5.0 / RATE_F));
        let goal = if talk > 0.02 { UNDER } else { 1.0 };
        under += (goal - under) * 14.0 / RATE_F;
        for ((side, voice), room) in [&mut out.left, &mut out.right].into_iter().zip(voice).zip(&room) {
            side[index] = soft((side[index] + room[index] * 0.3) * under + voice);
        }
    }
    out
}

fn film_of(scene: &Scene) -> f32 {
    scene.shots.iter().map(|shot| shot.seconds).sum()
}

/// Keeps the loudest moments below the top without a crack.
fn soft(sample: f32) -> f32 {
    let over = sample.abs() - 0.7;
    if over <= 0.0 { sample } else { (0.7 + 0.28 * libm::tanhf(over / 0.28)).copysign(sample) }
}

/// One sound on the scene's clock, as loud as its level.
fn sounding(scene: &Scene, sound: &Sound, index: usize, recordings: &Recordings, long: usize) -> Vec<f32> {
    let end = end_of(scene, sound);
    let seconds = (end - sound.start).max(0.05);
    let recorded = sound.file.as_ref().and_then(|file| recordings.get(file));
    let mut samples = recorded.cloned().unwrap_or_else(|| {
        let mut seed = DefaultHasher::new();
        (&scene.id, index).hash(&mut seed);
        let mut chance = Chance::new(seed.finish());
        let layers = sound.like.iter().map(|noise| {
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a seed of 24 bits is enough")]
            let seed = (chance.share() * 16_777_216.0) as u64;
            loudness(make(*noise, seconds, seed + 1), 0.1)
        });
        layers.fold(Vec::new(), |mut all, layer| {
            all.resize(all.len().max(layer.len()), 0.0);
            all.iter_mut().zip(layer).for_each(|(under, over)| *under += over);
            all
        })
    });
    if sound.end.is_some() {
        samples.truncate(count(seconds));
    }
    let edge = if sound.level == Level::Bed { 0.25 } else { 0.03 };
    let whole = second(samples.len());
    // A hit has its own start, and a fade would take it away.
    let starts = recorded.is_none() && sound.like.iter().any(|noise| noise.goes_on());
    for (index, sample) in samples.iter_mut().enumerate() {
        let time = second(index);
        let start = if starts { ease(time / edge) } else { 1.0 };
        *sample *= start * ease((whole - time) / edge);
    }
    let goal = match sound.level {
        Level::Bed => 0.03,
        Level::Main => 0.1,
        Level::Peak => 0.24,
    };
    let mut out = vec![0.0; long];
    lay_at(&mut out, sound.start, &loudness(samples, goal));
    out
}

/// Lays a sound at a second that may lie before the scene.
fn lay_at(out: &mut [f32], start: f32, samples: &[f32]) {
    let (from, skip) = (count(start), count(-start));
    out.iter_mut().skip(from).zip(samples.iter().skip(skip)).for_each(|(under, over)| *under += over);
}

/// Brings the loudest fifth of a second to this strength. A short hit is as loud as a long one then.
fn loudness(mut samples: Vec<f32>, goal: f32) -> Vec<f32> {
    let mut deep = Filter::default();
    // The ear hears little of what is very deep.
    let heard: Vec<f32> = samples.iter().map(|one| deep.pass(*one, 90.0, 0.7).high).collect();
    let window = count(0.2);
    #[expect(clippy::cast_precision_loss, reason = "a window has ten thousand samples")]
    let strength = |part: &[f32]| libm::sqrtf(part.iter().map(|one| one * one).sum::<f32>() / window as f32);
    let most = heard.chunks(window / 2).zip(heard.chunks(window / 2).skip(1).chain([&[][..]]));
    let most = most.map(|(one, next)| libm::hypotf(strength(one), strength(next))).fold(0.0, f32::max);
    let top = samples.iter().fold(0.0_f32, |top, one| top.max(one.abs()));
    if most > 0.0 && top > 0.0 {
        let gain = (goal / most).min(0.95 / top);
        for one in &mut samples {
            *one *= gain;
        }
    }
    samples
}

/// What the camera has before it at one second of a shot.
struct Look {
    view: View,
    moment: Moment,
}

fn looks(stage: &Stage<'_>) -> Vec<Vec<Look>> {
    let scene = stage.scene();
    let [wide, high] = scene.picture.map(f32::from);
    let look = |shot: &Shot, step: u16| {
        let time = shot.from + (f32::from(step) * LOOK).min(shot.seconds);
        Some(Look { view: view(stage, shot, time, wide / high.max(1.0))?, moment: stage.at(time) })
    };
    (scene.shots.par_iter())
        .map(|shot| {
            let steps = (0..u16::MAX).take_while(|step| f32::from(*step) * LOOK < shot.seconds + LOOK);
            steps.filter_map(|step| look(shot, step)).collect()
        })
        .collect()
}

/// How far to the right something is heard, from -1 to 1, and how loud.
fn heard(look: &Look, of: &str, wide: f32) -> Option<(f32, f32)> {
    let person = look.moment.people.iter().find(|one| one.id == of).map(|one| one.marks.chin);
    let place: Vec3 = person.or_else(|| look.moment.props.iter().find(|one| one.id == of).map(|one| one.centre))?;
    let seen = look.view.project(place);
    let side = if seen.z > 0.1 {
        seen.x
    } else {
        (place - look.view.eye).normalize_or(Vec3::ZERO).dot(look.view.right).signum()
    };
    let far = place.distance(look.view.eye);
    Some((side.clamp(-1.0, 1.0) * wide, libm::sqrtf(4.0 / far.max(4.0)).max(0.3)))
}

/// Samples from one place in a voice to the end of the word that is being said there, as far as its strength shows it.
fn finish(samples: &[f32], from: usize) -> usize {
    let (most, step) = (count(SPILL), count(0.01));
    let near = samples.get(from.saturating_sub(most)..samples.len().min(from + most)).unwrap_or_default();
    let top = |part: &[f32]| part.iter().fold(0.0_f32, |top, one| top.max(one.abs()));
    let quiet = top(near) * WEAK;
    let steps = near.get(most.min(from)..).unwrap_or_default().chunks(step).map(top);
    let strengths: Vec<f32> = steps.collect();
    let first = strengths.iter().position(|one| *one <= quiet);
    let weakest = || strengths.iter().enumerate().min_by(|one, other| one.1.total_cmp(other.1)).map(|(index, _)| index);
    first.or_else(weakest).unwrap_or(0) * step
}

/// A voice is not broken off in a word. Any other sound is.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Noise,
    Voice,
}

/// Cuts one sound of the scene's clock together as the shots are cut, and adds it to the film.
fn cut(scene: &Scene, looks: &[Vec<Look>], of: Option<&str>, samples: &[f32], kind: Kind, out: &mut Stereo) {
    let wide = if kind == Kind::Voice { 0.3 } else { 0.65 };
    let mut film = 0.0;
    for (index, (shot, looks)) in scene.shots.iter().zip(looks).enumerate() {
        let places: Vec<(f32, f32)> = of
            .map_or_else(Vec::new, |of| looks.iter().map(|look| heard(look, of, wide).unwrap_or((0.0, 1.0))).collect());
        let jumps = |other: Option<&Shot>, end: bool| {
            other.is_none_or(|other| {
                let (one, next) = if end { (shot, other) } else { (other, shot) };
                (one.from + one.seconds - next.from).abs() > 0.02
            })
        };
        let before = index.checked_sub(1).and_then(|before| scene.shots.get(before));
        let (starts, ends) = (jumps(before, false), jumps(scene.shots.get(index + 1), true));
        let (from, first) = (count(shot.from), count(film));
        let long = count(film + shot.seconds) - first;
        // Where the clock jumps, a voice finishes its word over the next picture, and a word that began before is left out.
        let word = |jumps: bool, place: usize| if jumps && kind == Kind::Voice { finish(samples, place) } else { 0 };
        let skip = word(starts && before.is_some(), from);
        let spill = word(ends && index + 1 < scene.shots.len(), from + long);
        for step in skip..long + spill {
            let Some(sample) = samples.get(from + step).filter(|sample| **sample != 0.0) else { continue };
            let time = second(step);
            let (side, loud) = between(&places, time / LOOK);
            // The two halves of a second that do not follow each other would click.
            let start = if starts { (second(step - skip) / 0.008).min(1.0) } else { 1.0 };
            let end = if ends { (second(long + spill - step) / 0.008).min(1.0) } else { 1.0 };
            let sample = sample * loud * start * end;
            let (right, left) = libm::sincosf((side + 1.0) * core::f32::consts::FRAC_PI_4);
            if let (Some(to_left), Some(to_right)) = (out.left.get_mut(first + step), out.right.get_mut(first + step)) {
                *to_left += sample * left * core::f32::consts::SQRT_2;
                *to_right += sample * right * core::f32::consts::SQRT_2;
            }
        }
        film += shot.seconds;
    }
}

fn between(places: &[(f32, f32)], at: f32) -> (f32, f32) {
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a shot has a few hundred looks")]
    let index = at.max(0.0) as usize;
    let Some(one) = places.get(index).or_else(|| places.last()) else { return (0.0, 1.0) };
    let next = places.get(index + 1).unwrap_or(one);
    let share = at - libm::floorf(at);
    (one.0 + (next.0 - one.0) * share, one.1 + (next.1 - one.1) * share)
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Level, Noise, Scene, Sound, from_json};

    use super::{Recordings, Spoken, Stereo, mix};
    use crate::tool::count;

    fn silent() -> Scene {
        from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap()
    }

    fn sound(start: f32, level: Level) -> Sound {
        Sound { caption: None, start, end: None, level, of: None, like: vec![Noise::Blow], file: None, how: None }
    }

    fn strength(part: &[f32]) -> f32 {
        part.iter().map(|one| one * one).sum::<f32>().sqrt()
    }

    fn played(scene: &Scene) -> Stereo {
        mix(scene, &[], &Recordings::new())
    }

    #[test]
    fn a_scene_without_sounds_is_silent_and_as_long_as_its_film() {
        let scene = silent();
        let film: f32 = scene.shots.iter().map(|shot| shot.seconds).sum();
        let out = played(&scene);
        assert!(out.left.len().abs_diff(count(film)) < 10 && strength(&out.left) == 0.0);
    }

    #[test]
    fn a_hit_is_heard_at_its_second_and_a_peak_is_louder() {
        let mut scene = silent();
        scene.sounds = vec![sound(2.0, Level::Main)];
        let main = played(&scene);
        assert!(strength(&main.left[..count(1.99)]) == 0.0 && strength(&main.left[count(2.0)..count(2.3)]) > 1.0);
        scene.sounds = vec![sound(2.0, Level::Peak)];
        assert!(strength(&played(&scene).left) > 1.5 * strength(&main.left));
    }

    #[test]
    fn a_recording_takes_the_place_of_what_is_made() {
        let mut scene = silent();
        let file = Some("bell.mp3".to_owned());
        scene.sounds = vec![Sound { file, ..sound(1.0, Level::Main) }];
        let made = played(&scene);
        let recordings = Recordings::from([("bell.mp3".to_owned(), vec![0.5; count(0.5)])]);
        assert_ne!(mix(&scene, &[], &recordings), made);
        assert!(strength(&made.left) > 0.0);
    }

    #[test]
    fn a_shot_that_shows_a_second_again_is_heard_again() {
        let mut scene = silent();
        scene.shots.truncate(1);
        scene.shots.push(scene.shots[0].clone());
        scene.sounds = vec![sound(scene.shots[0].from + 1.0, Level::Main)];
        let out = played(&scene);
        let long = count(scene.shots[0].seconds);
        assert!(strength(&out.left[long..]) > 1.0 && strength(&out.left[..long]) > 1.0);
    }

    #[test]
    fn a_voice_finishes_its_word_when_the_clock_jumps() {
        let mut scene = silent();
        scene.shots.truncate(2);
        scene.shots[0].seconds = 2.0;
        scene.shots[1].from = scene.shots[0].from + 5.0;
        // One word that ends 0.2 s after the cut, and another one after a pause.
        let start = scene.shots[0].from + 1.0;
        let word = |at: usize| if (count(1.2)..count(1.4)).contains(&at) { 0.0 } else { [0.5, -0.5][at % 2] };
        let who = scene.cast[0].id.clone();
        let line = Spoken { who, start, samples: (0..count(2.0)).map(word).collect() };
        let out = mix(&scene, &[line], &Recordings::new());
        assert!(strength(&out.left[count(2.1)..count(2.19)]) > 1.0, "the word goes on over the cut");
        assert_eq!(strength(&out.left[count(2.22)..]), 0.0, "and the next one does not start");
    }

    #[test]
    fn other_sounds_step_back_while_somebody_speaks() {
        let mut scene = silent();
        scene.sounds = vec![Sound { like: vec![Noise::Hum], ..sound(0.0, Level::Main) }];
        let alone = played(&scene);
        let who = scene.cast[0].id.clone();
        let line = Spoken { who, start: 1.0, samples: vec![0.0001; count(1.0)] };
        let quiet =
            Spoken { samples: (0..count(1.0)).map(|at| if at % 48 == 0 { 0.5 } else { 0.0 }).collect(), ..line };
        let spoken = mix(&scene, &[quiet], &Recordings::new());
        let (from, to) = (count(1.6), count(1.61));
        let least = |part: &[f32]| part.iter().map(|one| one.abs()).sum::<f32>();
        assert!(least(&spoken.left[from + 5..from + 40]) < least(&alone.left[from + 5..from + 40]), "{to}");
    }
}
