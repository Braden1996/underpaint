//! The windows with a desk in them. Each has a running command of its own, which ends with it.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::{fs, thread};

use tauri::utils::config::Color;
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Emitter as _, Manager as _, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_opener::OpenerExt as _;

use crate::engine::{self, Engine};
use crate::parts::Parts;
use crate::recent::{Shelf, Theme};
use crate::{Fault, home, menu};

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
    /// It is stopped when the desk goes.
    _engine: Engine,
}

impl Desks {
    fn open(&self) -> MutexGuard<'_, Vec<Desk>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn showing(&self, folder: &Path) -> Option<String> {
        self.open().iter().find(|desk| desk.folder == folder).map(|desk| desk.label.clone())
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

/// Shows a movie. One that is open already comes to the front. This takes a moment, so it must not run on the thread of
/// the windows.
pub(crate) fn open(app: &AppHandle, movie: &Path) -> Result<(), Fault> {
    let folder = folder_of(movie)?;
    let desks = app.state::<Desks>();
    if let Some(window) = desks.showing(&folder).and_then(|label| app.get_webview_window(&label)) {
        front(&window)?;
        return home::close(app);
    }
    let engine = Engine::start(&app.state::<Parts>(), movie)?;
    let url = engine.url().clone();
    let label = format!("{DESK}{}", desks.count.fetch_add(1, Ordering::Relaxed));
    desks.open().push(Desk { label: label.clone(), folder: folder.clone(), _engine: engine });
    let title = folder.file_name().map_or_else(|| "Underpaint".to_owned(), |name| name.to_string_lossy().into_owned());
    let window = dressed(app, &label, WebviewUrl::External(url.clone()))
        .on_page_load(move |window, page| {
            if matches!(page.event(), PageLoadEvent::Finished) {
                remember(window, url.clone(), folder.clone());
            }
        })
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
            // The buttons of the window go away on the whole screen, and the desk takes their room.
            let full = closed.is_fullscreen().unwrap_or_default();
            // A window that is closing shows nothing.
            drop(closed.eval(format!("document.documentElement.toggleAttribute('data-full', {full})")));
        }
    });
    home::close(app)
}

/// Finds out what the movie is called and what it looks like, while the person already looks at it.
fn remember(window: WebviewWindow, desk: Url, folder: PathBuf) {
    thread::spawn(move || {
        let app = window.app_handle();
        // A desk that was closed at once is not worth remembering.
        let Ok(about) = engine::about(&desk) else { return };
        drop(window.set_title(&about.title));
        if app.state::<Shelf>().remember(&folder, about).is_ok() {
            drop(menu::refresh(app));
            drop(app.emit_to(home::LABEL, "movies", ()));
        }
    });
}

pub(crate) fn front(window: &WebviewWindow) -> Result<(), Fault> {
    window.show()?;
    window.unminimize()?;
    window.set_focus()?;
    Ok(())
}

type Builder<'a> = WebviewWindowBuilder<'a, tauri::Wry, AppHandle>;

/// A window in the theme of this person, which shows its own page and nothing else.
pub(crate) fn dressed<'a>(app: &'a AppHandle, label: &str, page: WebviewUrl) -> Builder<'a> {
    let theme = app.state::<Shelf>().theme();
    let own = match &page {
        WebviewUrl::External(url) | WebviewUrl::CustomProtocol(url) => Some(url.clone()),
        WebviewUrl::App(_) | _ => None,
    };
    let (leaves, opens) = (app.clone(), app.clone());
    let window = WebviewWindowBuilder::new(app, label, page)
        .initialization_script(told(theme))
        .background_color(ground(theme))
        .theme(Some(native(theme)))
        .on_navigation(move |url| {
            let stays = own.as_ref().is_none_or(|own| is_same(own, url));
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
        .traffic_light_position(tauri::LogicalPosition::new(18.0, 22.0));
    window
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

/// What a page knows about its window before it draws anything.
fn told(theme: Theme) -> String {
    let theme = match theme {
        Theme::Dark => "dark",
        Theme::Light => "light",
    };
    format!("globalThis.underpaint = Object.freeze({{ system: '{}', theme: '{theme}' }});", std::env::consts::OS)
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

    use super::{folder_of, is_same, kind, told};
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
    fn every_desk_shares_one_place_on_the_screen() {
        assert_eq!((kind("desk-0"), kind("desk-7"), kind("home")), ("desk", "desk", "home"));
    }

    #[test]
    fn a_page_is_told_its_theme() {
        assert!(told(Theme::Light).contains("theme: 'light'"));
    }
}
