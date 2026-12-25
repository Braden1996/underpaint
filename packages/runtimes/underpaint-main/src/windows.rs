//! The windows with a desk in them. Each has a running command of its own, which ends with it.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::{fs, thread};

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use serde::Serialize;
use serde_json::json;
use tauri::plugin::TauriPlugin;
use tauri::utils::config::Color;
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{
    AppHandle, Emitter as _, Manager as _, Runtime, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_opener::OpenerExt as _;
use tauri_plugin_window_state::StateFlags;

use crate::engine::{self, Engine};
use crate::parts::Parts;
use crate::recent::{Shelf, Theme};
use crate::{Fault, home, menu, pages, trust};

const DESK: &str = "desk-";

#[derive(Debug, Default)]
pub(crate) struct Desks {
    open: Mutex<Vec<Desk>>,
    /// Counts the windows, because each needs a name of its own.
    count: AtomicU32,
}

#[derive(Debug)]
struct Desk {
    label: String,
    folder: PathBuf,
    /// What somebody opened: the folder, or one of its scenes.
    movie: PathBuf,
    /// Not there while the movie opens. It is stopped when the desk goes.
    engine: Option<Engine>,
}

impl Desks {
    fn open(&self) -> MutexGuard<'_, Vec<Desk>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn showing(&self, folder: &Path) -> Option<String> {
        self.open().iter().find(|desk| desk.folder == folder).map(|desk| desk.label.clone())
    }

    /// Where the desk of a window comes from, once it does.
    fn served(&self, label: &str) -> Option<(Url, PathBuf)> {
        let open = self.open();
        let desk = open.iter().find(|desk| desk.label == label)?;
        Some((desk.engine.as_ref()?.url().clone(), desk.folder.clone()))
    }

    fn close(&self, label: &str) {
        self.open().retain(|desk| desk.label != label);
    }

    pub(crate) fn close_all(&self) {
        self.open().clear();
    }
}

/// What a window is, for those that share a place and a size on the screen.
pub(crate) fn kind(label: &str) -> &str {
    if label.starts_with(DESK) { "desk" } else { label }
}

/// The folder of a movie, which one of its scenes also names.
pub(crate) fn folder_of(movie: &Path) -> Result<PathBuf, Fault> {
    let whole = fs::canonicalize(movie).map_err(|error| format!("{}: {error}", movie.display()))?;
    if whole.is_dir() {
        return Ok(whole);
    }
    Ok(whole.parent().ok_or("this file is in no folder")?.to_owned())
}

/// The title of a movie that says none, as the command makes it from the name of the folder.
fn called(folder: &Path) -> String {
    let name = folder.file_name().unwrap_or(folder.as_os_str()).to_string_lossy().replace(['-', '_'], " ");
    let mut letters = name.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

/// Shows a movie. One that is open already comes to the front. The window is there at once, and its page asks for the rest.
pub(crate) fn open(app: &AppHandle, movie: &Path) -> Result<(), Fault> {
    let folder = folder_of(movie)?;
    let desks = app.state::<Desks>();
    if let Some(window) = desks.showing(&folder).and_then(|label| app.get_webview_window(&label)) {
        front(&window)?;
        return home::close(app);
    }
    let label = format!("{DESK}{}", desks.count.fetch_add(1, Ordering::Relaxed));
    let (title, glimpse) = app.state::<Shelf>().glimpse(&folder);
    let title = title.unwrap_or_else(|| called(&folder));
    desks.open().push(Desk { label: label.clone(), folder, movie: movie.to_owned(), engine: None });
    let window = dressed(app, &label, "opening", &Before { title: &title, glimpse: glimpse.as_deref() })?
        .title(title)
        .inner_size(1440.0, 900.0)
        .min_inner_size(760.0, 520.0)
        .build()
        .inspect_err(|_| desks.close(&label))?;
    let closed = window.clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            closed.state::<Desks>().close(closed.label());
        } else if matches!(event, WindowEvent::Resized(_)) {
            // The buttons of the window go away on the whole screen, and the page takes their room.
            let full = closed.is_fullscreen().unwrap_or_default();
            // A window that is closing shows nothing.
            drop(closed.eval(format!("document.documentElement.toggleAttribute('data-full', {full})")));
        }
    });
    Ok(())
}

/// What became of a movie that a window asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Began {
    Runs,
    /// Its scenes are programs, and nobody said yet that they may run.
    Asks,
}

/// Starts the command for a window that waits, and shows its desk there. `trusted` is the answer to `Began::Asks`.
pub(crate) fn begin(window: &WebviewWindow, trusted: bool) -> Result<Began, Fault> {
    let (desks, shelf) = (window.state::<Desks>(), window.state::<Shelf>());
    let asked = desks
        .open()
        .iter()
        .find(|desk| desk.label == window.label())
        .map(|desk| (desk.folder.clone(), desk.movie.clone()));
    let (folder, movie) = asked.ok_or("this window has no movie")?;
    if trust::runs(&folder) && !shelf.trusts(&folder) {
        if !trusted {
            return Ok(Began::Asks);
        }
        shelf.trust(&folder)?;
    }
    let engine = Engine::start(&window.state::<Parts>(), &movie)?;
    let url = engine.url().clone();
    // A window that was closed meanwhile has no place for it, and it ends here.
    if let Some(desk) = desks.open().iter_mut().find(|desk| desk.label == window.label()) {
        desk.engine = Some(engine);
    } else {
        return Ok(Began::Runs);
    }
    window.navigate(url)?;
    Ok(Began::Runs)
}

/// Closes a window whose movie nobody wants to open, and leaves another one to go on with.
pub(crate) fn leave(window: &WebviewWindow) -> Result<(), Fault> {
    let app = window.app_handle();
    if app.webview_windows().len() == 1 {
        home::show(app);
    }
    window.close()?;
    Ok(())
}

/// Finds out what the movie is called and what it looks like, while the person already looks at it.
fn remember(window: WebviewWindow, desk: Url, folder: PathBuf) {
    thread::spawn(move || {
        let app = window.app_handle();
        // A desk that was closed at once is not worth remembering.
        let Ok(about) = engine::about(&desk) else { return };
        // On a Mac a new title sends the buttons of the window back to where macOS wants them.
        #[cfg(not(target_os = "macos"))]
        drop(window.set_title(&about.title));
        if app.state::<Shelf>().remember(&folder, about).is_ok() {
            drop(menu::refresh(app));
            drop(app.emit_to(home::LABEL, "movies", ()));
        }
    });
}

/// A page is there. Until now its window was hidden, so that nobody saw it empty.
fn arrived(window: &WebviewWindow, page: &Url) {
    let app = window.app_handle();
    let served = app.state::<Desks>().served(window.label());
    if let Some((url, folder)) = served.filter(|(url, _)| is_same(url, page)) {
        remember(window.clone(), url, folder);
        return;
    }
    // A window that is closing is not shown.
    drop(front(window));
    if window.label() != home::LABEL {
        drop(home::close(app));
    }
}

/// Keeps where each kind of window was. Whether it can be seen is decided here, once its page is there.
pub(crate) fn places<R: Runtime>() -> TauriPlugin<R> {
    tauri_plugin_window_state::Builder::new()
        .with_state_flags(StateFlags::all() - StateFlags::VISIBLE)
        .map_label(kind)
        .build()
}

pub(crate) fn front(window: &WebviewWindow) -> Result<(), Fault> {
    window.show()?;
    window.unminimize()?;
    window.set_focus()?;
    Ok(())
}

type Builder<'a> = WebviewWindowBuilder<'a, tauri::Wry, AppHandle>;

/// What a window shows before its page has anything to show.
pub(crate) struct Before<'a> {
    pub title: &'a str,
    /// A small PNG of the film.
    pub glimpse: Option<&'a [u8]>,
}

/// A window in the theme of this person, which shows its own pages and nothing else.
pub(crate) fn dressed<'a>(
    app: &'a AppHandle,
    label: &'a str,
    page: &str,
    before: &Before<'_>,
) -> Result<Builder<'a>, Fault> {
    let theme = app.state::<Shelf>().theme();
    let own = Url::parse(&format!("{}://localhost/index.html#{page}", pages::SCHEME))?;
    let (leaves, opens, name) = (app.clone(), app.clone(), label.to_owned());
    let window = WebviewWindowBuilder::new(app, label, WebviewUrl::CustomProtocol(own.clone()))
        .visible(false)
        .initialization_script(told(theme, before))
        .background_color(ground(theme))
        .theme(Some(native(theme)))
        .on_page_load(|window, page| {
            if matches!(page.event(), PageLoadEvent::Finished) {
                arrived(&window, page.url());
            }
        })
        .on_navigation(move |url| {
            let served = || leaves.state::<Desks>().served(&name);
            let stays = is_same(&own, url) || served().is_some_and(|(desk, _)| is_same(&desk, url));
            if !stays {
                browse(&leaves, url);
            }
            stays
        })
        .on_new_window(move |url, _| {
            browse(&opens, &url);
            NewWindowResponse::Deny
        });
    #[cfg(target_os = "macos")]
    let window = window
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true)
        // Two points more than the middle of the row, which is at 22: measured on macOS 26.
        .traffic_light_position(tauri::LogicalPosition::new(20.0, 24.0));
    Ok(window)
}

/// Whether two addresses are of one page. On Windows, Tauri gives a scheme of our own an address of the web.
fn is_same(own: &Url, url: &Url) -> bool {
    let name = |url: &Url| url.host_str().map(str::to_owned);
    if matches!(own.scheme(), "http" | "https") {
        return own.origin() == url.origin();
    }
    own.scheme() == url.scheme() || name(url) == Some(format!("{}.localhost", own.scheme()))
}

/// A link to the web belongs in the browser.
fn browse(app: &AppHandle, url: &Url) {
    if matches!(url.scheme(), "http" | "https") {
        // Without a browser there is nowhere to show it.
        drop(app.opener().open_url(url.as_str(), None::<&str>));
    }
}

/// What a page knows about its window before it draws anything. The outline in `index.html` is made of it.
fn told(theme: Theme, before: &Before<'_>) -> String {
    let theme = match theme {
        Theme::Dark => "dark",
        Theme::Light => "light",
    };
    // It becomes a string in CSS, where these would end it.
    let title: String = before.title.chars().filter(|sign| !sign.is_control() && !matches!(sign, '"' | '\\')).collect();
    let glimpse = before.glimpse.map_or_else(
        || "none".to_owned(),
        |picture| format!("url(data:image/png;base64,{})", BASE64_STANDARD.encode(picture)),
    );
    let look = json!({ "--title": format!("\"{title}\""), "--glimpse": glimpse });
    let system = std::env::consts::OS;
    format!(
        "globalThis.underpaint = Object.freeze({{ system: '{system}', theme: '{theme}' }});\n\
         {{ const page = document.documentElement;\n\
         Object.assign(page.dataset, globalThis.underpaint);\n\
         for (const [name, value] of Object.entries({look})) page.style.setProperty(name, value); }}"
    )
}

pub(crate) const fn native(theme: Theme) -> tauri::Theme {
    match theme {
        Theme::Dark => tauri::Theme::Dark,
        Theme::Light => tauri::Theme::Light,
    }
}

/// The colour behind a page that is still on its way: `frame` of the design.
const fn ground(theme: Theme) -> Color {
    match theme {
        Theme::Dark => Color(9, 9, 10, 255),
        Theme::Light => Color(242, 242, 244, 255),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use tauri::Url;

    use super::{Before, called, folder_of, is_same, kind, told};
    use crate::recent::Theme;

    #[test]
    fn a_scene_opens_its_whole_movie() {
        let folder = folder_of(Path::new("../../../examples")).unwrap();
        assert_eq!(folder_of(Path::new("../../../examples/letter.scene.json")).unwrap(), folder);
        assert!(folder_of(Path::new("nowhere")).unwrap_err().to_string().contains("nowhere"));
    }

    #[test]
    fn a_window_shows_only_its_own_page() {
        let same = |own: &str, url: &str| is_same(&Url::parse(own).unwrap(), &Url::parse(url).unwrap());
        assert!(same("http://127.0.0.1:4400", "http://127.0.0.1:4400/api/scenes"));
        assert!(!same("http://127.0.0.1:4400", "http://127.0.0.1:4401/"));
        assert!(!same("http://127.0.0.1:4400", "https://example.com/"));
        assert!(same("underpaint://localhost", "underpaint://localhost/index.html"));
        assert!(same("underpaint://localhost", "http://underpaint.localhost/"));
        assert!(!same("underpaint://localhost", "http://127.0.0.1:4400/"));
    }

    #[test]
    fn a_folder_gives_its_movie_a_name() {
        assert_eq!(called(Path::new("films/the-first_bearing")), "The first bearing");
    }

    #[test]
    fn every_desk_shares_one_place_on_the_screen() {
        assert_eq!((kind("desk-0"), kind("desk-7"), kind("home")), ("desk", "desk", "home"));
    }

    #[test]
    fn a_page_is_told_its_theme() {
        let told = |title| told(Theme::Light, &Before { title, glimpse: Some(b"png") });
        assert!(told("Gate").contains("theme: 'light'") && told("Gate").contains("base64,cG5n"));
        assert!(told("a\"; }\\").contains(r#""--title":"\"a; }\"""#));
    }
}
