//! `underpaint open`: a page on this computer that shows the scenes of a folder, and follows every change to them.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::{env, thread};

use serde::Serialize;
use tiny_http::{HTTPVersion, Header, Request, Response, Server, StatusCode};
use underpaint_schema::Scene;

use crate::Fault;
use crate::desk::{Contents, Film, Picture, Sheet, images, sheet};
use crate::film::still;
use crate::shelf::Shelf;

/// Requests at once. A film is one long request, and the pictures come while it runs.
const HANDS: usize = 6;
/// Pictures of key frames that are kept. They are small, and a change makes new ones.
const KEPT: usize = 256;
const PORT: u16 = 4400;

type Answer = Response<Box<dyn io::Read + Send>>;

struct Desk {
    shelf: Shelf,
    /// The scene that the page shows first.
    first: String,
    app: PathBuf,
    /// Pictures, by the state of the folder, the scene and the millisecond.
    stills: Mutex<HashMap<String, Arc<Vec<u8>>>>,
}

/// Serves `path`, a scene or a folder, until somebody stops it.
pub(crate) fn open(path: &str, app: Option<&str>, out: &mut impl io::Write) -> Result<(), Fault> {
    let path = Path::new(path);
    fs::metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let folder = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    let shelf = Shelf::new(if folder.as_os_str().is_empty() { Path::new(".") } else { folder })?;
    let scenes = shelf.scenes()?;
    let asked = path.file_name().and_then(|name| name.to_str()).filter(|name| scenes.iter().any(|one| one == name));
    let first = asked.or_else(|| scenes.first().map(String::as_str));
    let first = first.ok_or_else(|| format!("{}: no scene is in this folder", folder.display()))?.to_owned();
    let desk = Arc::new(Desk { shelf, first, app: page(app)?, stills: Mutex::default() });
    // Only this computer can reach it. The next free door, when another desk is open.
    let server = (PORT..PORT + 20).find_map(|port| Server::http(("127.0.0.1", port)).ok());
    let server = Arc::new(server.ok_or("no free port between 4400 and 4419")?);
    writeln!(out, "http://{}", server.server_addr())?;
    out.flush()?;
    let hands: Vec<_> = (0..HANDS)
        .map(|_| {
            let (server, desk) = (Arc::clone(&server), Arc::clone(&desk));
            thread::spawn(move || {
                while let Ok(request) = server.recv() {
                    let answer = desk.answer(&request);
                    // The browser went away. That is no fault.
                    drop(send(request, answer));
                }
            })
        })
        .collect();
    for hand in hands {
        hand.join().map_err(|_panic| "the desk stopped")?;
    }
    Ok(())
}

/// Answers in the way of HTTP 1.0, after which the browser hangs up.
///
/// The server gives a connection a thread for as long as it lasts, and when several come at once it can leave one
/// without. That one waits until another ends, so none may stay open.
fn send(request: Request, answer: Answer) -> io::Result<()> {
    let mut to = request.into_writer();
    answer.raw_print(&mut to, HTTPVersion(1, 0), &[], false, None)?;
    to.flush()
}

/// The built page: as asked, beside this command, or in a copy of the repository.
fn page(asked: Option<&str>) -> Result<PathBuf, Fault> {
    let beside = env::current_exe()?.parent().map(|folder| folder.join("app"));
    let here = env::current_dir()?;
    let copies = here.ancestors().map(|folder| folder.join("packages/underpaint_viewer/dist"));
    let mut places = asked.map(PathBuf::from).into_iter().chain(beside).chain(copies);
    let found = places.find(|place| place.join("index.html").is_file());
    found.ok_or_else(|| "the page is not built: run `bun run build` in packages/underpaint_viewer".into())
}

impl Desk {
    fn answer(&self, request: &Request) -> Answer {
        // A page on the internet can point its own name at this computer. It cannot change the name it asks for.
        let host = header(request, "Host").unwrap_or_default();
        let name = host.rsplit_once(':').map_or(host.as_str(), |(name, _)| name);
        if !matches!(name, "127.0.0.1" | "localhost") {
            return words(403, "this desk is for this computer only");
        }
        let (path, query) = request.url().split_once('?').unwrap_or_else(|| (request.url(), ""));
        let asked = |name: &str| {
            let mut pairs = query.split('&').filter_map(|pair| pair.split_once('='));
            pairs.find(|(one, _)| *one == name).map_or_else(String::new, |(_, value)| decoded(value))
        };
        let answer = match path {
            "/api/scenes" => self.contents(),
            "/api/revision" => Ok(words(200, &self.shelf.revision().to_string())),
            "/api/desk" => self.sheet(&asked("scene")),
            "/api/still" => self.still(&asked("scene"), &asked("at")),
            "/api/file" => self.file(&asked("name"), request),
            _ => self.part(path),
        };
        answer.unwrap_or_else(|error| words(422, &error.to_string()))
    }

    fn contents(&self) -> Result<Answer, Fault> {
        json(&Contents { scenes: self.shelf.scenes()?, first: &self.first })
    }

    fn scene(&self, name: &str) -> Result<(Scene, String), Fault> {
        let path = self.shelf.path(name).ok_or_else(|| format!("{name}: no such scene in this folder"))?;
        Ok((crate::read(&path)?, path))
    }

    fn sheet(&self, name: &str) -> Result<Answer, Fault> {
        let (scene, path) = self.scene(name)?;
        let revision = self.shelf.revision();
        let mut sheet: Sheet<'_> = sheet(&scene, &path);
        let still = |time: f32| format!("api/still?scene={}&at={time}&of={revision}", encoded(name));
        sheet.stills = sheet.desk.keys.iter().map(|key| still(key.film)).collect();
        let file = |name: &str| format!("api/file?name={}&of={revision}", encoded(name));
        let takes = self.shelf.takes(name).into_iter().enumerate();
        sheet.takes = takes.map(|(at, name)| Film { name: format!("Take {}", at + 1), file: file(&name) }).collect();
        let there = images(&scene).into_iter().filter(|(_, image)| self.shelf.find(image).is_some());
        sheet.pictures = there.map(|(of, image)| Picture { of, file: file(&image) }).collect();
        json(&sheet)
    }

    fn still(&self, name: &str, at: &str) -> Result<Answer, Fault> {
        let time: f32 = at.parse()?;
        let key = format!("{} {time:.3} {name}", self.shelf.revision());
        let known = self.stills.lock().unwrap_or_else(PoisonError::into_inner).get(&key).cloned();
        let picture = if let Some(picture) = known {
            picture
        } else {
            let picture = Arc::new(still(&self.scene(name)?.0, time)?);
            let mut stills = self.stills.lock().unwrap_or_else(PoisonError::into_inner);
            if stills.len() >= KEPT {
                stills.clear();
            }
            stills.insert(key, Arc::clone(&picture));
            picture
        };
        Ok(bytes(picture.to_vec(), "image/png"))
    }

    /// A take or a picture. A browser asks for a film in parts, and cannot jump in it without them.
    fn file(&self, name: &str, request: &Request) -> Result<Answer, Fault> {
        let Some((path, kind)) = self.shelf.find(name) else { return Ok(words(404, "not here")) };
        let mut file = File::open(path)?;
        let length = file.metadata()?.len();
        let Some((from, to)) = header(request, "Range").and_then(|range| part(&range, length)) else {
            let size = usize::try_from(length)?;
            let head = vec![field("Content-Type", kind), field("Accept-Ranges", "bytes")];
            return Ok(Response::new(StatusCode(200), head, Box::new(file), Some(size), None));
        };
        file.seek(SeekFrom::Start(from))?;
        let size = to - from + 1;
        let range = format!("bytes {from}-{to}/{length}");
        let head = vec![field("Content-Type", kind), field("Accept-Ranges", "bytes"), field("Content-Range", &range)];
        Ok(Response::new(StatusCode(206), head, Box::new(file.take(size)), Some(usize::try_from(size)?), None))
    }

    /// A file of the page itself.
    fn part(&self, path: &str) -> Result<Answer, Fault> {
        let name = if path == "/" { "index.html" } else { path.trim_start_matches('/') };
        let found = Shelf::new(&self.app)?.find(name);
        found.map_or_else(|| Ok(words(404, "not here")), |(path, kind)| Ok(bytes(fs::read(path)?, kind)))
    }
}

/// The first and the last byte of "bytes=100-", when they are in the file.
fn part(range: &str, length: u64) -> Option<(u64, u64)> {
    let (from, to) = range.strip_prefix("bytes=")?.split_once('-')?;
    let last = length.checked_sub(1)?;
    let (from, to) = if from.is_empty() {
        (length.saturating_sub(to.parse().ok()?), last)
    } else {
        (from.parse().ok()?, to.parse().map_or(last, |to: u64| to.min(last)))
    };
    (from <= to).then_some((from, to))
}

fn header(request: &Request, name: &'static str) -> Option<String> {
    request.headers().iter().find(|one| one.field.equiv(name)).map(|one| one.value.as_str().to_owned())
}

fn field(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).unwrap_or_else(|()| unreachable!("every header here is plain ASCII"))
}

fn bytes(body: Vec<u8>, kind: &str) -> Answer {
    let size = body.len();
    let head = vec![field("Content-Type", kind), field("Cache-Control", "no-cache")];
    Response::new(StatusCode(200), head, Box::new(io::Cursor::new(body)), Some(size), None)
}

fn words(status: u16, text: &str) -> Answer {
    bytes(text.as_bytes().to_vec(), "text/plain; charset=utf-8").with_status_code(status)
}

fn json(value: &impl Serialize) -> Result<Answer, Fault> {
    Ok(bytes(serde_json::to_vec(value)?, "application/json"))
}

/// Everything but letters, numbers and a few signs as `%2F`.
fn encoded(text: &str) -> String {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte);
    text.bytes().map(|byte| if plain(byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") }).collect()
}

fn decoded(text: &str) -> String {
    let mut found = Vec::new();
    let mut rest = text.as_bytes();
    while let [byte, after @ ..] = rest {
        let code = after.get(..2).and_then(|two| u8::from_str_radix(std::str::from_utf8(two).ok()?, 16).ok());
        if let Some(code) = code.filter(|_| *byte == b'%') {
            found.push(code);
            rest = &after[2..];
        } else {
            found.push(*byte);
            rest = after;
        }
    }
    String::from_utf8_lossy(&found).into_owned()
}

#[cfg(test)]
mod tests {
    use super::{decoded, encoded, part};

    #[test]
    fn a_name_comes_back_as_it_was() {
        for name in ["takes/the letter 2.mp4", "é%2F&=?.png"] {
            assert_eq!(decoded(&encoded(name)), name);
        }
    }

    #[test]
    fn a_film_is_sent_in_the_part_that_was_asked_for() {
        assert_eq!(part("bytes=0-", 100), Some((0, 99)));
        assert_eq!(part("bytes=20-500", 100), Some((20, 99)));
        assert_eq!(part("bytes=-10", 100), Some((90, 99)));
        assert_eq!(part("bytes=100-", 100), None);
        assert_eq!(part("lines=1-2", 100), None);
    }
}
