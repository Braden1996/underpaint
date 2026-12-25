//! Every message between the desktop app and its pages.
//!
//! This is the only place that says what they are. The app reads and writes these types, and [`typescript`] prints them for
//! the pages, each with a check that a page makes of whatever arrives. The messages are JSON, because they are few and small.
//! What is large, such as the movement of a scene, comes from the `underpaint` command and never passes here.
//!
//! Each kind of page has asks of its own, so the app can give a page no more than it needs.

mod print;

use std::path::PathBuf;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use crate::print::typescript;

/// What a person wears on every window.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

/// What a page knows of its window before it draws anything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Hello {
    /// As Rust calls it: "macos", "windows", "linux".
    pub system: String,
    pub theme: Theme,
}

/// What any page may say.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(tag = "ask", rename_all = "camelCase", deny_unknown_fields)]
pub enum PageAsk {
    /// It stands. The app steps in when a page never says so.
    Up,
    /// Something in it broke, and it says so itself.
    Broke { words: String },
    /// Somebody wants to try once more. The app loads the page anew, from an address that no cache knows.
    Again,
    /// Somebody wants a newer version, perhaps because this one is broken.
    Update,
}

/// What the first window may ask for.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(tag = "ask", rename_all = "camelCase", deny_unknown_fields)]
pub enum HomeAsk {
    About,
    Open {
        folder: PathBuf,
    },
    /// Lets the person choose a folder.
    Pick,
    /// Makes a movie with a first scene.
    Create,
    Example,
    /// Takes a movie off the list. Its folder stays as it is.
    Forget {
        folder: PathBuf,
    },
    /// Puts the words for an agent on the clipboard.
    CopyWords,
    /// Installs the version that `About` offers.
    Install,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "answer", rename_all = "camelCase")]
pub enum HomeAnswer {
    About { about: About },
    Done,
}

/// What a window may ask for while its movie is on its way.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(tag = "ask", rename_all = "camelCase", deny_unknown_fields)]
pub enum OpeningAsk {
    /// Starts the movie of this window. `trusted` is the answer to `asks`.
    Begin { trusted: bool },
    /// Closes this window without its movie.
    Leave,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "answer", rename_all = "camelCase")]
pub enum OpeningAnswer {
    /// The window goes to the desk of its movie.
    Runs,
    /// Its scenes are programs, and nobody said yet that they may run.
    Asks,
    Done,
}

/// What the desk of a movie may ask for.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(tag = "ask", rename_all = "camelCase", deny_unknown_fields)]
pub enum DeskAsk {
    /// Remembers the theme, and puts it on the frame of the window.
    Wear { theme: Theme },
}

/// What the app says without being asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "tell", rename_all = "camelCase")]
pub enum Tell {
    /// The movies, or the version on offer, are others.
    Changed,
    /// Whether the window has the whole screen, where its buttons are gone.
    Full { full: bool },
}

/// What the first window shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct About {
    pub version: String,
    pub movies: Vec<Movie>,
    /// A newer version that can be installed.
    pub update: Option<String>,
}

/// A movie that was opened before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Movie {
    pub folder: PathBuf,
    pub title: String,
    pub scenes: usize,
    /// The file of its picture. A movie whose first scene never ran has none.
    pub poster: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::{HomeAsk, PageAsk, Tell, typescript};

    #[test]
    fn the_pages_have_the_types_of_now() {
        let there = include_str!("../../../../typescript/dom/bridge/src/messages.ts");
        // `sgt fix` breaks the lines anew.
        let bare = |text: &str| text.replace(|sign: char| sign.is_whitespace() || "|,;()".contains(sign), "");
        let hint = "run `cargo run -p underpaint_bridge --example types`, as CONTRIBUTING.md says, and then `sgt fix`";
        assert!(bare(there) == bare(&typescript()), "{hint}");
    }

    #[test]
    fn an_ask_that_nobody_knows_is_refused() {
        let ask = |text: &str| serde_json::from_str::<HomeAsk>(text);
        assert_eq!(ask(r#"{"ask":"open","folder":"gate"}"#).unwrap(), HomeAsk::Open { folder: "gate".into() });
        for wrong in [r#"{"ask":"wear","theme":"dark"}"#, r#"{"ask":"open"}"#, r#"{"ask":"open","folder":"a","as":1}"#]
        {
            ask(wrong).unwrap_err();
        }
        serde_json::from_str::<PageAsk>(r#"{"ask":"install"}"#).unwrap_err();
    }

    #[test]
    fn a_word_from_the_app_says_what_it_is() {
        assert_eq!(serde_json::to_string(&Tell::Full { full: true }).unwrap(), r#"{"tell":"full","full":true}"#);
    }
}
