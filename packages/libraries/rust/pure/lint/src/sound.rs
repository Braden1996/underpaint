//! What is heard: every sound has a source, a second that a shot shows, and a caption that can be read.

use underpaint_schema::{Scene, Sound};

use crate::{Finding, Rule, Severity};

/// Letters of a caption that stand beside another one under the picture.
const LONGEST: usize = 48;

pub(crate) fn check(scene: &Scene) -> Vec<Finding> {
    scene.sounds.iter().flat_map(|sound| [unheard(scene, sound), long(sound)]).flatten().collect()
}

fn unheard(scene: &Scene, sound: &Sound) -> Option<Finding> {
    let name = sound.caption.as_deref().unwrap_or("the sound");
    if sound.like.is_empty() && sound.file.is_none() {
        let message = format!("nothing says what \"{name}\" sounds like, so only its caption is there");
        let fix = "add `like`, a list of made sounds, or a `file`";
        return Some(finding(Rule::NeverHeard, sound, message, fix.to_owned()));
    }
    let end = sound.end.unwrap_or(f32::INFINITY);
    if end <= sound.start {
        let message = format!("\"{name}\" ends at {end:.1} s, before it starts");
        return Some(finding(Rule::NeverHeard, sound, message, "put `end` after `start`, or leave it out".to_owned()));
    }
    let shown = scene.shots.iter().any(|shot| shot.from < end && sound.start < shot.from + shot.seconds);
    (!shown && !scene.shots.is_empty()).then(|| {
        let message = format!("no shot films the seconds of \"{name}\"");
        finding(Rule::NeverHeard, sound, message, "move it to a second that a shot shows, or remove it".to_owned())
    })
}

fn long(sound: &Sound) -> Option<Finding> {
    let caption = sound.caption.as_ref()?;
    let letters = caption.chars().count();
    (letters > LONGEST).then(|| {
        let message = format!("the caption \"{caption}\" has {letters} letters, and at most {LONGEST} can be read");
        let fix = "say what is heard in a few words, and put the rest into `how`";
        finding(Rule::LongCaption, sound, message, fix.to_owned())
    })
}

fn finding(rule: Rule, sound: &Sound, message: String, fix: String) -> Finding {
    let who = sound.caption.clone().unwrap_or_else(|| "sound".to_owned());
    Finding { rule, severity: Severity::Warning, who, at: sound.start, measured: None, limit: None, message, fix }
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Level, Noise, Scene, Sound, from_json};

    use super::check;
    use crate::{Rule, lint};

    fn rules(change: impl Fn(&mut Sound)) -> Vec<Rule> {
        let mut scene: Scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let mut sound = Sound {
            caption: Some("a door slams".to_owned()),
            start: 1.0,
            end: None,
            level: Level::Main,
            of: None,
            like: vec![Noise::Knock],
            file: None,
            how: None,
        };
        change(&mut sound);
        scene.sounds = vec![sound];
        let found: Vec<Rule> = check(&scene).into_iter().map(|finding| finding.rule).collect();
        assert!(lint(&scene).len() >= found.len());
        found
    }

    #[test]
    fn a_sound_needs_a_source_a_shot_and_a_short_caption() {
        assert_eq!(rules(|_| {}), []);
        assert_eq!(rules(|sound| sound.like.clear()), [Rule::NeverHeard]);
        assert_eq!(rules(|sound| sound.start = 500.0), [Rule::NeverHeard]);
        assert_eq!(rules(|sound| sound.end = Some(0.5)), [Rule::NeverHeard]);
        assert_eq!(rules(|sound| sound.caption = Some("a long story ".repeat(5))), [Rule::LongCaption]);
    }

    #[test]
    fn a_sound_comes_from_somebody_who_is_there() {
        let mut scene: Scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        let like = vec![Noise::Knock];
        let of = Some("nobody".to_owned());
        scene.sounds =
            vec![Sound { caption: None, start: 1.0, end: None, level: Level::Main, of, like, file: None, how: None }];
        assert_eq!(lint(&scene).first().map(|finding| finding.rule), Some(Rule::UnknownName));
    }
}
