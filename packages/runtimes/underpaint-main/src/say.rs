//! What the app says to a page: once before the page draws anything, and later when something changes. What it says is in
//! `underpaint_bridge`.

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use serde_json::json;
use tauri::WebviewWindow;
use underpaint_bridge::{Hello, Tell, Theme};

use crate::Fault;

/// What a window shows before its page has anything to show.
pub(crate) struct Before<'a> {
    pub title: &'a str,
    /// A small PNG of the film.
    pub glimpse: Option<&'a [u8]>,
}

/// Tells a page something. It needs no permission of the page, and one that does not listen yet misses it.
pub(crate) fn tell(window: &WebviewWindow, what: Tell) {
    let told = serde_json::to_string(&what).unwrap_or_default();
    // A window that is closing hears nothing.
    drop(window.eval(format!("dispatchEvent(new CustomEvent('underpaint', {{ detail: {told} }}))")));
}

/// A script that runs before any other in a page. The outline in `index.html` is made of what it leaves there. It also keeps
/// the room for the buttons of the window right, because it hears the app before the page does.
pub(crate) fn hello(theme: Theme, before: &Before<'_>) -> Result<String, Fault> {
    let hello = serde_json::to_string(&Hello { system: std::env::consts::OS.to_owned(), theme })?;
    // It becomes a string in CSS, where these would end it.
    let title: String = before.title.chars().filter(|sign| !sign.is_control() && !matches!(sign, '"' | '\\')).collect();
    let glimpse = before.glimpse.map_or_else(
        || "none".to_owned(),
        |picture| format!("url(data:image/png;base64,{})", BASE64_STANDARD.encode(picture)),
    );
    let look = json!({ "--title": format!("\"{title}\""), "--glimpse": glimpse });
    Ok(format!(
        "globalThis.underpaint = Object.freeze({hello});\n\
         {{ const page = document.documentElement;\n\
         Object.assign(page.dataset, globalThis.underpaint);\n\
         for (const [name, value] of Object.entries({look})) page.style.setProperty(name, value);\n\
         addEventListener('underpaint', ({{ detail }}) => {{\n\
         if (detail.tell === 'full') page.toggleAttribute('data-full', detail.full); }}); }}"
    ))
}

#[cfg(test)]
mod tests {
    use underpaint_bridge::Theme;

    use super::{Before, hello};

    #[test]
    fn a_page_is_told_its_theme() {
        let told = |title| hello(Theme::Light, &Before { title, glimpse: Some(b"png") }).unwrap();
        assert!(told("Gate").contains(r#""theme":"light""#) && told("Gate").contains("base64,cG5n"));
        assert!(told("a\"; }\\").contains(r#""--title":"\"a; }\"""#));
    }
}
