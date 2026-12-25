//! The first window: the movies, and how to begin.

use tauri::{AppHandle, Manager as _, WindowEvent};
use underpaint_bridge::Tell;

use crate::pulse::Pulses;
use crate::say::{self, Before};
use crate::{Fault, ask, windows};

pub(crate) const LABEL: &str = "home";

/// Shows it, or brings it to the front.
pub(crate) fn show(app: &AppHandle) {
    if let Err(error) = open(app) {
        ask::tell(app, "The first window did not open", &error);
    }
}

fn open(app: &AppHandle) -> Result<(), Fault> {
    if let Some(window) = app.get_webview_window(LABEL) {
        return windows::front(&window);
    }
    let window = windows::dressed(app, LABEL, "home", &Before { title: "Underpaint", glimpse: None })?
        .title("Underpaint")
        .inner_size(1000.0, 660.0)
        .min_inner_size(760.0, 520.0)
        .center()
        .build()?;
    let closed = window.clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            closed.state::<Pulses>().forget(LABEL);
        }
    });
    Ok(())
}

/// It makes room for the desk.
pub(crate) fn close(app: &AppHandle) -> Result<(), Fault> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.close()?;
    }
    Ok(())
}

/// Tells it that the movies, or the version on offer, are others.
pub(crate) fn changed(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        say::tell(&window, Tell::Changed);
    }
}
