//! New versions of the app, from the releases on GitHub. Each is signed, and the app installs no other.
//!
//! No page has a part in this. The app begins to look before it opens any window, asks with a window of the system, and
//! installs by itself. So a version whose pages are broken can still be left behind.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager as _, async_runtime};
use tauri_plugin_dialog::{DialogExt as _, MessageDialogButtons};
use tauri_plugin_updater::{Update, UpdaterExt as _};

use crate::windows::Desks;
use crate::{Fault, ask, home, menu, note};

/// Between two looks for a new version.
const PAUSE: Duration = Duration::from_hours(6);

/// The newer version that was found.
#[derive(Default)]
pub(crate) struct Offer {
    found: Mutex<Option<Update>>,
    /// Whether a page broke already, and the person was asked. Once is enough.
    rescued: AtomicBool,
}

impl Offer {
    pub(crate) fn version(&self) -> Option<String> {
        self.found.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|update| update.version.clone())
    }

    fn take(&self) -> Option<Update> {
        self.found.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn put(&self, update: Option<Update>) {
        *self.found.lock().unwrap_or_else(PoisonError::into_inner) = update;
    }
}

/// Only a release knows the key that updates are signed with. One that somebody built stays as it is.
fn has_key(app: &AppHandle) -> bool {
    let key = app.config().plugins.0.get("updater").and_then(|updater| updater.get("pubkey")?.as_str());
    key.is_some_and(|key| !key.is_empty())
}

/// Looks now and then, and tells the menu and the first window. It never stands in the way, and nothing ends it.
pub(crate) fn watch(app: &AppHandle) {
    if !has_key(app) {
        return;
    }
    let app = app.clone();
    thread::spawn(move || -> ! {
        loop {
            // Without a network there is nothing to say. A fault in one look must not end all others.
            let looked = catch_unwind(AssertUnwindSafe(|| async_runtime::block_on(find(&app))));
            if looked.is_ok_and(|found| found.is_ok_and(|version| version.is_some())) {
                // The next look tells again.
                drop(menu::refresh(&app));
                home::changed(&app);
            }
            thread::sleep(PAUSE);
        }
    });
}

/// Looks at once, because a page broke, and says nothing when there is no newer version.
pub(crate) fn rescue(app: &AppHandle) {
    if !has_key(app) || app.state::<Offer>().rescued.swap(true, Ordering::Relaxed) {
        return;
    }
    let app = app.clone();
    thread::spawn(move || match async_runtime::block_on(find(&app)) {
        Ok(Some(version)) => offer(&app, &version),
        Ok(None) => note("there is no newer version"),
        Err(error) => note(&format!("no version could be found: {error}")),
    });
}

/// Asks whether to install a version. It must not run on the main thread, which shows the question.
fn offer(app: &AppHandle, version: &str) {
    let ways = MessageDialogButtons::OkCancelCustom("Install and Restart".to_owned(), "Later".to_owned());
    let words = format!("Underpaint {version} is ready to install.");
    if app.dialog().message(words).title("A new version").buttons(ways).blocking_show() {
        install(app);
    }
}

async fn find(app: &AppHandle) -> Result<Option<String>, Fault> {
    let update = app.updater()?.check().await?;
    let offer = app.state::<Offer>();
    offer.put(update);
    Ok(offer.version())
}

/// Looks because somebody asked, so it always answers.
pub(crate) fn look(app: &AppHandle) {
    if !has_key(app) {
        ask::tell(app, "This copy does not update itself", &"It was built from the source and not from a release.");
        return;
    }
    let app = app.clone();
    thread::spawn(move || match async_runtime::block_on(find(&app)) {
        Err(error) => ask::tell(&app, "No version could be found", &error),
        Ok(None) => app.dialog().message("You have the newest version.").title("Underpaint").show(|_| {}),
        Ok(Some(version)) => offer(&app, &version),
    });
}

/// Installs the version that was found, and starts it.
pub(crate) fn install(app: &AppHandle) {
    let Some(update) = app.state::<Offer>().take() else { return };
    let app = app.clone();
    thread::spawn(move || {
        if let Err(error) = async_runtime::block_on(update.download_and_install(|_, _| {}, || {})) {
            ask::tell(&app, "The new version was not installed", &error);
            return;
        }
        app.state::<Desks>().close_all();
        app.restart();
    });
}
