//! What has to be settled before anybody pays: for pictures, and for the film that is made with them.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use block_in_lint::{Finding, Rule, Severity, unlit, unpictured};
use block_in_schema::Scene;

use crate::Fault;
use crate::closely::judged;
use crate::measured;
use crate::print::when;
use crate::stretch::split;

/// The finished picture in the folder of a key frame.
const PAINTED: &str = "painted";
const KINDS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];
/// What the stranger said about it.
pub(crate) const ANSWERS: &str = "answers.md";
/// What a person said who takes a picture as it is.
pub(crate) const ACCEPTED: &str = "accepted.md";
/// The folder of the key frames in the one for a scene.
pub(crate) const FRAMES: &str = "frames";

/// One folder that `frames` wrote.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Folder {
    /// The second of the film.
    pub time: f32,
    pub path: PathBuf,
    pub painted: Option<PathBuf>,
    /// Whether somebody who has not read the script has answered about this picture, and not about one before it.
    pub answered: bool,
    /// Whether they said that it is not usable.
    pub refused: bool,
    /// Whether a person takes this picture as it is.
    pub accepted: bool,
}

/// The finished picture in the folder of a key frame.
pub(crate) fn painted(of: &Path) -> Option<PathBuf> {
    KINDS.iter().map(|kind| of.join(PAINTED).with_extension(kind)).find(|file| file.is_file())
}

/// What stands between this scene and any payment.
pub(crate) fn open(scene: &Scene) -> Vec<Finding> {
    let mut found = crate::suggest::checked(scene);
    found
        .retain(|one| one.severity == Severity::Error || one.severity == Severity::Warning && one.rule.before_paying());
    found.extend(unlit(scene));
    found
}

/// Refuses a scene from which pictures or films would be money lost.
pub(crate) fn pass(scene: &Scene, path: &str) -> Result<(), Fault> {
    // A stretch of a film is held to the reasons of all of it.
    let mut found = match split(path) {
        (file, Some(_)) => open(&crate::read(file)?),
        _ => Vec::new(),
    };
    found.retain(|one| one.rule == Rule::AllowedForAll);
    let whole = found.len();
    found.extend(open(scene).into_iter().filter(|one| whole == 0 || one.rule != Rule::AllowedForAll));
    let errors = found.iter().filter(|one| one.severity == Severity::Error).count();
    if errors > 0 {
        return Err(format!("{path}: {errors} errors. Run `underpaint check` first").into());
    }
    if found.is_empty() {
        return Ok(());
    }
    let told = found.iter().map(|one| {
        format!("{:<17}{} at {:.1} s: {}\n  fix: {}", one.rule.name(), one.who, one.at, one.message, one.fix)
    });
    let told: Vec<String> = told.collect();
    let Some(first) = found.iter().find(|one| one.rule != Rule::AllowedForAll) else {
        return Err(format!(
            "{path}: settle this before anybody pays for a picture or a film\n\n{}",
            told.join("\n\n")
        )
        .into());
    };
    Err(format!(
        "{path}: settle this before anybody pays for a picture or a film\n\n{}\n\nWhen it is meant so, give this one shot \"allow\": \
         {{ \"{}\": \"why\" }}",
        told.join("\n\n"),
        first.rule.name()
    )
    .into())
}

/// Refuses a film for which no key frame goes along, and whose place no picture shows either.
pub(crate) fn pictured(scene: &Scene, path: &str) -> Result<(), Fault> {
    let bare = unpictured(scene);
    if bare.is_empty() {
        return Ok(());
    }
    let name = Rule::NoPicture.name();
    Err(format!(
        "{path}: no picture shows the place in {}, and no key frame goes along, so the model invents another one in every take. \
         Make one from `underpaint plates` and give the scene that \"image\", or send key frames with --frames <folder>.\n\nWhen it \
         is meant so, give each of these shots \"allow\": {{ \"{name}\": \"why\" }}",
        bare.join(", ")
    )
    .into())
}

/// Everything in a folder.
pub(crate) fn files(of: &Path) -> Result<Vec<PathBuf>, Fault> {
    let all: io::Result<Vec<PathBuf>> = fs::read_dir(of)?.map(|entry| Ok(entry?.path())).collect();
    Ok(all?)
}

/// The key frames in a folder that `frames` wrote, in the order of the film.
pub(crate) fn folders(of: &Path) -> Result<Vec<Folder>, Fault> {
    let mut all = Vec::new();
    for entry in fs::read_dir(of).map_err(|error| format!("{}: {error}", of.display()))? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let Some(time) = name.split_once('-').and_then(|(time, _)| time.parse().ok()) else { continue };
        let painted = painted(&path);
        let about = |name: &str| painted.as_deref().is_some_and(|made| when(&path.join(name)) >= when(made));
        // Answers without a verdict are not finished.
        let verdict = about(ANSWERS).then(|| judged(&path.join(ANSWERS))).flatten();
        let accepted = about(ACCEPTED);
        all.push(Folder {
            time,
            path,
            painted,
            answered: verdict.is_some(),
            refused: verdict == Some(false),
            accepted,
        });
    }
    all.sort_by(|a, b| a.time.total_cmp(&b.time));
    Ok(all)
}

/// The finished frames of a stretch that may go to the video model. Each is held against the scene as it is now. `whole` is the
/// scene that the stretch is a part of, and `accepted` are seconds of frames that somebody takes as they are.
pub(crate) fn finished(
    whole: &Scene,
    path: &str,
    of: &str,
    accepted: &[f32],
    out: &mut impl io::Write,
) -> Result<Vec<(f32, String)>, Fault> {
    let (mut good, mut open) = (Vec::new(), 0_usize);
    let stretch = split(path).1.unwrap_or([0.0, f32::MAX]);
    let mut there = folders(Path::new(of))?;
    there.retain(|one| belongs(one.time, stretch, whole));
    for one in &mut there {
        one.accepted |= accepted.iter().any(|other| (other - one.time).abs() < 0.006);
    }
    measured::measure(whole, &there, out)?;
    for one in there {
        let folder = one.path.display();
        let Some(picture) = &one.painted else {
            writeln!(out, "{folder}: not painted. Save the picture there as painted.png, or take the folder away")?;
            open += 1;
            continue;
        };
        if !one.answered && !one.accepted {
            writeln!(
                out,
                "{folder}: nobody who does not know the script has looked at it. Give its things.png and questions.md to a fresh \
                 AI, and save what it says there as {ANSWERS}, with its verdict on the last line"
            )?;
        }
        if one.accepted || one.answered && measured::wrong(&one)?.is_empty() {
            // The folders carry the seconds of the whole film.
            good.push((one.time - stretch[0], fs::canonicalize(picture)?.to_string_lossy().into_owned()));
        } else {
            open += 1;
        }
    }
    if open > 0 {
        return Err(format!(
            "{open} key frames are not ready, and the film would leap to each of them. Paint them again, or take one as it is \
             with --accept <second>,..."
        )
        .into());
    }
    Ok(good)
}

/// Whether a frame goes with a take. The frame at the end of a take goes with it too, because the next one begins there, unless a
/// cut lies between them.
pub(crate) fn belongs(time: f32, [from, to]: [f32; 2], scene: &Scene) -> bool {
    let near = |one: f32, other: f32| (one - other).abs() < 0.02;
    let goes_on = || !underpaint_pack::shared(scene, &[[0.0, to], [to, to]]).is_empty();
    time > from - 0.02 && (time < to - 0.02 || near(time, to) && goes_on())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use block_in_schema::from_json;

    use super::{folders, pass, pictured};

    #[test]
    fn a_scene_whose_changes_are_only_words_is_refused() {
        let mut scene = from_json(&fs::read("../../../examples/letter.scene.json").unwrap()).unwrap();
        pass(&scene, "letter").unwrap();
        scene.look = Some("A tavern, then a ship".to_owned());
        assert!(pass(&scene, "letter").unwrap_err().to_string().contains("changes-in-words"));
        scene.shots[0].allow.insert("changes-in-words".to_owned(), "a dream".to_owned());
        pass(&scene, "letter").unwrap();
        // Without a light every shot would be lit in another way.
        scene.look = Some("A tavern".to_owned());
        scene.props.iter_mut().for_each(|prop| prop.glow = None);
        assert!(pass(&scene, "letter").unwrap_err().to_string().contains("no-light"));
    }

    #[test]
    fn a_film_of_a_place_that_nobody_has_seen_is_refused() {
        let mut scene = from_json(&fs::read("../../../examples/letter.scene.json").unwrap()).unwrap();
        assert!(pictured(&scene, "letter").unwrap_err().to_string().contains("no-picture"));
        scene.shots.iter_mut().for_each(|shot| {
            shot.allow.insert("no-picture".to_owned(), format!("{} is a trial", shot.id));
        });
        pictured(&scene, "letter").unwrap();
        scene.shots.iter_mut().for_each(|shot| shot.allow.clear());
        scene.image = Some("tavern.jpg".to_owned());
        pictured(&scene, "letter").unwrap();
    }

    #[test]
    fn answers_about_an_older_picture_do_not_count() {
        let to = std::env::temp_dir().join(format!("underpaint-gate-{}", std::process::id()));
        fs::create_dir_all(to.join("5.80-runs")).unwrap();
        fs::create_dir_all(to.join("notes")).unwrap();
        let write = |name: &str| fs::write(to.join("5.80-runs").join(name), "VERDICT: usable").unwrap();
        write("answers.md");
        std::thread::sleep(std::time::Duration::from_millis(20));
        write("painted.jpg");
        let one = folders(&to).unwrap();
        assert_eq!((one.len(), one[0].time, one[0].painted.is_some(), one[0].answered), (1, 5.8, true, false));
        std::thread::sleep(std::time::Duration::from_millis(20));
        write("answers.md");
        assert!(folders(&to).unwrap()[0].answered);
        // An answer that ends without a verdict is none, and a bad one holds the picture back.
        fs::write(to.join("5.80-runs/answers.md"), "Two people run.").unwrap();
        assert!(!folders(&to).unwrap()[0].answered);
        fs::write(to.join("5.80-runs/answers.md"), "She floats.\nVERDICT: not usable").unwrap();
        let one = folders(&to).unwrap().remove(0);
        assert!(one.answered && one.refused);
        fs::remove_dir_all(&to).unwrap();
    }
}
