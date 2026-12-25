//! When each sound and each line is heard, in the seconds of the finished film. Captions and timelines ask this.

use serde::Serialize;
use underpaint_schema::{Action, Level, Noise, Scene};

use crate::mix::end_of;

/// Seconds that a caption stays at least, so that it can be read.
const READ: f32 = 1.6;
/// Seconds after which the caption of the place itself goes away. The sound goes on.
const BED: f32 = 3.5;
/// The same for anything else.
const LONG: f32 = 5.0;

/// A sound in the film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Heard {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    pub level: Level,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
    pub like: Vec<Noise>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
    pub start: f32,
    pub end: f32,
    /// The second at which its caption goes.
    pub read: f32,
}

/// A spoken line in the film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Said {
    pub who: String,
    pub line: String,
    pub start: f32,
    pub end: f32,
}

/// The stretches of the film that show a stretch of the scene's clock. Shots that follow each other make one.
fn stretches(scene: &Scene, start: f32, end: f32) -> Vec<(f32, f32)> {
    let mut found: Vec<(f32, f32)> = Vec::new();
    let (mut film, mut story) = (0.0, f32::MIN);
    for shot in &scene.shots {
        let (from, to) = (start.max(shot.from), end.min(shot.from + shot.seconds));
        if to > from {
            let (from, to) = (from - shot.from + film, to - shot.from + film);
            match found.last_mut() {
                Some(last) if (story - shot.from).abs() < 0.02 && (last.1 - from).abs() < 0.02 => last.1 = to,
                _ => found.push((from, to)),
            }
        }
        film += shot.seconds;
        story = shot.from + shot.seconds;
    }
    found
}

/// Every sound of a scene, in the order in which they start.
pub fn heard(scene: &Scene) -> Vec<Heard> {
    let whole: f32 = scene.shots.iter().map(|shot| shot.seconds).sum();
    let mut found = Vec::new();
    for sound in &scene.sounds {
        for (start, end) in stretches(scene, sound.start, end_of(scene, sound)) {
            let most = if sound.level == Level::Bed { BED } else { LONG };
            found.push(Heard {
                caption: sound.caption.clone(),
                level: sound.level,
                of: sound.of.clone(),
                like: sound.like.clone(),
                file: sound.file.clone(),
                how: sound.how.clone(),
                start,
                end,
                read: (start + (end - start).clamp(READ, most)).min(whole),
            });
        }
    }
    found.sort_by(|one, other| one.start.total_cmp(&other.start));
    found
}

/// Every line of a scene that a shot films, in the order in which they start.
pub fn said(scene: &Scene) -> Vec<Said> {
    let mut found = Vec::new();
    for person in &scene.cast {
        for action in &person.actions {
            let Action::Say { line, start, end, .. } = action else { continue };
            found.extend(stretches(scene, *start, *end).into_iter().map(|(start, end)| Said {
                who: person.id.clone(),
                line: line.clone(),
                start,
                end,
            }));
        }
    }
    found.sort_by(|one, other| one.start.total_cmp(&other.start));
    found
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Level, Noise, Scene, Sound, from_json};

    use super::{heard, said};

    fn letter(sounds: Vec<Sound>) -> Scene {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        Scene { sounds, ..scene }
    }

    fn sound(start: f32, level: Level, like: Noise) -> Sound {
        let caption = Some("something".to_owned());
        Sound { caption, start, end: None, level, of: None, like: vec![like], file: None, how: None }
    }

    #[test]
    fn a_sound_that_goes_on_is_one_stretch_over_all_cuts() {
        let mut scene = letter(vec![sound(-1.0, Level::Bed, Noise::Fire)]);
        let mut clock = 0.0;
        for shot in &mut scene.shots {
            shot.from = clock;
            clock += shot.seconds;
        }
        let found = heard(&scene);
        assert_eq!(found.len(), 1);
        assert!(found[0].start == 0.0 && (found[0].end - clock).abs() < 0.01 && found[0].read < 4.0);
    }

    #[test]
    fn a_hit_can_be_read_longer_than_it_is_heard() {
        let found = heard(&letter(vec![sound(1.0, Level::Main, Noise::Snap)]));
        assert!(found[0].read - found[0].start >= 1.5 && found[0].end > found[0].start);
    }

    #[test]
    fn lines_stand_in_the_seconds_of_the_film() {
        let scene = letter(Vec::new());
        let whole: f32 = scene.shots.iter().map(|shot| shot.seconds).sum();
        let found = said(&scene);
        assert!(!found.is_empty() && found.iter().all(|one| one.start < one.end && one.end <= whole + 0.01));
    }
}
