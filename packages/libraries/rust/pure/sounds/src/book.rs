//! `sounds.json`: every sound that a movie took, from whom, and what that asks of the film.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::find::Found;
use crate::licence::{Licence, Use};
use crate::measure::Measured;

/// Every sound of a movie.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    /// What the film is for. A person says so, never an agent by itself.
    #[serde(default)]
    pub film: Use,
    #[serde(default)]
    pub sounds: Vec<Kept>,
}

/// A sound in the folder of a movie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kept {
    /// From the folder of the movie, with `/` on every system.
    pub file: String,
    pub id: String,
    pub title: String,
    pub author: String,
    pub page: String,
    pub licence: Licence,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<String>,
    /// SHA-256 of the file, so that the same recording is known again under another name.
    pub sha256: String,
    /// It is the smaller copy that a source gives without an account.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub preview: bool,
    pub measured: Measured,
}

/// A sound that keeps the film from being shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Wrong {
    pub file: String,
    pub message: String,
    pub fix: String,
}

impl Kept {
    pub fn new(found: Found, file: String, sha256: String, measured: Measured) -> Self {
        let Found { id, title, author, page, licence, credit, preview, .. } = found;
        Self { file, id, title, author, page, licence, credit, sha256, preview, measured }
    }

    /// The line for the end of the film, when the licence asks for one.
    fn line(&self) -> Option<String> {
        if !self.licence.terms.wants_credit() {
            return None;
        }
        let terms = self.licence.link.as_ref().map_or_else(String::new, |link| format!(", {link}"));
        let page = if self.page.is_empty() { String::new() } else { format!(" ({})", self.page) };
        let own = || format!("\"{}\" by {}{page}. {}{terms}", self.title, self.author, self.licence.name);
        Some(self.credit.clone().unwrap_or_else(own))
    }
}

impl Book {
    /// The same recording, whatever its file is called.
    pub fn same(&self, sha256: &str) -> Option<&Kept> {
        self.sounds.iter().find(|one| one.sha256 == sha256)
    }

    /// Writes a sound down. Another one with the same file name gives way.
    pub fn keep(&mut self, sound: Kept) {
        self.sounds.retain(|one| one.file != sound.file);
        self.sounds.push(sound);
        self.sounds.sort_by(|one, other| one.file.cmp(&other.file));
    }

    /// What has to stand in the credits, each line once.
    pub fn credits(&self) -> Vec<String> {
        self.sounds.iter().filter_map(Kept::line).collect::<BTreeSet<_>>().into_iter().collect()
    }

    /// Sounds of the book that this film may not use, and files that a scene plays and nobody wrote down.
    ///
    /// A movie that took no sound from here has no book. It says nothing about files that somebody put there by hand.
    pub fn wrong<'a>(&self, played: impl IntoIterator<Item = &'a str>) -> Vec<Wrong> {
        let mut wrong: Vec<Wrong> = (self.sounds.iter())
            .filter_map(|one| {
                let why = one.licence.terms.forbids(self.film)?;
                Some(Wrong {
                    file: one.file.clone(),
                    message: format!("the licence of \"{}\" is {}: {why}", one.title, one.licence.name),
                    fix: "take another sound in its place, and leave this one out of sounds.json".to_owned(),
                })
            })
            .collect();
        let plain = |file: &str| file.trim_start_matches("./").replace('\\', "/");
        let known: BTreeSet<String> = self.sounds.iter().map(|one| plain(&one.file)).collect();
        let played: BTreeSet<String> = played.into_iter().map(plain).collect();
        wrong.extend(played.difference(&known).map(|file| Wrong {
            file: file.clone(),
            message: "a scene plays it, and nobody wrote down where it is from".to_owned(),
            fix: format!(
                "`underpaint sounds add {file} <folder of the movie> --licence mine`, or the licence that it has"
            ),
        }));
        wrong
    }
}

#[cfg(test)]
mod tests {
    use super::{Book, Kept};
    use crate::licence::{Licence, Terms, Use};
    use crate::measure::Measured;

    fn kept(file: &str, terms: Terms) -> Kept {
        Kept {
            file: file.to_owned(),
            id: "test:1".to_owned(),
            title: "Door".to_owned(),
            author: "Ada".to_owned(),
            page: "https://example.org/door".to_owned(),
            licence: Licence::new(terms, Some("4.0"), Some("https://creativecommons.org/licenses/by/4.0/")),
            credit: None,
            sha256: file.to_owned(),
            preview: false,
            measured: Measured::default(),
        }
    }

    #[test]
    fn the_credits_name_whoever_wants_to_be_named_once() {
        let mut book = Book::default();
        for (file, terms) in [("a.mp3", Terms::By), ("b.mp3", Terms::By), ("c.mp3", Terms::Cc0)] {
            book.keep(kept(file, terms));
        }
        assert_eq!(
            book.credits(),
            ["\"Door\" by Ada (https://example.org/door). CC BY 4.0, https://creativecommons.org/licenses/by/4.0/"]
        );
    }

    #[test]
    fn a_film_that_begins_to_earn_money_is_stopped_and_so_is_an_unknown_file() {
        let mut book = Book { film: Use::Personal, sounds: vec![kept("sounds/a.mp3", Terms::ByNc)] };
        assert_eq!(book.wrong(["./sounds/a.mp3"]), []);
        book.film = Use::Any;
        let wrong = book.wrong(["sounds/a.mp3", "sounds/other.wav"]);
        assert_eq!(wrong.iter().map(|one| one.file.as_str()).collect::<Vec<_>>(), ["sounds/a.mp3", "sounds/other.wav"]);
        assert!(wrong[0].message.contains("earns money"));
    }
}
