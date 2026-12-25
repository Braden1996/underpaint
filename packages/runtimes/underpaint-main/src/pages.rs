//! The files of the renderer, and the pictures of the movies, at an address that only this app has.

use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};

use tauri::http::{Request, Response, StatusCode, header};
use tauri::{AppHandle, Manager as _, Url};

use crate::Fault;
use crate::parts::Parts;
use crate::recent::Shelf;

pub(crate) const SCHEME: &str = "underpaint";

/// The page may load its own files, and talk to the app.
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; \
    font-src 'self'; connect-src ipc: http://ipc.localhost";

const KINDS: [(&str, &str); 6] = [
    ("html", "text/html; charset=utf-8"),
    ("js", "text/javascript"),
    ("css", "text/css"),
    ("woff2", "font/woff2"),
    ("svg", "image/svg+xml"),
    ("png", "image/png"),
];

/// The address of a page. `WebKit` keeps the scripts of our own scheme whatever the answer says, so each try stands in a folder
/// of its own, and everything that the page loads comes from there.
pub(crate) fn address(page: &str, attempt: u32) -> Result<Url, Fault> {
    // On Windows a scheme of our own is an address of the web.
    let root = if cfg!(windows) { format!("http://{SCHEME}.localhost") } else { format!("{SCHEME}://localhost") };
    Ok(Url::parse(&format!("{root}/{attempt}/index.html#{page}"))?)
}

/// The path of a file without the number of the attempt.
fn bare(path: &str) -> &str {
    let path = path.trim_start_matches('/');
    path.split_once('/').filter(|(attempt, _)| attempt.parse::<u32>().is_ok()).map_or(path, |(_, file)| file)
}

pub(crate) fn answer(app: &AppHandle, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let path = bare(request.uri().path());
    let found = path.strip_prefix("posters/").map_or_else(
        || inside(&app.state::<Parts>().renderer, path),
        |poster| inside(&app.state::<Shelf>().posters(), poster),
    );
    let read = found.and_then(|(file, kind)| Some((fs::read(file).ok()?, kind)));
    let (status, body, kind) =
        read.map_or((StatusCode::NOT_FOUND, Vec::new(), "text/plain"), |(body, kind)| (StatusCode::OK, body, kind));
    let mut answer = Response::new(body);
    *answer.status_mut() = status;
    let head = [
        (header::CONTENT_TYPE, kind),
        (header::CONTENT_SECURITY_POLICY, POLICY),
        // A movie keeps the name of its picture when the picture changes.
        (header::CACHE_CONTROL, "no-store"),
    ];
    answer.headers_mut().extend(head.map(|(name, value)| (name, header::HeaderValue::from_static(value))));
    answer
}

/// A file in the folder that the page may read, and its kind.
fn inside(folder: &Path, name: &str) -> Option<(PathBuf, &'static str)> {
    let name = Path::new(name);
    let end = name.extension().and_then(OsStr::to_str)?;
    let (_, kind) = KINDS.iter().find(|(one, _)| *one == end)?;
    name.components().all(|part| matches!(part, Component::Normal(_))).then(|| (folder.join(name), *kind))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{address, bare, inside};

    #[test]
    fn every_attempt_has_the_same_files_at_a_new_address() {
        let (first, second) = (address("home", 0).unwrap(), address("home", 1).unwrap());
        assert!(first != second && first.fragment() == Some("home"));
        assert_eq!((bare(first.path()), bare(second.path())), ("index.html", "index.html"));
        assert_eq!(bare("/7/assets/main.js"), "assets/main.js");
        assert_eq!(bare("/posters/a.png"), "posters/a.png");
    }

    #[test]
    fn a_page_reads_nothing_outside_its_folder() {
        let kind = |name: &str| inside(Path::new("home"), name).map(|(_, kind)| kind);
        assert_eq!(kind("assets/index.js"), Some("text/javascript"));
        for name in ["../desk.json", "../secret.png", "/etc/logo.png", "assets", "a/../../b.js"] {
            assert_eq!(kind(name), None, "{name}");
        }
    }
}
