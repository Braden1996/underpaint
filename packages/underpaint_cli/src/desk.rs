//! Everything that the desk shows of one scene: as an answer of `underpaint open`, or as a folder that needs no server.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use serde::Serialize;
use underpaint_desk::{Desk, desk};
use underpaint_draw::Guide;
use underpaint_lint::{Finding, lint};
use underpaint_schema::Scene;

use crate::Fault;
use crate::film::still;

/// What the page reads.
#[derive(Serialize)]
pub(crate) struct Sheet<'a> {
    /// The name of the file, "the-letter.ts".
    pub script: String,
    #[serde(flatten)]
    pub desk: Desk<'a>,
    pub findings: Vec<Finding>,
    pub prompt: String,
    /// One picture for each key frame, in the same order.
    pub stills: Vec<String>,
    pub takes: Vec<Film>,
    /// The pictures that go to the video model.
    pub pictures: Vec<Picture>,
}

#[derive(Serialize)]
pub(crate) struct Film {
    pub name: String,
    pub file: String,
}

#[derive(Serialize)]
pub(crate) struct Picture {
    /// A person, a shot, or `place`.
    pub of: String,
    pub file: String,
}

/// The scene with nothing beside it yet.
pub(crate) fn sheet<'a>(scene: &'a Scene, path: &str) -> Sheet<'a> {
    let script = Path::new(path).file_name().and_then(OsStr::to_str).unwrap_or(path).to_owned();
    Sheet {
        script,
        desk: desk(scene),
        findings: lint(scene),
        prompt: underpaint_pack::prompt(scene, Guide::default()),
        stills: Vec::new(),
        takes: Vec::new(),
        pictures: Vec::new(),
    }
}

/// Whose picture stands where, by its path in the scene.
pub(crate) fn images(scene: &Scene) -> Vec<(String, String)> {
    let cast = scene.cast.iter().map(|person| (person.id.clone(), person.image.clone()));
    let place = [("place".to_owned(), scene.image.clone())];
    let shots = scene.shots.iter().map(|shot| (shot.id.clone(), shot.image.clone()));
    cast.chain(place).chain(shots).filter_map(|(of, image)| image.map(|image| (of, image))).collect()
}

/// The scenes that a page can choose from.
#[derive(Serialize)]
pub(crate) struct Contents<'a> {
    pub scenes: Vec<String>,
    /// The one that it shows first.
    pub first: &'a str,
}

/// Every scene that has been written to this folder.
fn written(page: &Path) -> io::Result<Vec<String>> {
    let mut scenes = Vec::new();
    for entry in fs::read_dir(page)? {
        let entry = entry?;
        if entry.path().join("desk.json").is_file() {
            scenes.extend(entry.file_name().into_string());
        }
    }
    scenes.sort();
    Ok(scenes)
}

/// Writes everything about the scene at `path` to its own folder in `to`. `takes` are finished films.
///
/// More scenes can go to the same folder, one after the other. The page then shows the last one first.
pub(crate) fn write(
    scene: &Scene,
    path: &str,
    to: &str,
    takes: &[&str],
    out: &mut impl io::Write,
) -> Result<(), Fault> {
    let mut sheet = sheet(scene, path);
    let page = Path::new(to);
    let to = &page.join(&sheet.script);
    fs::create_dir_all(to)?;
    for (index, take) in takes.iter().enumerate() {
        let file = format!("take-{}.mp4", index + 1);
        copy(Path::new(take), &to.join(&file))?;
        sheet.takes.push(Film { name: format!("Take {}", index + 1), file });
    }
    let beside = Path::new(path).parent().unwrap_or_else(|| Path::new(""));
    for (of, image) in images(scene) {
        let kind = Path::new(&image).extension().and_then(OsStr::to_str).unwrap_or("png");
        let file = format!("picture-{of}.{kind}");
        copy(&beside.join(&image), &to.join(&file))?;
        sheet.pictures.push(Picture { of, file });
    }
    // Last, because it takes the longest: a wrong file name is found before it.
    sheet.stills = (1..=sheet.desk.keys.len()).map(|key| format!("key-{key}.png")).collect();
    let files: Vec<PathBuf> = sheet.stills.iter().map(|file| to.join(file)).collect();
    sheet.desk.keys.par_iter().zip(files).try_for_each(|(key, file)| {
        fs::write(file, still(scene, key.film)?)?;
        Ok::<(), Fault>(())
    })?;
    fs::write(to.join("desk.json"), serde_json::to_vec(&sheet)?)?;
    let contents = Contents { scenes: written(page)?, first: &sheet.script };
    fs::write(page.join("scenes.json"), serde_json::to_vec(&contents)?)?;
    let (shots, keys) = (scene.shots.len(), sheet.desk.keys.len());
    writeln!(out, "{}: {shots} shots, {keys} key frames, {} takes", to.display(), takes.len())?;
    Ok(())
}

fn copy(from: &Path, to: &Path) -> Result<(), Fault> {
    fs::copy(from, to).map_err(|error| format!("{}: {error}", from.display()))?;
    Ok(())
}
