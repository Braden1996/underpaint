//! The menus of the system. They hold what a person expects there, and nothing that only they can do.

use std::path::PathBuf;

use tauri::menu::{Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Manager as _, Wry};
use tauri_plugin_opener::OpenerExt as _;

use crate::recent::Shelf;
use crate::update::Offer;
use crate::windows::Desks;
use crate::{Fault, ask, home, update};

/// Movies in the menu. The first window shows all of them.
const MOST: usize = 10;
const RECENT: &str = "recent:";
const GUIDE: &str = "https://github.com/Braden1996/underpaint#readme";
const FAULTS: &str = "https://github.com/Braden1996/underpaint/issues";

pub(crate) fn menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, name: &str, key: &str| MenuItemBuilder::with_id(id, name).accelerator(key).build(app);
    // The shelf is there a moment after the first menu.
    let movies = app.try_state::<Shelf>().map_or_default(|shelf| shelf.movies());
    let found = app.try_state::<Offer>().and_then(|offer| offer.version());
    let newer = found.map_or_else(|| "Check for Updates…".to_owned(), |version| format!("Install Version {version}…"));
    let mut recent = SubmenuBuilder::new(app, "Open Recent").enabled(!movies.is_empty());
    for movie in movies.iter().take(MOST) {
        recent = recent.text(format!("{RECENT}{}", movie.folder.display()), &movie.title);
    }
    let file = SubmenuBuilder::new(app, "File")
        .item(&item("new", "New Movie…", "CmdOrCtrl+N")?)
        .item(&item("open", "Open…", "CmdOrCtrl+O")?)
        .item(&recent.build()?)
        .separator()
        .item(&item("home", "All Movies", "CmdOrCtrl+Shift+O")?)
        .separator()
        .close_window();
    #[cfg(not(target_os = "macos"))]
    let file = file.quit();
    let edit = SubmenuBuilder::new(app, "Edit").undo().redo().separator().cut().copy().paste().select_all().build()?;
    let view = SubmenuBuilder::new(app, "View").fullscreen().build()?;
    let window = SubmenuBuilder::new(app, "Window").minimize().maximize().build()?;
    let help = SubmenuBuilder::new(app, "Help").text("guide", "Read the Guide").text("faults", "Report a Fault");
    #[cfg(not(target_os = "macos"))]
    let help = help.separator().text("update", newer);
    let all = MenuBuilder::new(app);
    #[cfg(target_os = "macos")]
    let all = all.item(
        &SubmenuBuilder::new(app, "Underpaint")
            .about(None)
            .text("update", newer)
            .separator()
            .services()
            .separator()
            .hide()
            .hide_others()
            .show_all()
            .separator()
            // The one of the system does nothing while a window shows a question.
            .item(&item("quit", "Quit Underpaint", "Cmd+Q")?)
            .build()?,
    );
    all.item(&file.build()?).item(&edit).item(&view).item(&window).item(&help.build()?).build()
}

/// Puts the movies of now into the menu.
pub(crate) fn refresh(app: &AppHandle) -> Result<(), Fault> {
    app.set_menu(menu(app)?)?;
    Ok(())
}

pub(crate) fn chosen(app: &AppHandle, id: &str) {
    // An app whose parts are missing can still look for a whole one.
    if !matches!(id, "update" | "quit") && app.try_state::<Desks>().is_none() {
        return;
    }
    match id {
        "new" => ask::create(app),
        "open" => ask::pick(app),
        "home" => home::show(app),
        "update" => update::look(app),
        "quit" => app.exit(0),
        "guide" => browse(app, GUIDE),
        "faults" => browse(app, FAULTS),
        _ => {
            if let Some(folder) = id.strip_prefix(RECENT) {
                ask::open(app, PathBuf::from(folder));
            }
        }
    }
}

fn browse(app: &AppHandle, page: &str) {
    if let Err(error) = app.opener().open_url(page, None::<&str>) {
        ask::tell(app, "The page did not open", &error);
    }
}
