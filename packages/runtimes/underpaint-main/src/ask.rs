//! Everything that shows a window of the system: which folder, and what went wrong.

use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::thread;

use tauri::{AppHandle, Manager as _, Wry};
use tauri_plugin_dialog::{DialogExt as _, MessageDialogBuilder, MessageDialogKind};

use crate::parts::Parts;
use crate::recent::Shelf;
use crate::{Fault, engine, windows};

/// Opens a movie beside whatever else goes on, and says so when it cannot.
pub(crate) fn open(app: &AppHandle, movie: PathBuf) {
    let app = app.clone();
    thread::spawn(move || {
        if let Err(error) = windows::open(&app, &movie) {
            tell(&app, "This movie did not open", &error);
            // Somebody who started the app with a wrong folder would otherwise see nothing.
            if app.webview_windows().is_empty() {
                crate::home::show(&app);
            }
        }
    });
}

/// Opens the examples, which came with the app.
pub(crate) fn example(app: &AppHandle) {
    let folder = app.state::<Parts>().examples.clone();
    let known = windows::folder_of(&folder).and_then(|folder| app.state::<Shelf>().trust(&folder));
    if let Err(error) = known {
        tell(app, "The examples did not open", &error);
        return;
    }
    open(app, folder);
}

/// Lets the person choose the folder of a movie.
pub(crate) fn pick(app: &AppHandle) {
    let then = app.clone();
    app.dialog().file().set_title("Open a movie").pick_folder(move |folder| {
        if let Some(folder) = folder.and_then(|folder| folder.into_path().ok()) {
            open(&then, folder);
        }
    });
}

/// Asks for a name and a place, and puts a first scene there.
pub(crate) fn create(app: &AppHandle) {
    let then = app.clone();
    app.dialog().file().set_title("New movie").set_file_name("My movie").save_file(move |folder| {
        let Some(folder) = folder.and_then(|folder| folder.into_path().ok()) else { return };
        thread::spawn(move || {
            if let Err(error) = begin(&then, &folder) {
                tell(&then, "The movie was not made", &error);
            }
        });
    });
}

fn begin(app: &AppHandle, folder: &Path) -> Result<(), Fault> {
    engine::create(&app.state::<Parts>(), folder)?;
    // Its scripts are ours.
    app.state::<Shelf>().trust(&windows::folder_of(folder)?)?;
    windows::open(app, folder)
}

/// Says what went wrong.
pub(crate) fn tell(app: &AppHandle, title: &str, error: &impl Display) {
    message(app, error.to_string()).title(title).kind(MessageDialogKind::Error).show(|_| {});
}

/// Words of the system. They belong to the window that somebody looks at, and go when it goes. Without one they stand alone.
pub(crate) fn message(app: &AppHandle, words: String) -> MessageDialogBuilder<Wry> {
    let windows = app.webview_windows();
    let seen = || windows.values().find(|window| window.is_visible().unwrap_or_default());
    let front = windows.values().find(|window| window.is_focused().unwrap_or_default()).or_else(seen);
    let words = app.dialog().message(words);
    match front {
        Some(window) => words.parent(window),
        None => words,
    }
}
