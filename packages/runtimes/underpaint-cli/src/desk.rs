//! Everything that the desk shows of one scene: as an answer of `underpaint open`, or as a folder that needs no server.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use block_in_draw::Guide;
use block_in_language::Advice;
use block_in_lint::{Finding, Look, Severity, Shown, guided, look, shown};
use block_in_schema::Scene;
use rayon::prelude::*;
use serde::Serialize;
use underpaint_desk::{Desk, Portrait, desk, portrait, portrayed, tracks};

use crate::animatic::{save, track};
use crate::film::still_of;
use crate::movie::Movie;
use crate::{Fault, library, voice};

/// Pixels across a still that is written to a file. A page on the internet has to load all of them.
const WIDE: usize = 832;
/// The file with the large portraits of a scene, by their names.
const SHEETS: &str = "portraits.json";

/// What the page reads.
#[derive(Clone, Serialize)]
pub(crate) struct Sheet {
    /// The name of the file, "the-letter.ts".
    pub script: String,
    #[serde(flatten)]
    pub desk: Desk,
    pub findings: Vec<Finding>,
    /// Optional notes on the edit. Never counted as problems or approval requirements.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub advice: Vec<Advice>,
    /// The shape and the blur of everybody in the guide, shot by shot.
    pub shown: Vec<Shown>,
    /// How far light, materials, place and depth are decided.
    pub look: Look,
    pub prompt: String,
    /// One picture for each key frame, in the same order.
    pub stills: Vec<String>,
    /// The same pictures, small, for lists.
    pub thumbs: Vec<String>,
    pub takes: Vec<Film>,
    /// The pictures that go to the video model.
    pub pictures: Vec<Picture>,
    /// Everybody and everything alone, as the script describes them.
    pub portraits: Vec<Drawn>,
    /// The sounds and the voices of the whole scene in one file. Nothing stands here when the scene is silent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<String>,
    /// Why some lines have no voice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute: Option<String>,
}

#[derive(Clone, Serialize)]
pub(crate) struct Film {
    pub name: String,
    pub file: String,
}

#[derive(Clone, Serialize)]
pub(crate) struct Picture {
    /// A person, a shot, or `place`.
    pub of: String,
    pub file: String,
}

/// How the renderer draws somebody or something.
#[derive(Clone, Serialize)]
pub(crate) struct Drawn {
    /// A person or a prop.
    pub of: String,
    /// A small square for beside their name.
    pub face: String,
    /// Where all their sides are. In a folder that needs no server it is a file with those of the whole scene.
    pub sheet: String,
}

/// The scene with nothing beside it yet.
pub(crate) fn sheet(scene: &Scene, name: &str) -> Sheet {
    let (findings, stage) = crate::suggest::inspect(scene);
    let advice = if let Some(stage) = stage
        && !findings.iter().any(|finding| finding.severity == Severity::Error)
    {
        block_in_language::suggest_staged(&stage, None, false).advice
    } else {
        Vec::new()
    };
    let guide = guided(scene);
    Sheet {
        script: name.to_owned(),
        desk: desk(&guide),
        findings,
        advice,
        shown: shown(scene),
        look: look(scene),
        prompt: underpaint_pack::prompt(&guide, Guide::default()),
        stills: Vec::new(),
        thumbs: Vec::new(),
        takes: Vec::new(),
        pictures: Vec::new(),
        portraits: Vec::new(),
        sound: None,
        mute: None,
    }
}

/// Whether anything is heard in a scene.
pub(crate) fn sounds(scene: &Scene) -> bool {
    !scene.sounds.is_empty() || !voice::spoken(scene).is_empty()
}

/// Whose picture stands where, by its path in the scene.
pub(crate) fn images(scene: &Scene) -> Vec<(String, String)> {
    let cast = scene.cast.iter().map(|person| (person.id.clone(), person.image.clone()));
    let faces = scene.cast.iter().map(|person| (person.id.clone(), person.face.clone()));
    let place = [("place".to_owned(), scene.image.clone()), ("sky".to_owned(), scene.sky.clone())];
    let shots = scene.shots.iter().map(|shot| (shot.id.clone(), shot.image.clone()));
    // A thing that is called like a shot would lend that shot its picture.
    let props = scene.props.iter().filter(|prop| scene.shots.iter().all(|shot| shot.id != prop.id));
    let props = props.map(|prop| (prop.id.clone(), prop.image.clone()));
    cast.chain(faces)
        .chain(place)
        .chain(shots)
        .chain(props)
        .filter_map(|(of, image)| image.map(|image| (of, image)))
        .collect()
}

/// A movie: the scenes that a page shows, in their order.
#[derive(Clone, Serialize)]
pub(crate) struct Contents<'a> {
    pub title: String,
    pub scenes: Vec<String>,
    /// The one that it shows first.
    pub first: &'a str,
}

/// Writes the movie at `path`, a folder of scenes or one scene, to the folder `to`: the page can show it without a server.
///
/// Each scene gets a folder of its own. `takes` are the finished films of a single scene. Those of a folder of scenes are
/// found in its `takes`.
pub(crate) fn write(path: &str, to: &str, takes: &[&str], out: &mut impl io::Write) -> Result<(), Fault> {
    let movie = Movie::open(Path::new(path))?;
    if !takes.is_empty() && movie.scenes.len() != 1 {
        return Err("films can be named for one scene only. For a folder, put them in its takes/".into());
    }
    let page = Path::new(to);
    fs::create_dir_all(page)?;
    let scenes = movie.read()?;
    if let Err(error) = voice::read(&scenes.iter().collect::<Vec<_>>()) {
        writeln!(out, "the desk has no new voices: {error}")?;
    }
    let mut drawn = BTreeSet::new();
    for (scene, name) in scenes.iter().zip(&movie.scenes) {
        let found: Vec<PathBuf> = if takes.is_empty() {
            movie.shelf.takes(name).iter().map(|take| movie.shelf.root().join(take)).collect()
        } else {
            takes.iter().map(PathBuf::from).collect()
        };
        put(scene, name, movie.shelf.root(), &page.join(name), &found, &mut drawn, out)?;
    }
    fs::create_dir_all(page.join("library"))?;
    let mut kept = BTreeMap::new();
    let library = library::page(&movie, &scenes, |file| {
        let next = kept.len() + 1;
        let kind = Path::new(file).extension().and_then(OsStr::to_str).unwrap_or("png");
        let name = kept.entry(file.to_owned()).or_insert_with(|| format!("library/{next}.{kind}"));
        copy(&movie.shelf.root().join(file), &page.join(&*name))?;
        Ok(name.clone())
    })?;
    fs::write(page.join("library.json"), serde_json::to_vec(&library)?)?;
    fs::write(page.join("brief.md"), underpaint_desk::brief(&movie.title, &scenes))?;
    let first = movie.scenes.first().map_or("", String::as_str);
    let contents = Contents { title: movie.title.clone(), scenes: movie.scenes.clone(), first };
    fs::write(page.join("scenes.json"), serde_json::to_vec(&contents)?)?;
    Ok(())
}

/// Everything about one scene.
fn put(
    scene: &Scene,
    name: &str,
    beside: &Path,
    to: &Path,
    takes: &[PathBuf],
    drawn: &mut BTreeSet<String>,
    out: &mut impl io::Write,
) -> Result<(), Fault> {
    let mut sheet = sheet(scene, name);
    fs::create_dir_all(to)?;
    for (index, take) in takes.iter().enumerate() {
        let file = format!("take-{}.mp4", index + 1);
        copy(take, &to.join(&file))?;
        sheet.takes.push(Film { name: format!("Take {}", index + 1), file });
    }
    // Somebody can have two: all of them, and their face.
    for (index, (of, image)) in images(scene).into_iter().enumerate() {
        let kind = Path::new(&image).extension().and_then(OsStr::to_str).unwrap_or("png");
        let file = format!("picture-{}-{of}.{kind}", index + 1);
        copy(&beside.join(&image), &to.join(&file))?;
        sheet.pictures.push(Picture { of, file });
    }
    portray(scene, &mut sheet, to, drawn)?;
    if sounds(scene) {
        sheet.sound = Some(save(&track(scene, beside), to)?);
    }
    // Last, because it takes the longest: a wrong file name is found before it.
    sheet.stills = (1..=sheet.desk.keys.len()).map(|key| format!("key-{key}.png")).collect();
    sheet.thumbs.clone_from(&sheet.stills);
    let files: Vec<PathBuf> = sheet.stills.iter().map(|file| to.join(file)).collect();
    sheet.desk.keys.par_iter().zip(files).try_for_each(|(key, file)| {
        fs::write(file, still_of(scene, key.film, WIDE, None)?)?;
        Ok::<(), Fault>(())
    })?;
    fs::write(to.join("desk.json"), serde_json::to_vec(&sheet)?)?;
    fs::write(to.join("tracks.json"), serde_json::to_vec(&tracks(&guided(scene)))?)?;
    let (shots, keys) = (scene.shots.len(), sheet.desk.keys.len());
    writeln!(out, "{}: {shots} shots, {keys} key frames, {} takes", to.display(), takes.len())?;
    Ok(())
}

/// The portraits of whoever does not have the same one in an earlier scene. Hundreds of small files would each take a
/// request, so the small ones stand in the sheet itself and the large ones in one file.
fn portray(scene: &Scene, sheet: &mut Sheet, to: &Path, drawn: &mut BTreeSet<String>) -> Result<(), Fault> {
    let picture = |of: &str, what: Portrait| -> Result<(String, String), Fault> {
        let drawn = portrait(scene, of, what).ok_or("nobody has this name")?;
        Ok((of.to_owned(), format!("data:image/png;base64,{}", base64(&drawn.png()?))))
    };
    let faces = portrayed(scene).into_par_iter().map(|of| picture(&of, Portrait::Face));
    let mut faces = faces.collect::<Result<Vec<_>, Fault>>()?;
    // Whoever looks the same from in front looks the same.
    faces.retain(|(of, face)| drawn.insert(format!("{of} {face}")));
    let sheets = faces.par_iter().map(|(of, _)| picture(of, Portrait::Sheet));
    let sheets = sheets.collect::<Result<BTreeMap<_, _>, Fault>>()?;
    fs::write(to.join(SHEETS), serde_json::to_vec(&sheets)?)?;
    let faces = faces.into_iter().map(|(of, face)| Drawn { of, face, sheet: SHEETS.to_owned() });
    sheet.portraits = faces.collect();
    Ok(())
}

/// Bytes as letters, for a picture in a text.
fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let part = |at: usize| u32::from(three.get(at).copied().unwrap_or(0));
        let all = (part(0) << 16) | (part(1) << 8) | part(2);
        for place in 0..4 {
            let letter = LETTERS[((all >> (18 - 6 * place)) & 63) as usize];
            text.push(if place > three.len() { '=' } else { char::from(letter) });
        }
    }
    text
}

fn copy(from: &Path, to: &Path) -> Result<(), Fault> {
    fs::copy(from, to).map_err(|error| format!("{}: {error}", from.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::base64;

    #[test]
    fn optional_advice_is_separate_from_findings_and_private_to_the_desk() {
        let mut scene = block_in_schema::from_json(
            br#"{
            "version":1,"id":"move","fps":24,"props":[{"id":"post","at":[0,0],"size":[1,1,2]}],
            "shots":[{"id":"first","from":0,"seconds":2,"of":"post","size":"wide","lens":36},
            {"id":"second","from":2,"seconds":2,"of":"post","size":"full","lens":36}],
            "filmLanguage":{"beats":[{"id":"pause","from":1,"until":3,"subject":"post","rhythm":"hold"}]}
        }"#,
        )
        .unwrap();
        let report = super::sheet(&scene, "scene.json");
        assert_eq!(report.advice[0].code, "hold-interrupted");
        let mut invalid = scene.clone();
        invalid.film_language.as_mut().unwrap().beats[0].until = 0.0;
        let failed = super::sheet(&invalid, "scene.json");
        assert!(failed.advice.is_empty());
        assert!(failed.findings.iter().any(|finding| finding.rule == block_in_lint::Rule::InvalidBeat));
        scene.film_language = None;
        let original = super::sheet(&scene, "scene.json");
        assert!(original.advice.is_empty());
        assert_eq!(report.prompt, original.prompt);
        assert_eq!(report.findings, original.findings);
    }

    #[test]
    fn bytes_become_letters() {
        for (bytes, text) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(bytes.as_bytes()), text);
        }
    }
}
