//! What has to be settled before anybody pays: for pictures, and for the film that is made with them.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use underpaint_lint::{Finding, Severity, lint};
use underpaint_schema::Scene;

use crate::Fault;
use crate::beside::{judge, tell};
use crate::stretch::split;

/// The finished picture in the folder of a key frame.
const PAINTED: &str = "painted";
const KINDS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];
/// What the stranger said about it.
pub(crate) const ANSWERS: &str = "answers.md";

/// One folder that `frames` wrote.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Folder {
    /// The second of the film.
    pub time: f32,
    pub path: PathBuf,
    pub painted: Option<PathBuf>,
    /// Whether somebody who has not read the script has answered about this picture, and not about one before it.
    pub answered: bool,
}

/// What stands between this scene and any payment.
pub(crate) fn open(scene: &Scene) -> Vec<Finding> {
    let mut found = lint(scene);
    found.retain(|one| one.severity == Severity::Error || one.rule.before_paying());
    found
}

/// Refuses a scene from which pictures or films would be money lost.
pub(crate) fn pass(scene: &Scene, path: &str) -> Result<(), Fault> {
    let found = open(scene);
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
    Err(format!(
        "{path}: settle this before anybody pays for a picture or a film\n\n{}\n\nWhen it is meant so, give the shot \"allow\": \
         {{ \"{}\": \"why\" }}",
        told.join("\n\n"),
        found[0].rule.name()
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
        let painted = KINDS.iter().map(|kind| path.join(PAINTED).with_extension(kind)).find(|file| file.is_file());
        let when = |file: &Path| fs::metadata(file).and_then(|known| known.modified()).ok();
        let answers = when(&path.join(ANSWERS));
        let answered = painted.as_deref().and_then(when).is_some_and(|made| answers.is_some_and(|said| said >= made));
        all.push(Folder { time, path, painted, answered });
    }
    all.sort_by(|a, b| a.time.total_cmp(&b.time));
    Ok(all)
}

/// The finished frames that may go to the video model. Each is held against the scene as it is now. `accepted` are seconds of
/// frames that somebody takes as they are.
pub(crate) fn finished(
    scene: &Scene,
    path: &str,
    of: &str,
    accepted: &[f32],
    out: &mut impl io::Write,
) -> Result<Vec<(f32, String)>, Fault> {
    let (mut good, mut open) = (Vec::new(), 0_usize);
    // The folders carry the seconds of the whole film.
    let [first, last] = split(path).1.unwrap_or([0.0, f32::MAX]);
    for one in folders(Path::new(of))?.into_iter().filter(|one| (first..last).contains(&one.time)) {
        let (time, folder) = (one.time, one.path.display());
        let Some(picture) = one.painted else {
            writeln!(out, "{folder}: not painted. Save the picture there as painted.png, or take the folder away")?;
            open += 1;
            continue;
        };
        let picture = fs::canonicalize(picture)?.to_string_lossy().into_owned();
        let taken = accepted.iter().any(|other| (other - time).abs() < 0.006);
        let (judged, _) = judge(scene, time - first, &picture)?;
        if !judged.wrong.is_empty() {
            writeln!(out, "{folder}: {}", if taken { "taken as it is, with" } else { "not as planned" })?;
            tell(&judged, "  ", &mut Vec::new(), out)?;
        }
        if !one.answered && !taken {
            writeln!(
                out,
                "{folder}: nobody who does not know the script has looked at it. Run `underpaint match {path} {} {picture} \
                 {folder}`, give its questions.md to a fresh AI, and save what it says there as {ANSWERS}",
                time - first
            )?;
        }
        if taken || judged.wrong.is_empty() && one.answered {
            good.push((time - first, picture));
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

#[cfg(test)]
mod tests {
    use std::fs;

    use underpaint_schema::from_json;

    use super::{folders, pass};

    #[test]
    fn a_scene_whose_changes_are_only_words_is_refused() {
        let mut scene = from_json(&fs::read("../../../examples/letter.scene.json").unwrap()).unwrap();
        pass(&scene, "letter").unwrap();
        scene.look = Some("A tavern, then a ship".to_owned());
        assert!(pass(&scene, "letter").unwrap_err().to_string().contains("changes-in-words"));
        scene.shots[0].allow.insert("changes-in-words".to_owned(), "a dream".to_owned());
        pass(&scene, "letter").unwrap();
    }

    #[test]
    fn answers_about_an_older_picture_do_not_count() {
        let to = std::env::temp_dir().join(format!("underpaint-gate-{}", std::process::id()));
        fs::create_dir_all(to.join("5.80-runs")).unwrap();
        fs::create_dir_all(to.join("notes")).unwrap();
        let write = |name: &str| fs::write(to.join("5.80-runs").join(name), "x").unwrap();
        write("answers.md");
        std::thread::sleep(std::time::Duration::from_millis(20));
        write("painted.jpg");
        let one = folders(&to).unwrap();
        assert_eq!((one.len(), one[0].time, one[0].painted.is_some(), one[0].answered), (1, 5.8, true, false));
        std::thread::sleep(std::time::Duration::from_millis(20));
        write("answers.md");
        assert!(folders(&to).unwrap()[0].answered);
        fs::remove_dir_all(&to).unwrap();
    }
}
