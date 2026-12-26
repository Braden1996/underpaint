//! A take, looked at closely: four frames of each second, and what stands on both sides of every cut. A few stills make a take
//! look better than it is. Whoever floats, does so between them.

use std::fs;
use std::path::Path;

use block_in_draw::{Beside, Board, FRAME, Picture, compare};
use block_in_motion::Stage;
use block_in_schema::Scene;

use crate::Fault;
use crate::film::aspect;
use crate::review::watch;

/// Seconds between two frames, and how many of them stand on one sheet. More would be too small to see a hand.
const STEP: f32 = 0.25;
const SHEET: usize = 12;
/// Seconds beside a cut. A cut may come a frame late.
const BESIDE: f32 = 0.1;

/// The sheets that were written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Sheets {
    pub every: Vec<String>,
    pub cuts: Option<String>,
}

/// Writes `every-1.png` and so on, and `cuts.png` with the last frame before each cut on the left and the first after it on the
/// right. `cuts` are the seconds at which the take was really cut.
pub(crate) fn sheets(scene: &Scene, video: &str, cuts: &[f32], to: &Path) -> Result<Sheets, Fault> {
    // Those of a longer take that stood here before would be looked at as if they were of this one.
    for old in crate::gate::files(to)? {
        let name = old.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        if old.extension().is_some_and(|kind| kind == "png") && (name == "cuts" || name.starts_with("every-")) {
            fs::remove_file(old)?;
        }
    }
    let frame = 1.0 / f32::from(scene.fps.max(1));
    let sides: Vec<f32> = cuts.iter().flat_map(|cut| [(cut - BESIDE).max(0.0), cut + BESIDE]).collect();
    let (mut every, mut pairs) = (Vec::new(), Vec::new());
    let (mut now, mut next) = (0.0, 0.0);
    let [width, height] = watch(scene, video, |rgb| {
        if now + frame / 2.0 >= next {
            every.push((now, rgb.to_vec()));
            next += STEP;
        }
        if sides.get(pairs.len()).is_some_and(|side| now + frame > *side) {
            pairs.push((now, rgb.to_vec()));
        }
        now += frame;
    })?;
    let stage = Stage::new(scene);
    let shown = |(film, rgb): (f32, Vec<u8>)| Beside {
        shot: 0,
        time: film,
        label: String::new(),
        made: Picture { width, height, rgb },
        marks: Vec::new(),
    };
    let every: Vec<Beside> = every.into_iter().map(shown).collect();
    let pairs: Vec<Beside> = pairs.into_iter().map(shown).collect();
    let mut names = Vec::new();
    for (index, some) in every.chunks(SHEET).enumerate() {
        let name = format!("every-{}.png", index + 1);
        let board = Board { columns: 3, width: FRAME, bare: true };
        fs::write(to.join(&name), compare(&stage, aspect(scene), board, some)?.png()?)?;
        names.push(name);
    }
    if pairs.len() < 2 {
        return Ok(Sheets { every: names, cuts: None });
    }
    let board = Board { columns: 2, width: FRAME, bare: true };
    fs::write(to.join("cuts.png"), compare(&stage, aspect(scene), board, &pairs)?.png()?)?;
    Ok(Sheets { every: names, cuts: Some("cuts.png".to_owned()) })
}

/// What a stranger said at the end: `None` when they have not judged it.
pub(crate) fn verdict(answers: &str) -> Option<bool> {
    let line = answers.lines().rev().find_map(|line| {
        let line = line.trim_matches(|letter: char| !letter.is_alphanumeric()).to_lowercase();
        line.strip_prefix("verdict").map(|rest| rest.trim_matches(|letter: char| !letter.is_alphanumeric()).to_owned())
    })?;
    match line.as_str() {
        said if said.starts_with("not usable") => Some(false),
        said if said.starts_with("usable") => Some(true),
        _ => None,
    }
}

/// The verdict in a file of answers.
pub(crate) fn judged(file: &Path) -> Option<bool> {
    verdict(&fs::read_to_string(file).ok()?)
}

#[cfg(test)]
mod tests {
    use super::verdict;

    #[test]
    fn the_last_verdict_counts_and_no_verdict_is_none() {
        assert_eq!(verdict("1. two people\n\nVERDICT: usable"), Some(true));
        assert_eq!(verdict("**Verdict: not usable**, the left one floats"), Some(false));
        assert_eq!(verdict("Verdict: usable\nI looked again.\nVerdict: not usable"), Some(false));
        assert_eq!(verdict("Verdict: perhaps"), None);
        assert_eq!(verdict("It looks great"), None);
    }
}
