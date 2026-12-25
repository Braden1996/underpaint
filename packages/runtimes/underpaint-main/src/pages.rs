//! The files of the renderer, and the pictures of the movies, at an address that only this app has.

use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};

use tauri::http::{Request, Response, StatusCode, header};
use tauri::{AppHandle, Manager as _};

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

pub(crate) fn answer(app: &AppHandle, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let path = request.uri().path().trim_start_matches('/');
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
        // A movie keeps the name of its picture when the picture changes. And WebKit would give a page that is tried again
        // the script that broke it.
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

    use super::inside;

    #[test]
    fn a_page_reads_nothing_outside_its_folder() {
        let kind = |name: &str| inside(Path::new("home"), name).map(|(_, kind)| kind);
        assert_eq!(kind("assets/index.js"), Some("text/javascript"));
        for name in ["../desk.json", "../secret.png", "/etc/logo.png", "assets", "a/../../b.js"] {
            assert_eq!(kind(name), None, "{name}");
        }
    }
}
