//! One running `underpaint open`, which reads a movie and serves its desk.

use std::io::{BufRead as _, BufReader, Read as _};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::{io, iter, thread};

use serde::Deserialize;
use tauri::Url;

use crate::Fault;
use crate::parts::Parts;

/// Bytes of the largest answer that the app reads. Pictures are far smaller.
const MOST: u64 = 32 * 1024 * 1024;

#[derive(Debug)]
pub(crate) struct Engine {
    child: Child,
    url: Url,
}

/// What the first window tells of a movie.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct About {
    pub title: String,
    pub scenes: usize,
    /// A frame of its first scene, as a PNG. A movie whose first script does not run has none.
    pub poster: Option<Vec<u8>>,
    /// The same, small. A window shows it out of focus while the movie opens.
    pub glimpse: Option<Vec<u8>>,
}

#[derive(Deserialize)]
struct Contents {
    title: String,
    scenes: Vec<String>,
    first: String,
}

#[derive(Deserialize)]
struct Sheet {
    stills: Vec<String>,
}

impl Engine {
    /// Starts the command for a folder or a scene, and waits until it says where its desk is.
    pub(crate) fn start(parts: &Parts, movie: &Path) -> Result<Self, Fault> {
        let mut command = quiet(&parts.command);
        command.arg("open").arg(movie).arg("--app").arg(&parts.renderer).arg("--leashed");
        if let Some(search) = &parts.search {
            command.env("PATH", search);
        }
        // Its standard input stays open as long as the app lives. When the app dies, the command ends too.
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
        let mut line = String::new();
        if let Some(out) = child.stdout.take() {
            BufReader::new(out).read_line(&mut line)?;
        }
        if let Ok(url) = Url::parse(line.trim()) {
            if let Some(mut said) = child.stderr.take() {
                // Somebody has to read on: a command that fills the pipe would stand still.
                thread::spawn(move || io::copy(&mut said, &mut io::stderr()));
            }
            return Ok(Self { child, url });
        }
        // It ended without a desk, and says why.
        let mut said = String::new();
        if let Some(mut fault) = child.stderr.take() {
            fault.read_to_string(&mut said)?;
        }
        child.wait()?;
        Err(if said.trim().is_empty() { "the movie could not be opened" } else { said.trim() }.into())
    }

    pub(crate) const fn url(&self) -> &Url {
        &self.url
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        // It may have ended by itself.
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

/// Makes a new movie with a first scene and the helpers beside it.
pub(crate) fn create(parts: &Parts, folder: &Path) -> Result<(), Fault> {
    let done = quiet(&parts.command).arg("init").arg(folder).stdin(Stdio::null()).output()?;
    if done.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&done.stderr).trim().into()) }
}

/// Asks a running desk what it shows.
pub(crate) fn about(desk: &Url) -> Result<About, Fault> {
    let Contents { title, scenes, first } = serde_json::from_slice(&get(&desk.join("api/scenes")?)?)?;
    // A script that does not run has no picture, but the next one may.
    let still = iter::once(&first).chain(&scenes).find_map(|scene| still(desk, scene).ok());
    let wide = |pixels: u32| get(&desk.join(&format!("{}&wide={pixels}", still.as_ref()?)).ok()?).ok();
    Ok(About { title, scenes: scenes.len(), poster: wide(960), glimpse: wide(160) })
}

fn still(desk: &Url, scene: &str) -> Result<String, Fault> {
    let mut asked = desk.join("api/desk")?;
    // The desk decodes `%20` and leaves a plus sign as it is.
    asked.set_query(Some(&format!("scene={}", encoded(scene))));
    let Sheet { stills } = serde_json::from_slice(&get(&asked)?)?;
    Ok(stills.into_iter().next().ok_or("the scene has no key frame")?)
}

fn get(url: &Url) -> Result<Vec<u8>, Fault> {
    Ok(ureq::get(url.as_str()).call()?.body_mut().with_config().limit(MOST).read_to_vec()?)
}

/// Everything but letters, numbers and a few signs as `%2F`.
fn encoded(text: &str) -> String {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte);
    text.bytes().map(|byte| if plain(byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") }).collect()
}

/// A command that opens no window of its own. On Windows it would, and so would every Node that it starts.
fn quiet(program: &Path) -> Command {
    #[cfg_attr(not(windows), expect(unused_mut, reason = "only Windows has something to say"))]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

#[cfg(test)]
mod tests {
    use super::encoded;

    #[test]
    fn a_scene_with_any_name_can_be_asked_for() {
        assert_eq!(encoded("the gate.scene.json"), "the%20gate.scene.json");
        assert_eq!(encoded("é+&"), "%C3%A9%2B%26");
    }
}
