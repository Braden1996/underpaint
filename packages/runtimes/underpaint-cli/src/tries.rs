//! Every paid try, with its price and what a person said about it: `tries.json` beside the scenes. Whoever comes next, a
//! person or an AI that starts from nothing, reads there what has been paid for already.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use block_in_lint::shown;
use block_in_schema::Scene;
use serde::{Deserialize, Serialize};

use crate::Fault;
use crate::next::folder;
use crate::print::{fingerprint, relative};
use crate::stretch::split;

const BOOK: &str = "tries.json";
/// Things that were said before are repeated so many times, the newest first.
const LAST: usize = 3;

/// One picture or film that was paid for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Try {
    /// The file of the scene, with the seconds of a stretch.
    pub scene: String,
    /// The number of the plan that it was made from.
    pub plan: String,
    /// The picture or the film, from the folder of the scene.
    pub file: String,
    pub good: bool,
    /// What a person said, in their words.
    pub said: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credits: Option<f32>,
    /// What caused it, once somebody knows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// What stood for everybody in the guide, shot by shot: "runs: woman box, wolf blob 0.4".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guide: Vec<String>,
}

/// What `record` is told besides the words.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Options {
    model: Option<String>,
    credits: Option<f32>,
    cause: Option<String>,
}

impl Options {
    /// From the words at the end: `--model seedance_2_6 --credits 119 --cause "..."`.
    pub(crate) fn read(words: &[&str]) -> Result<Self, Fault> {
        let mut options = Self::default();
        for pair in words.chunks(2) {
            match pair {
                ["--model", name] => options.model = Some((*name).to_owned()),
                ["--credits", much] => {
                    let much = much.parse().ok().filter(|much: &f32| much.is_finite() && *much >= 0.0);
                    options.credits = Some(much.ok_or("--credits is the price as a number")?);
                }
                ["--cause", why] => options.cause = Some((*why).to_owned()),
                _ => {
                    return Err(format!("I do not know \"{}\": --model, --credits or --cause", pair.join(" ")).into());
                }
            }
        }
        Ok(options)
    }
}

/// Everything that was tried in the folder of a scene, the oldest first.
pub(crate) fn all(of: &Path) -> Result<Vec<Try>, Fault> {
    let book = of.join(BOOK);
    if !book.is_file() {
        return Ok(Vec::new());
    }
    serde_json::from_slice(&fs::read(&book)?).map_err(|error| format!("{}: {error}", book.display()).into())
}

/// A file, from the folder of its scene.
fn beside(file: &Path, folder: &Path) -> String {
    let whole = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let (file, folder) = (whole(file), whole(folder));
    relative(&file, &folder)
}

/// The shape of everybody in every shot, and the blur that somebody chose.
fn levels(scene: &Scene) -> Vec<String> {
    let all = shown(scene);
    let shots = scene.shots.iter().map(|shot| {
        let here = all.iter().filter(|one| one.shot == shot.id).map(|one| {
            let blur = if one.blur_by_hand { format!(" {}", one.blur) } else { String::new() };
            format!("{} {}{blur}", one.who, format!("{:?}", one.shape).to_lowercase())
        });
        (&shot.id, here.collect::<Vec<_>>())
    });
    shots.filter(|(_, here)| !here.is_empty()).map(|(shot, here)| format!("{shot}: {}", here.join(", "))).collect()
}

fn called(path: &str) -> String {
    Path::new(path).file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Writes down one try. The same file again takes the place of what was said about it before.
pub(crate) fn record(
    scene: &Scene,
    path: &str,
    (file, good, said): (&str, bool, &str),
    how: Options,
    out: &mut impl io::Write,
) -> Result<(), Fault> {
    if !Path::new(file).is_file() {
        return Err(format!("{file} is not there").into());
    }
    if said.trim().is_empty() {
        return Err("write down what the person said, in their words".into());
    }
    let to = folder(path);
    let mut book = all(&to)?;
    let (file, name) = (beside(Path::new(file), &to), called(path));
    let before = book.iter().position(|one| Path::new(&one.file) == Path::new(&file)).map(|index| book.remove(index));
    let before = before.as_ref();
    let one = Try {
        // A film that was judged before was made from the plan of then.
        plan: before.map_or_else(|| fingerprint(scene), |before| Ok(before.plan.clone()))?,
        scene: name,
        file,
        good,
        said: said.trim().to_owned(),
        model: how.model.or_else(|| before?.model.clone()),
        credits: how.credits.or_else(|| before?.credits),
        cause: how.cause.or_else(|| before?.cause.clone()),
        guide: before.map_or_else(|| levels(scene), |before| before.guide.clone()),
    };
    book.push(one);
    fs::write(to.join(BOOK), serde_json::to_string_pretty(&book)? + "\n")?;
    writeln!(out, "written down in {}", to.join(BOOK).display())?;
    Ok(())
}

/// What was said about this very file.
pub(crate) fn about(path: &str, file: &Path) -> Result<Option<Try>, Fault> {
    let to = folder(path);
    let file = beside(file, &to);
    Ok(all(&to)?.into_iter().find(|one| Path::new(&one.file) == Path::new(&file)))
}

/// What was wrong before in the same scene, the newest first, for whoever is about to pay again.
pub(crate) fn before(path: &str) -> Result<Vec<String>, Fault> {
    let whole = called(split(path).0);
    let bad = all(&folder(path))?.into_iter().rev().filter(|one| !one.good && split(&one.scene).0 == whole);
    let told = bad.take(LAST).map(|one| {
        let cause = one.cause.map_or_else(String::new, |cause| format!(" The cause: {cause}"));
        format!("{} was turned down: \"{}\"{cause}", one.file, one.said)
    });
    Ok(told.collect())
}

/// Every try of a scene or of a folder, and what they cost.
pub(crate) fn tell(path: &str, json: bool, out: &mut impl io::Write) -> Result<(), Fault> {
    let file = Path::new(path);
    let (of, only): (PathBuf, Option<String>) =
        if file.is_dir() { (file.to_owned(), None) } else { (folder(path), Some(called(split(path).0))) };
    let mut book = all(&of)?;
    book.retain(|one| only.as_ref().is_none_or(|only| split(&one.scene).0 == only));
    if json {
        return Ok(writeln!(out, "{}", serde_json::to_string_pretty(&book)?)?);
    }
    let mut models: BTreeMap<&str, (usize, usize, f32)> = BTreeMap::new();
    for one in &book {
        let (mark, model) = (if one.good { "good" } else { "bad" }, one.model.as_deref().unwrap_or("no model named"));
        let price = one.credits.map_or_else(String::new, |credits| format!(", {credits} credits"));
        writeln!(out, "{mark:<5}{}  {}, {model}{price}\n     \"{}\"", one.file, one.scene, one.said)?;
        if let Some(cause) = &one.cause {
            writeln!(out, "     the cause: {cause}")?;
        }
        if !one.guide.is_empty() {
            writeln!(out, "     the guide: {}", one.guide.join("; "))?;
        }
        let sum = models.entry(model).or_default();
        *sum = (sum.0 + 1, sum.1 + usize::from(one.good), sum.2 + one.credits.unwrap_or(0.0));
    }
    for (model, (tries, good, credits)) in models {
        writeln!(out, "{model}: {good} of {tries} were good, {credits} credits written down")?;
    }
    if book.is_empty() {
        writeln!(out, "nothing is written down yet. `underpaint record` does it")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use block_in_schema::from_json;

    use super::{Options, about, all, before, record, tell};

    #[test]
    fn what_was_said_about_a_take_is_there_for_whoever_pays_next() {
        let to = std::env::temp_dir().join(format!("underpaint-tries-{}", std::process::id()));
        fs::create_dir_all(to.join("takes")).unwrap();
        let scene = from_json(&fs::read("../../../examples/letter.scene.json").unwrap()).unwrap();
        let (path, take) = (to.join("letter.scene.json"), to.join("takes/letter-1.mp4"));
        let (path, file) = (path.to_str().unwrap(), take.to_str().unwrap());
        let say = |good, said, how: &[&str]| {
            record(&scene, path, (file, good, said), Options::read(how).unwrap(), &mut Vec::new())
        };
        assert!(say(false, "stiff", &[]).unwrap_err().to_string().contains("not there"));
        fs::write(&take, "x").unwrap();
        assert!(say(false, " ", &[]).unwrap_err().to_string().contains("their words"));
        say(false, "he floats", &["--model", "seedance_2_6", "--credits", "119"]).unwrap();
        // The cause is mostly found later. The price stays.
        say(false, "he floats", &["--cause", "nothing said where his feet are"]).unwrap();
        let book = all(&to).unwrap();
        assert_eq!((book.len(), book[0].credits, book[0].file.as_str()), (1, Some(119.0), "takes/letter-1.mp4"));
        assert!(book[0].guide.iter().any(|shot| shot.contains(" blob")), "{:?}", book[0].guide);
        assert!(!about(path, &take).unwrap().unwrap().good);
        let told = before(&format!("{path}@0-5")).unwrap();
        assert!(told[0].contains("he floats") && told[0].contains("where his feet are"), "{told:?}");
        let mut out = Vec::new();
        tell(to.to_str().unwrap(), false, &mut out).unwrap();
        assert!(String::from_utf8(out).unwrap().contains("seedance_2_6: 0 of 1 were good, 119 credits"));
        Options::read(&["--credits", "many"]).unwrap_err();
        fs::remove_dir_all(&to).unwrap();
    }
}
