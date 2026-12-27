//! Underpaint as a desktop app.
//!
//! It is a window around the `underpaint` command. For each movie it starts `underpaint open`, and shows the desk that
//! this serves. So the app knows nothing about scenes, and a movie looks the same here and in a browser.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ask;
mod commands;
mod engine;
mod home;
mod menu;
mod pages;
mod parts;
mod path;
mod pulse;
mod recent;
mod say;
mod trust;
mod update;
mod windows;

use std::error::Error;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, io};

use tauri::{AppHandle, DragDropEvent, Manager as _, RunEvent, WindowEvent};
use tauri_plugin_dialog::{DialogExt as _, MessageDialogButtons, MessageDialogKind};

use crate::parts::Parts;
use crate::pulse::Pulses;
use crate::recent::Shelf;
use crate::update::Offer;
use crate::windows::Desks;

type Fault = Box<dyn Error + Send + Sync>;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            note(&error.to_string());
            ExitCode::FAILURE
        }
    }
}

/// Writes down what went wrong where no person has to see it.
fn note(words: &str) {
    // Nothing is left to report to when standard error is closed.
    drop(writeln!(io::stderr(), "underpaint: {words}"));
}

fn run() -> Result<(), Fault> {
    let mut context = tauri::generate_context!();
    // Windows uses the app identifier for its single-instance mutex, and ignores HOME for app data.
    // Both starts in one desktop test must share a window owner, separate from the person's running app.
    if cfg!(windows)
        && let Some(place) = env::var_os("UNDERPAINT_TEST_PLACE")
    {
        let place = PathBuf::from(place);
        let id = place.file_name().and_then(|name| name.to_str()).ok_or("missing test name")?;
        if !id.starts_with("underpaint-real-") || !place.is_absolute() || !place.join("home").is_dir() {
            return Err("expected a desktop test folder".into());
        }
        let config = context.config_mut();
        config.identifier.push('.');
        config.identifier.push_str(id);
        config.app.app_directories_override =
            Some(tauri::utils::config::AppDirectoriesOverride::Root(place.join("home")));
    }
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.on_web_content_process_terminate(|page| {
        if let Some(window) = page.app_handle().get_webview_window(page.label()) {
            pulse::died(&window);
        }
    });
    let app = builder
        .plugin(tauri_plugin_single_instance::init(|app, words, folder| {
            start(app, words, Path::new(&folder));
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(windows::places())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .register_uri_scheme_protocol(pages::SCHEME, |context, request| pages::answer(context.app_handle(), &request))
        .on_window_event(|window, event| {
            // A folder that is dropped on any window opens in one of its own.
            if let WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) = event {
                for movie in paths {
                    ask::open(window.app_handle(), movie.clone());
                }
            }
        })
        .menu(menu::menu)
        .on_menu_event(|app, event| menu::chosen(app, event.id().as_ref()))
        .invoke_handler(tauri::generate_handler![commands::desk, commands::home, commands::opening, commands::page,])
        .setup(|app| prepare(app.handle()).map_err(|error| -> Box<dyn Error> { error }))
        .build(context)?;
    app.run(|app, event| match event {
        // macOS leaves an app running without a window. A click on it in the Dock asks for one.
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { has_visible_windows: false, .. } => start(app, Vec::new(), Path::new("")),
        #[cfg(target_os = "macos")]
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::Exit => {
            if let Some(desks) = app.try_state::<Desks>() {
                desks.close_all();
            }
        }
        _ => {}
    });
    Ok(())
}

/// Looks for a newer version first, so that no fault after it can keep the app from one. Then it opens the first window.
fn prepare(app: &AppHandle) -> Result<(), Fault> {
    app.manage(Offer::default());
    app.manage(Pulses::default());
    update::watch(app);
    if let Err(error) = stand(app) {
        note(&error.to_string());
        broken(app, &error);
        return Ok(());
    }
    start(app, env::args().collect(), &env::current_dir()?);
    Ok(())
}

/// Finds everything that a window needs. `Desks` comes last: where it is, the rest is there too.
fn stand(app: &AppHandle) -> Result<(), Fault> {
    app.manage(Parts::find(app)?);
    app.manage(Shelf::open(app.path().app_data_dir()?));
    app.manage(Desks::default());
    menu::refresh(app)
}

/// Says that this copy of the app cannot open anything, and offers a whole one.
fn broken(app: &AppHandle, error: &Fault) {
    update::rescue(app);
    let quits = app.clone();
    app.dialog()
        .message(error.to_string())
        .title("Underpaint did not start")
        .kind(MessageDialogKind::Error)
        .buttons(MessageDialogButtons::OkCancelCustom("Check for Updates".to_owned(), "Quit".to_owned()))
        .show(move |looks| if looks { update::look(&quits) } else { quits.exit(1) });
}

/// Opens the movie that the app was started with, or its first window.
fn start(app: &AppHandle, words: Vec<String>, folder: &Path) {
    if app.try_state::<Desks>().is_none() {
        return;
    }
    match asked(words, folder) {
        Some(movie) => ask::open(app, movie),
        None => home::show(app),
    }
}

/// The first word that is no option, seen from the folder where somebody typed it.
fn asked(words: Vec<String>, folder: &Path) -> Option<PathBuf> {
    let word = words.into_iter().skip(1).find(|word| !word.starts_with('-'))?;
    Some(folder.join(word))
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::asked;

    #[test]
    fn a_movie_is_found_from_where_it_was_typed() {
        let typed = |words: &[&str]| asked(words.iter().map(|word| (*word).to_owned()).collect(), Path::new("films"));
        assert_eq!(typed(&["underpaint_main"]), None);
        assert_eq!(typed(&["underpaint_main", "--quiet", "gate"]), Some(PathBuf::from("films").join("gate")));
    }
}
