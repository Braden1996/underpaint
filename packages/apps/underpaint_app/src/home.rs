//! The first window: the movies, and how to begin.

use tauri::{AppHandle, Manager as _, Url, WebviewUrl};

use crate::{Fault, ask, pages, windows};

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
    let page = Url::parse(&format!("{}://localhost/index.html", pages::SCHEME))?;
    windows::dressed(app, LABEL, WebviewUrl::CustomProtocol(page))
        .title("Underpaint")
        .inner_size(1000.0, 660.0)
        .min_inner_size(760.0, 520.0)
        .center()
        .build()?;
    Ok(())
}

/// It makes room for the desk.
pub(crate) fn close(app: &AppHandle) -> Result<(), Fault> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.close()?;
    }
    Ok(())
}
