//! How long `underpaint open` runs.

/// How long the desk runs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Runs {
    /// Until somebody stops it.
    On,
    /// Until its standard input closes, which also happens when the program that started it dies.
    Leashed,
}

impl Runs {
    /// The folder of the page and how long the desk runs, from the words after the path. The desktop app says both.
    pub(crate) fn read<'a>(words: &[&'a str]) -> Option<(Option<&'a str>, Self)> {
        match words {
            [] => Some((None, Self::On)),
            ["--app", app] => Some((Some(app), Self::On)),
            ["--app", app, "--leashed"] => Some((Some(app), Self::Leashed)),
            _ => None,
        }
    }
}
