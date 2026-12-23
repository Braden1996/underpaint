//! A folder that a person can look at: the scene, its key frames, and the finished films beside it.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;

use rayon::prelude::*;
use serde::Serialize;
use underpaint_desk::{Desk, desk};
use underpaint_draw::Guide;
use underpaint_schema::Scene;

use crate::Fault;
use crate::film::{For, film, still};

/// What `desk.json` holds.
#[derive(Serialize)]
struct Folder<'a> {
    #[serde(flatten)]
    desk: Desk<'a>,
    prompt: String,
    /// One picture for each key frame, in the same order.
    stills: Vec<String>,
    films: Vec<Film>,
    /// The pictures that go to the video model, by the path in the scene.
    pictures: Vec<Picture>,
}

#[derive(Serialize)]
struct Film {
    name: String,
    file: String,
}

#[derive(Serialize)]
struct Picture {
    of: String,
    file: String,
}

/// Writes everything about the scene at `path` to the folder `to`. `takes` are finished films.
pub(crate) fn write(
    scene: &Scene,
    path: &str,
    to: &str,
    takes: &[&str],
    out: &mut impl io::Write,
) -> Result<(), Fault> {
    let desk = desk(scene);
    let to = Path::new(to);
    fs::create_dir_all(to)?;
    let name = |file: &str| to.join(file).to_str().map(str::to_owned).ok_or("the name of the folder is not Unicode");
    let stills: Vec<String> = (1..=desk.keys.len()).map(|key| format!("key-{key}.png")).collect();
    let mut films = vec![
        Film { name: "Grey film".to_owned(), file: "rich.mp4".to_owned() },
        Film { name: "Guide".to_owned(), file: "guide.mp4".to_owned() },
    ];
    for (index, take) in takes.iter().enumerate() {
        let file = format!("take-{}.mp4", index + 1);
        copy(Path::new(take), &to.join(&file))?;
        films.push(Film { name: format!("Take {}", index + 1), file });
    }
    let beside = Path::new(path).parent().unwrap_or_else(|| Path::new(""));
    let cast = scene.cast.iter().map(|person| (&person.id, &person.image));
    let shots = scene.shots.iter().map(|shot| (&shot.id, &shot.image));
    let place = "place".to_owned();
    let mut pictures = Vec::new();
    for (of, image) in cast.chain([(&place, &scene.image)]).chain(shots) {
        let Some(image) = image else { continue };
        let kind = Path::new(image).extension().and_then(OsStr::to_str).unwrap_or("png");
        let file = format!("picture-{of}.{kind}");
        copy(&beside.join(image), &to.join(&file))?;
        pictures.push(Picture { of: of.clone(), file });
    }
    // Last, because it takes the longest: a wrong file name is found before it.
    desk.keys.par_iter().zip(&stills).try_for_each(|(key, file)| still(scene, key.film, &name(file)?))?;
    film(scene, &name("rich.mp4")?, For::Eyes)?;
    film(scene, &name("guide.mp4")?, For::Model(Guide::default()))?;
    let keys = desk.keys.len();
    let prompt = underpaint_pack::prompt(scene, Guide::default());
    fs::write(to.join("desk.json"), serde_json::to_vec(&Folder { desk, prompt, stills, films, pictures })?)?;
    writeln!(out, "{}: {} shots, {keys} key frames, {} takes", to.display(), scene.shots.len(), takes.len())?;
    Ok(())
}

fn copy(from: &Path, to: &Path) -> Result<(), Fault> {
    fs::copy(from, to).map_err(|error| format!("{}: {error}", from.display()))?;
    Ok(())
}
