//! Everything that asks the person something first, in a window of the system.

use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::thread;

use tauri::{AppHandle, Manager as _};
use tauri_plugin_dialog::{DialogExt as _, MessageDialogButtons, MessageDialogKind};

use crate::parts::Parts;
use crate::recent::Shelf;
use crate::{Fault, engine, trust, windows};

/// Opens a movie beside whatever else goes on, and says so when it cannot.
pub(crate) fn open(app: &AppHandle, movie: PathBuf) {
    let app = app.clone();
    thread::spawn(move || {
        if let Err(error) = allowed(&app, &movie) {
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

/// Asks once for each folder whose scenes are programs.
fn allowed(app: &AppHandle, movie: &Path) -> Result<(), Fault> {
    let folder = windows::folder_of(movie)?;
    let shelf = app.state::<Shelf>();
    if trust::runs(&folder) && !shelf.trusts(&folder) {
        let name = folder.file_name().unwrap_or(folder.as_os_str()).to_string_lossy();
        let yes = app
            .dialog()
            .message(
                "Its scenes are written in TypeScript. Underpaint runs them on this computer, and they can do whatever \
                 you can do. Open it only if you trust whoever wrote it.",
            )
            .title(format!("Open “{name}”?"))
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::OkCancelCustom("Open".to_owned(), "Cancel".to_owned()))
            .blocking_show();
        if !yes {
            if app.webview_windows().is_empty() {
                crate::home::show(app);
            }
            return Ok(());
        }
        shelf.trust(&folder)?;
    }
    windows::open(app, movie)
}

/// Says what went wrong.
pub(crate) fn tell(app: &AppHandle, title: &str, error: &impl Display) {
    app.dialog().message(error.to_string()).title(title).kind(MessageDialogKind::Error).show(|_| {});
}
