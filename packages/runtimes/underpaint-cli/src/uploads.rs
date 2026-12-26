//! One list of everything that has to go up to a service, each file once. The same face goes with ten requests, and whoever
//! uploads it ten times loses minutes. The service gives every file a name of its own, and that name is written into every
//! request that needs the file. Nothing here talks to a service.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use crate::Fault;
use crate::gate::{self, FRAMES, painted};
use crate::print::{hash, keep};
use crate::stretch::split;

/// The files that no service has yet.
pub(crate) const LIST: &str = "upload.json";
/// What the service calls each file, by the number of its bytes.
const KNOWN: &str = "uploaded.json";
pub(crate) const REQUEST: &str = "request.json";

/// One file to upload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Due {
    /// From the folder that the list lies in.
    pub file: String,
    /// Every request that needs it, and as what.
    pub goes_with: Vec<String>,
}

/// The folder for everything that is made from the scene or the folder at `path`.
pub(crate) fn work(path: &str) -> PathBuf {
    let (path, _) = split(path);
    if Path::new(path).is_dir() { Path::new(path).join("work") } else { crate::next::folder(path).join("work") }
}

/// Every request that is still to be sent: of key frames that are not painted, and of all takes.
fn requests(work: &Path) -> Vec<PathBuf> {
    let mut all = Vec::new();
    for scene in folders(work) {
        let frames = folders(&scene.join(FRAMES)).into_iter().filter(|one| painted(one).is_none());
        let takes = std::iter::once(scene.clone()).chain(folders(&scene)).map(|one| one.join("pack"));
        all.extend(frames.chain(takes).map(|one| one.join(REQUEST)).filter(|file| file.is_file()));
    }
    all
}

fn folders(of: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = gate::files(of).unwrap_or_default().into_iter().filter(|path| path.is_dir()).collect();
    all.sort();
    all
}

/// Takes the ".." out of a path, so that one file has one name.
fn plain(path: &Path) -> PathBuf {
    let mut whole = PathBuf::new();
    for part in path.components() {
        if part == Component::ParentDir && whole.file_name().is_some() {
            whole.pop();
        } else {
            whole.push(part);
        }
    }
    whole
}

/// Writes the names that the service gave into every request, and the list of what has none. The answer is that list.
pub(crate) fn settle(work: &Path) -> Result<Vec<Due>, Fault> {
    let known = known(work)?;
    let mut hashes: BTreeMap<PathBuf, String> = BTreeMap::new();
    let mut due: BTreeMap<String, Due> = BTreeMap::new();
    let within = |path: &Path| path.strip_prefix(work).unwrap_or(path).to_string_lossy().into_owned();
    for request in requests(work) {
        let mut told: Value = serde_json::from_slice(&fs::read(&request)?)?;
        let folder = request.parent().unwrap_or(work).to_owned();
        for media in told["medias"].as_array_mut().into_iter().flatten() {
            let Some(name) = media["file"].as_str() else { continue };
            let file = plain(&folder.join(name));
            // A key frame that another one waits for. It is listed as soon as it is there.
            if !file.is_file() {
                media.as_object_mut().map(|media| media.remove("id"));
                continue;
            }
            let hash = match hashes.get(&file) {
                Some(hash) => hash.clone(),
                None => hashes.entry(file.clone()).or_insert(hash(&fs::read(&file)?)).clone(),
            };
            if let Some(id) = known.get(&hash) {
                media["id"] = Value::from(id.as_str());
                continue;
            }
            let goes = format!("{} as {}", within(&folder), media["role"].as_str().unwrap_or("a file"));
            media.as_object_mut().map(|media| media.remove("id"));
            due.entry(hash).or_insert_with(|| Due { file: within(&file), goes_with: Vec::new() }).goes_with.push(goes);
        }
        keep(&request, (serde_json::to_string_pretty(&told)? + "\n").as_bytes())?;
    }
    let mut due: Vec<Due> = due.into_values().collect();
    due.sort_by(|one, other| one.file.cmp(&other.file));
    if work.is_dir() {
        keep(&work.join(LIST), (serde_json::to_string_pretty(&due)? + "\n").as_bytes())?;
    }
    Ok(due)
}

fn known(work: &Path) -> Result<BTreeMap<String, String>, Fault> {
    let file = work.join(KNOWN);
    let Ok(bytes) = fs::read(&file) else { return Ok(BTreeMap::new()) };
    serde_json::from_slice(&bytes).map_err(|error| format!("{}: {error}", file.display()).into())
}

/// Writes down what the service calls some files: "night/pack/clay.mp4=b1946ac9".
pub(crate) fn uploaded(path: &str, pairs: &[&str], out: &mut impl io::Write) -> Result<(), Fault> {
    let work = work(path);
    let mut known = known(&work)?;
    for pair in pairs {
        let (name, id) = pair
            .split_once('=')
            .filter(|(_, id)| !id.is_empty())
            .ok_or_else(|| format!("I do not know \"{pair}\": <file>=<what the service calls it>"))?;
        let file = [work.join(name), PathBuf::from(name)].into_iter().find(|file| file.is_file());
        let file = file.ok_or_else(|| format!("{name} is neither in {} nor here", work.display()))?;
        known.insert(hash(&fs::read(file)?), id.to_owned());
    }
    keep(&work.join(KNOWN), (serde_json::to_string_pretty(&known)? + "\n").as_bytes())?;
    tell(&settle(&work)?, &work, out)
}

pub(crate) fn tell(due: &[Due], work: &Path, out: &mut impl io::Write) -> Result<(), Fault> {
    let list = work.join(LIST);
    match due.len() {
        0 => writeln!(out, "every file that is there is uploaded, and its name is in every request that needs it")?,
        count => writeln!(
            out,
            "{count} files to upload, each once: {}. Then `underpaint uploaded <scene or folder> <file>=<its name there> ...`",
            list.display()
        )?,
    }
    Ok(())
}

/// Whether everything that goes with a request has its name at the service.
pub(crate) fn complete(folder: &Path) -> bool {
    let told: Option<Value> = fs::read(folder.join(REQUEST)).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok());
    told.is_some_and(|told| told["medias"].as_array().is_some_and(|all| all.iter().all(|one| one["id"].is_string())))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{complete, settle, uploaded};

    #[test]
    fn a_file_that_goes_with_two_requests_is_listed_once() {
        let folder = std::env::temp_dir().join(format!("underpaint-uploads-{}", std::process::id()));
        let work = folder.join("work");
        let put = |path: &str, text: &str| {
            fs::create_dir_all(work.join(path).parent().unwrap()).unwrap();
            fs::write(work.join(path), text).unwrap();
        };
        let request = |files: &[&str]| {
            let medias: Vec<_> =
                files.iter().map(|file| serde_json::json!({ "role": "image_references", "file": file })).collect();
            serde_json::json!({ "medias": medias }).to_string()
        };
        put("run/frames/1.00-a/image-2.png", "red");
        put("run/frames/1.00-a/request.json", &request(&["image-2.png"]));
        put("run/frames/2.00-a/request.json", &request(&["image-2.png", "../1.00-a/painted.png"]));
        put("run/frames/2.00-a/image-2.png", "red");
        put("run/0-6/pack/request.json", &request(&["clay.mp4"]));
        put("run/0-6/pack/clay.mp4", "film");
        let due = settle(&work).unwrap();
        assert_eq!(due.len(), 2, "{due:?}");
        assert_eq!(due[1].goes_with.len(), 2, "{due:?}");
        uploaded(folder.to_str().unwrap(), &["run/frames/1.00-a/image-2.png=abc"], &mut Vec::new()).unwrap();
        assert!(complete(&work.join("run/frames/1.00-a")) && !complete(&work.join("run/frames/2.00-a")));
        // The frame that the other one waits for is there now, and only then has to go up.
        put("run/frames/1.00-a/painted.png", "one");
        let due = settle(&work).unwrap();
        assert!(due.iter().any(|one| one.file == "run/frames/1.00-a/painted.png"), "{due:?}");
        assert!(uploaded(folder.to_str().unwrap(), &["gone.png=x"], &mut Vec::new()).is_err());
        fs::remove_dir_all(&folder).unwrap();
    }
}
