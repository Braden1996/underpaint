//! `underpaint open`: a page on this computer that shows the scenes of a folder, and follows every change to them.

use std::collections::{BTreeSet, HashMap};
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::{env, thread};

use rayon::prelude::*;
use serde::Serialize;
use tiny_http::{HTTPVersion, Header, Request, Response, Server, StatusCode};
use underpaint_desk::{Portrait, portrait, portrayed, tracks};
use underpaint_schema::Scene;

use crate::animatic::track;
use crate::desk::{Contents, Drawn, Film, Picture, Sheet, images, sheet, sounds};
use crate::film::still_of;
use crate::movie::Movie;
use crate::shelf::Shelf;
use crate::{Fault, voice};

/// Requests at once. A film is one long request, and the pictures come while it runs.
const HANDS: usize = 6;
/// Pictures that are kept. They are small, and a change makes new ones.
const KEPT: usize = 1024;
/// Pixels across a small still, twice what a tile takes.
const THUMB: usize = 480;
const PORT: u16 = 4400;

type Answer = Response<Box<dyn io::Read + Send>>;

/// A scene that was read.
#[derive(Clone)]
struct Known {
    /// The state of the folder at that time.
    revision: u64,
    /// Another number for another scene.
    mark: u64,
    scene: Arc<Scene>,
}

struct Desk {
    shelf: Shelf,
    /// The scene that the page shows first.
    first: String,
    app: PathBuf,
    /// The scenes as they are now.
    read: Mutex<HashMap<String, Known>>,
    /// What the desk shows of each scene. A change to one script leaves the others as they are.
    sheets: Mutex<HashMap<String, (u64, Arc<Sheet>)>>,
    /// Pictures, by the state of the folder, the scene and the millisecond.
    stills: Mutex<HashMap<String, Arc<Vec<u8>>>>,
    /// The brief, and the title and the scenes that it was worked out from.
    brief: Mutex<(String, Vec<u64>, String)>,
    voices: Voices,
}

/// How far the reading of the lines is. It goes on beside the desk, which shows everything else at once.
#[derive(Default)]
struct Voices {
    /// Counts what was read, so that the page asks again.
    read: AtomicU64,
    /// The scenes that were given to the reader, by their marks.
    asked: Mutex<BTreeSet<u64>>,
    /// Why the last try failed.
    fault: Mutex<Option<String>>,
    /// One scene is read after the other: each reader holds the whole voice model.
    reader: Mutex<()>,
}

/// How long the desk runs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Runs {
    /// Until somebody stops it.
    On,
    /// Until its standard input closes, which also happens when the program that started it dies.
    Leashed,
}

impl Runs {
    /// The folder of the page and how long the desk runs, from the words after the path. The desktop app says both.
    pub(crate) fn read<'a>(words: &[&'a str]) -> Option<(Option<&'a str>, Self)> {
        match words {
            [] => Some((None, Self::On)),
            ["--app", app] => Some((Some(app), Self::On)),
            ["--app", app, "--leashed"] => Some((Some(app), Self::Leashed)),
            _ => None,
        }
    }
}

/// Serves `path`, a scene or a folder, with the built page.
pub(crate) fn open(path: &str, app: Option<&str>, runs: Runs, out: &mut impl io::Write) -> Result<(), Fault> {
    // The next free door, when another desk is open.
    let server = (PORT..PORT + 20).find_map(|port| Server::http(("127.0.0.1", port)).ok());
    serve(path, page(app)?, server.ok_or("no free port between 4400 and 4419")?, runs, out)
}

/// What Sergeant starts beside the page while somebody works on Underpaint. Vite serves the page, and this its movie:
/// the folder in `UNDERPAINT_MOVIE`, or the examples.
pub(crate) fn develop(port: &str, out: &mut impl io::Write) -> Result<(), Fault> {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let movie = env::var("UNDERPAINT_MOVIE").unwrap_or_else(|_| here.join("../../../examples").display().to_string());
    let server = Server::http(("127.0.0.1", port.parse()?)).map_err(|error| format!("port {port}: {error}"))?;
    serve(&movie, here.join("../../../.sergeant/out/underpaint/renderer"), server, Runs::On, out)
}

fn serve(path: &str, app: PathBuf, server: Server, runs: Runs, out: &mut impl io::Write) -> Result<(), Fault> {
    let path = Path::new(path);
    let asked = Movie::open(path)?;
    // One scene is opened in the movie that it belongs to.
    let folder = asked.shelf.root().to_owned();
    let movie = Movie::of(Shelf::new(&folder)?)?;
    let first = asked.scenes.iter().find(|name| movie.scenes.contains(name)).or_else(|| movie.scenes.first());
    let first = first.cloned().unwrap_or_default();
    let desk = Desk {
        shelf: movie.shelf,
        first,
        app,
        read: Mutex::default(),
        sheets: Mutex::default(),
        stills: Mutex::default(),
        brief: Mutex::default(),
        voices: Voices::default(),
    };
    let desk = Arc::new(desk);
    let server = Arc::new(server);
    writeln!(out, "http://{}", server.server_addr())?;
    out.flush()?;
    if runs == Runs::Leashed {
        let server = Arc::clone(&server);
        thread::spawn(move || {
            drop(io::copy(&mut io::stdin(), &mut io::sink()));
            (0..HANDS).for_each(|_| server.unblock());
        });
    }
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

/// The built page: as asked, beside this command, or where `sgt build` puts it in a copy of the repository.
fn page(asked: Option<&str>) -> Result<PathBuf, Fault> {
    let program = env::current_exe()?;
    // In a release the page is in `app`. `sgt build` puts the command and the page in folders of their own.
    let beside = program.parent().into_iter().flat_map(|folder| [folder.join("app"), folder.join("../renderer")]);
    let here = env::current_dir()?;
    let copies = here.ancestors().map(|folder| folder.join(".sergeant/out/underpaint/renderer"));
    let mut places = asked.map(PathBuf::from).into_iter().chain(beside).chain(copies);
    let found = places.find(|place| place.join("index.html").is_file());
    found.ok_or_else(|| "the page is not built: run `sgt build` in the repository of Underpaint".into())
}

impl Desk {
    fn answer(self: &Arc<Self>, request: &Request) -> Answer {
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
            "/api/revision" => Ok(words(200, &self.revision().to_string())),
            "/api/desk" => self.sheet(&asked("scene")),
            "/api/tracks" => self.scene(&asked("scene")).and_then(|known| json(&tracks(&known.scene))),
            "/api/brief" => self.brief(),
            "/api/sound" => self.sound(&asked("scene")),
            "/api/still" => self.still(&asked("scene"), &asked("at"), &asked("wide")),
            "/api/portrait" => self.portrait(&asked("scene"), &asked("name"), &asked("sheet")),
            "/api/file" => self.file(&asked("name"), request),
            _ => self.part(path),
        };
        answer.unwrap_or_else(|error| words(422, &error.to_string()))
    }

    /// Another number after a change to a file, and after new lines were read.
    fn revision(&self) -> u64 {
        self.shelf.revision() + self.voices.read.load(Ordering::Relaxed)
    }

    /// Lets the lines of a scene be read, once, while the desk goes on.
    fn speak(self: &Arc<Self>, mark: u64, scene: &Arc<Scene>) {
        let new = self.voices.asked.lock().unwrap_or_else(PoisonError::into_inner).insert(mark);
        if !new || !voice::missing(&[scene]) {
            return;
        }
        *self.voices.fault.lock().unwrap_or_else(PoisonError::into_inner) = None;
        let (desk, scene) = (Arc::clone(self), Arc::clone(scene));
        thread::spawn(move || {
            let _alone = desk.voices.reader.lock().unwrap_or_else(PoisonError::into_inner);
            // What stopped the scene before stops this one too.
            if desk.voices.fault.lock().unwrap_or_else(PoisonError::into_inner).is_some() {
                return;
            }
            let fault = voice::read(&[&scene]).err().map(|error| error.to_string());
            *desk.voices.fault.lock().unwrap_or_else(PoisonError::into_inner) = fault;
            desk.voices.read.fetch_add(1, Ordering::Relaxed);
        });
    }

    fn sound(&self, name: &str) -> Result<Answer, Fault> {
        Ok(bytes(track(&self.scene(name)?.scene, self.shelf.root()).wav(), "audio/wav"))
    }

    fn contents(&self) -> Result<Answer, Fault> {
        let Movie { title, scenes, .. } = self.movie()?;
        json(&Contents { title, scenes, first: &self.first })
    }

    fn movie(&self) -> Result<Movie, Fault> {
        Movie::of(Shelf::new(self.shelf.root())?)
    }

    fn brief(&self) -> Result<Answer, Fault> {
        let movie = self.movie()?;
        let known = movie.scenes.par_iter().map(|name| self.scene(name)).collect::<Result<Vec<Known>, Fault>>()?;
        let marks: Vec<u64> = known.iter().map(|known| known.mark).collect();
        let mut last = self.brief.lock().unwrap_or_else(PoisonError::into_inner);
        if last.0 != movie.title || last.1 != marks {
            let scenes: Vec<Scene> = known.iter().map(|known| (*known.scene).clone()).collect();
            let brief = underpaint_desk::brief(&movie.title, &scenes);
            *last = (movie.title, marks, brief);
        }
        Ok(words(200, &last.2))
    }

    /// A script takes a quarter of a second to run, and a page asks for many pictures of one scene.
    fn scene(&self, name: &str) -> Result<Known, Fault> {
        let revision = self.shelf.revision();
        let known = self.read.lock().unwrap_or_else(PoisonError::into_inner).get(name).cloned();
        if let Some(known) = known.filter(|known| known.revision == revision) {
            return Ok(known);
        }
        let path = self.shelf.path(name).ok_or_else(|| format!("{name}: no such scene in this folder"))?;
        let scene = Arc::new(crate::read(&path)?);
        let mut sum = DefaultHasher::new();
        serde_json::to_vec(&*scene)?.hash(&mut sum);
        // A page reads whole numbers up to 2^53.
        let known = Known { revision, mark: sum.finish() >> 11, scene };
        let mut read = self.read.lock().unwrap_or_else(PoisonError::into_inner);
        read.insert(name.to_owned(), known.clone());
        Ok(known)
    }

    fn sheet(self: &Arc<Self>, name: &str) -> Result<Answer, Fault> {
        let Known { revision, mark, scene } = self.scene(name)?;
        let known = self.sheets.lock().unwrap_or_else(PoisonError::into_inner).get(name).cloned();
        let known = known.filter(|(of, _)| *of == mark).map(|(_, sheet)| sheet);
        let known = known.unwrap_or_else(|| {
            let sheet = Arc::new(sheet(&scene, name));
            let mut sheets = self.sheets.lock().unwrap_or_else(PoisonError::into_inner);
            sheets.insert(name.to_owned(), (mark, Arc::clone(&sheet)));
            sheet
        });
        let mut sheet = (*known).clone();
        let still = |time: f32| format!("api/still?scene={}&at={time}&of={mark}", encoded(name));
        sheet.stills = sheet.desk.keys.iter().map(|key| still(key.film)).collect();
        sheet.thumbs = sheet.stills.iter().map(|still| format!("{still}&wide={THUMB}")).collect();
        let file = |name: &str| format!("api/file?name={}&of={revision}", encoded(name));
        let takes = self.shelf.takes(name).into_iter().enumerate();
        sheet.takes = takes.map(|(at, name)| Film { name: format!("Take {}", at + 1), file: file(&name) }).collect();
        let there = images(&scene).into_iter().filter(|(_, image)| self.shelf.find(image).is_some());
        sheet.pictures = there.map(|(of, image)| Picture { of, file: file(&image) }).collect();
        let drawn = |of: String| {
            let face = format!("api/portrait?scene={}&name={}&of={mark}", encoded(name), encoded(&of));
            Drawn { sheet: format!("{face}&sheet=1"), face, of }
        };
        sheet.portraits = portrayed(&scene).into_iter().map(drawn).collect();
        self.speak(mark, &scene);
        if sounds(&scene) {
            let read = self.voices.read.load(Ordering::Relaxed);
            sheet.sound = Some(format!("api/sound?scene={}&of={mark}-{revision}-{read}", encoded(name)));
        }
        if voice::missing(&[&scene]) {
            sheet.mute.clone_from(&self.voices.fault.lock().unwrap_or_else(PoisonError::into_inner));
        }
        json(&sheet)
    }

    fn still(&self, name: &str, at: &str, wide: &str) -> Result<Answer, Fault> {
        let time: f32 = at.parse()?;
        let Known { mark, scene, .. } = self.scene(name)?;
        let wide = wide.parse().unwrap_or_else(|_| usize::from(scene.picture[0]));
        self.drawn(format!("{mark} {time:.3} {wide} {name}"), || still_of(&scene, time, wide, None))
    }

    fn portrait(&self, name: &str, of: &str, sheet: &str) -> Result<Answer, Fault> {
        let Known { mark, scene, .. } = self.scene(name)?;
        let what = if sheet.is_empty() { Portrait::Face } else { Portrait::Sheet };
        self.drawn(format!("{mark} {of} {what:?} {name}"), || {
            Ok(portrait(&scene, of, what).ok_or("nobody has this name")?.png()?)
        })
    }

    /// A picture that is drawn once and kept.
    fn drawn(&self, key: String, draw: impl FnOnce() -> Result<Vec<u8>, Fault>) -> Result<Answer, Fault> {
        let known = self.stills.lock().unwrap_or_else(PoisonError::into_inner).get(&key).cloned();
        let picture = if let Some(picture) = known {
            picture
        } else {
            let picture = Arc::new(draw()?);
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
    // Everything here can change while the page is open, and WebKit keeps a script that it was only told to look at again.
    let head = vec![field("Content-Type", kind), field("Cache-Control", "no-store")];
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
