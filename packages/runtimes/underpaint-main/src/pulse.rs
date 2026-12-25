//! Knows which pages stand. A page says so itself, and one that never does, or that dies, gets help from the system: words,
//! another try, and a look for a newer version. None of it needs the page.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use tauri::{Manager as _, WebviewWindow};
use tauri_plugin_dialog::{DialogExt as _, MessageDialogButtons, MessageDialogKind};

use crate::{note, update, windows};

/// How long a page may take to stand. It says so before it has read any movie.
const PATIENCE: Duration = Duration::from_secs(20);

#[derive(Debug, Default)]
pub(crate) struct Pulses(Mutex<HashMap<String, Pulse>>);

#[derive(Debug, Default)]
struct Pulse {
    /// Counts the pages that this window loaded, so that nobody waits for an old one.
    page: u32,
    stands: bool,
    /// Whether its page died before, and was loaded again by itself.
    #[cfg_attr(not(target_os = "macos"), expect(dead_code, reason = "only macOS tells when a page dies"))]
    died: bool,
}

impl Pulses {
    fn all(&self) -> MutexGuard<'_, HashMap<String, Pulse>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A page is on its way.
    fn load(&self, label: &str) -> u32 {
        let mut all = self.all();
        let pulse = all.entry(label.to_owned()).or_default();
        pulse.page += 1;
        pulse.stands = false;
        pulse.page
    }

    /// The page of now stands, or says itself what is wrong with it.
    pub(crate) fn up(&self, label: &str) {
        if let Some(pulse) = self.all().get_mut(label) {
            pulse.stands = true;
        }
    }

    pub(crate) fn forget(&self, label: &str) {
        self.all().remove(label);
    }

    fn is_silent(&self, label: &str, page: u32) -> bool {
        self.all().get(label).is_some_and(|pulse| pulse.page == page && !pulse.stands)
    }

    /// Whether the page of a window may be loaded again without a question: once.
    #[cfg(target_os = "macos")]
    fn may_return(&self, label: &str) -> bool {
        self.all().get_mut(label).is_some_and(|pulse| !std::mem::replace(&mut pulse.died, true))
    }
}

/// Waits for the page that a window now loads, and steps in when it stays silent.
pub(crate) fn expect(window: &WebviewWindow) {
    let page = window.state::<Pulses>().load(window.label());
    let window = window.clone();
    thread::spawn(move || {
        thread::sleep(PATIENCE);
        if window.state::<Pulses>().is_silent(window.label(), page) {
            help(&window, "Its page did not start.");
        }
    });
}

/// The process behind a page is gone, and the window is empty.
#[cfg(target_os = "macos")]
pub(crate) fn died(window: &WebviewWindow) {
    note(&format!("the page of {} died", window.label()));
    if window.state::<Pulses>().may_return(window.label()) && window.reload().is_ok() {
        return;
    }
    let window = window.clone();
    thread::spawn(move || help(&window, "Its page stopped, and stopped again."));
}

/// Asks what to do with a window whose page cannot ask. It must not run on the main thread, which shows the question.
fn help(window: &WebviewWindow, why: &str) {
    note(&format!("{}: {why}", window.label()));
    // The window was hidden until its page came.
    drop(windows::front(window));
    update::rescue(window.app_handle());
    let ways = MessageDialogButtons::OkCancelCustom("Try Again".to_owned(), "Close".to_owned());
    let words = format!("{why} Your movie and its files are safe.");
    let again = window
        .dialog()
        .message(words)
        .parent(window)
        .title("This window did not open")
        .kind(MessageDialogKind::Error)
        .buttons(ways)
        .blocking_show();
    // A window that is gone already needs neither.
    drop(if again { windows::again(window) } else { window.close().map_err(Into::into) });
}

#[cfg(test)]
mod tests {
    use super::Pulses;

    #[test]
    fn only_the_page_of_now_can_be_silent() {
        let pulses = Pulses::default();
        let first = pulses.load("desk-0");
        assert!(pulses.is_silent("desk-0", first));
        let second = pulses.load("desk-0");
        assert!(!pulses.is_silent("desk-0", first) && pulses.is_silent("desk-0", second));
        pulses.up("desk-0");
        assert!(!pulses.is_silent("desk-0", second));
        let third = pulses.load("desk-0");
        assert!(pulses.is_silent("desk-0", third));
        pulses.forget("desk-0");
        assert!(!pulses.is_silent("desk-0", third));
    }
}
