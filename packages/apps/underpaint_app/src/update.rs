//! New versions of the app, from the releases on GitHub. Each is signed, and the app installs no other.

use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter as _, Manager as _, async_runtime};
use tauri_plugin_dialog::{DialogExt as _, MessageDialogButtons};
use tauri_plugin_updater::{Update, UpdaterExt as _};

use crate::windows::Desks;
use crate::{Fault, ask, home};

/// Between two looks for a new version.
const PAUSE: Duration = Duration::from_hours(6);

/// The newer version that was found.
#[derive(Default)]
pub(crate) struct Offer(Mutex<Option<Update>>);

impl Offer {
    pub(crate) fn version(&self) -> Option<String> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|update| update.version.clone())
    }

    fn take(&self) -> Option<Update> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn put(&self, update: Option<Update>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = update;
    }
}

/// Only a release knows the key that updates are signed with. One that somebody built stays as it is.
fn has_key(app: &AppHandle) -> bool {
    let key = app.config().plugins.0.get("updater").and_then(|updater| updater.get("pubkey")?.as_str());
    key.is_some_and(|key| !key.is_empty())
}

/// Looks now and then, and tells the first window. It never stands in the way.
pub(crate) fn watch(app: &AppHandle) {
    if !has_key(app) {
        return;
    }
    let app = app.clone();
    thread::spawn(move || -> ! {
        loop {
            // Without a network there is nothing to say.
            if async_runtime::block_on(find(&app)).is_ok_and(|version| version.is_some()) {
                drop(app.emit_to(home::LABEL, "movies", ()));
            }
            thread::sleep(PAUSE);
        }
    });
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
        Ok(Some(version)) => {
            let install = MessageDialogButtons::OkCancelCustom("Install and Restart".to_owned(), "Later".to_owned());
            let words = format!("Underpaint {version} is here..");
            if app.dialog().message(words).title("A new version").buttons(install).blocking_show() {
                self::install(&app);
            }
        }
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
