//! What a page can ask the app to do. `capabilities` says which window may ask for what.

#![expect(clippy::needless_pass_by_value, reason = "Tauri hands every argument over")]

use std::env;
use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_clipboard_manager::ClipboardExt as _;

use crate::parts::Parts;
use crate::recent::{Recent, Shelf, Theme};
use crate::update::{self, Offer};
use crate::windows::Began;
use crate::{Fault, ask, menu, windows};

/// What the first page shows.
#[derive(Debug, Serialize)]
pub(crate) struct About {
    version: String,
    movies: Vec<Recent>,
    /// The version that can be installed, when there is a newer one.
    update: Option<String>,
}

type Answer<What> = Result<What, String>;

fn words(error: Fault) -> String {
    error.to_string()
}

#[tauri::command(async)]
pub(crate) fn about(app: AppHandle, shelf: State<'_, Shelf>, offer: State<'_, Offer>) -> About {
    About { version: app.package_info().version.to_string(), movies: shelf.movies(), update: offer.version() }
}

#[tauri::command(async)]
pub(crate) fn open(app: AppHandle, folder: PathBuf) {
    ask::open(&app, folder);
}

/// Starts the movie of a window that waits for it. The page asks, so that it is there to say what went wrong, and can ask again.
#[tauri::command(async)]
pub(crate) fn begin(window: WebviewWindow, trusted: bool) -> Answer<Began> {
    windows::begin(&window, trusted).map_err(words)
}

#[tauri::command(async)]
pub(crate) fn leave(window: WebviewWindow) -> Answer<()> {
    windows::leave(&window).map_err(words)
}

#[tauri::command(async)]
pub(crate) fn pick(app: AppHandle) {
    ask::pick(&app);
}

#[tauri::command(async)]
pub(crate) fn create(app: AppHandle) {
    ask::create(&app);
}

#[tauri::command(async)]
pub(crate) fn example(app: AppHandle) {
    ask::example(&app);
}

#[tauri::command(async)]
pub(crate) fn forget(app: AppHandle, shelf: State<'_, Shelf>, folder: PathBuf) -> Answer<()> {
    shelf.forget(&folder).and_then(|()| menu::refresh(&app)).map_err(words)
}

#[tauri::command(async)]
pub(crate) fn update(app: AppHandle) {
    update::install(&app);
}

/// Remembers the theme, and puts it on the frame of every window.
#[tauri::command(async)]
pub(crate) fn wear(window: WebviewWindow, shelf: State<'_, Shelf>, theme: Theme) -> Answer<()> {
    shelf.wear(theme).map_err(words)?;
    window.set_theme(Some(windows::native(theme))).map_err(|error| error.to_string())
}

/// Puts the words for an agent on the clipboard.
#[tauri::command(async)]
pub(crate) fn copy_words(app: AppHandle, parts: State<'_, Parts>) -> Answer<()> {
    // An AppImage lies in a folder that is gone once the app is closed.
    let lasts = env::var_os("APPIMAGE").is_none();
    let words = for_agent(lasts.then_some(parts.command.as_path()));
    app.clipboard().write_text(words).map_err(|error| error.to_string())
}

fn for_agent(command: Option<&Path>) -> String {
    let command = command.map_or_else(
        || "Install the `underpaint` command from https://github.com/Braden1996/underpaint/releases.".to_owned(),
        |command| format!("The command is at \"{}\". Run it by that path.", command.display()),
    );
    format!(
        "Plan this film with Underpaint, a compiler for shots. You write scenes, it checks them, and I watch.\n\n\
         {command}\n\n\
         First read https://raw.githubusercontent.com/Braden1996/underpaint/main/README.agents.md. It has the format and \
         the working loop. Keep all scenes of the film in one folder, and tell me its path as soon as the first scene is \
         there: I open it in the Underpaint app, which follows every change. Ask me before you pay for any video."
    )
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::for_agent;

    #[test]
    fn an_agent_is_told_where_the_command_is() {
        assert!(for_agent(Some(Path::new("/Apps/My Apps/underpaint"))).contains("at \"/Apps/My Apps/underpaint\""));
        assert!(for_agent(None).contains("releases"));
    }
}
