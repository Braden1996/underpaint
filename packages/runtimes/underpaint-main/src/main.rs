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
mod recent;
mod trust;
mod update;
mod windows;

use std::error::Error;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, io};

use tauri::{AppHandle, DragDropEvent, Manager as _, RunEvent, WindowEvent};

use crate::parts::Parts;
use crate::recent::Shelf;
use crate::update::Offer;
use crate::windows::Desks;

type Fault = Box<dyn Error + Send + Sync>;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Nothing is left to report to when standard error is closed.
            drop(writeln!(io::stderr(), "{error}"));
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Fault> {
    let app = tauri::Builder::default()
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
        .invoke_handler(tauri::generate_handler![
            commands::about,
            commands::begin,
            commands::copy_words,
            commands::create,
            commands::example,
            commands::forget,
            commands::leave,
            commands::open,
            commands::pick,
            commands::update,
            commands::wear,
        ])
        .setup(|app| prepare(app.handle()).map_err(|error| -> Box<dyn Error> { error }))
        .build(tauri::generate_context!())?;
    app.run(|app, event| match event {
        // macOS leaves an app running without a window. A click on it in the Dock asks for one.
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { has_visible_windows: false, .. } => home::show(app),
        #[cfg(target_os = "macos")]
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::Exit => app.state::<Desks>().close_all(),
        _ => {}
    });
    Ok(())
}

/// Finds what the app needs, and shows the first window.
fn prepare(app: &AppHandle) -> Result<(), Fault> {
    app.manage(Parts::find(app)?);
    app.manage(Shelf::open(app.path().app_data_dir()?));
    app.manage(Desks::default());
    app.manage(Offer::default());
    menu::refresh(app)?;
    start(app, env::args().collect(), &env::current_dir()?);
    update::watch(app);
    Ok(())
}

/// Opens the movie that the app was started with, or its first window.
fn start(app: &AppHandle, words: Vec<String>, folder: &Path) {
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
