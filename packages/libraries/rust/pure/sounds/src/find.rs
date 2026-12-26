//! What somebody looks for, and what was found.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::licence::{Licence, Use};

/// The longest text that we keep of what a stranger wrote.
const LONGEST: usize = 240;

/// A sound of something, or music.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Effect,
    Music,
}

/// What somebody looks for.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Query {
    pub words: String,
    pub kind: Kind,
    /// Seconds.
    pub shortest: Option<f32>,
    pub longest: Option<f32>,
    pub film: Use,
}

/// One sound at its source. Every word of it was written by a stranger.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Found {
    /// "openverse:df9fc02e", the same each time.
    pub id: String,
    pub title: String,
    pub author: String,
    pub source: String,
    /// Where a person can read about it.
    pub page: String,
    /// Where its file is: an address, or a path on this computer.
    pub file: String,
    pub licence: Licence,
    /// The line that its maker asks for, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f32>,
    /// Tags, instruments, moods and what was said about it.
    pub words: String,
    /// Only a smaller copy can be had without an account.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub preview: bool,
}

/// The words of a stranger in one short line, without signs that a terminal obeys.
pub(crate) fn plain(text: &str) -> String {
    let mut inside = false;
    let kept = text.chars().filter(|sign| {
        inside = (inside || *sign == '<') && *sign != '>';
        !inside && *sign != '>'
    });
    let kept: String = kept.map(|sign| if sign.is_control() { ' ' } else { sign }).collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(LONGEST).collect()
}

/// A word without the endings that make "door" and "doors", or "creak" and "creaking", two words.
fn root(word: &str) -> String {
    let word = word.to_lowercase();
    let cut = ["ing", "es", "ed", "s"].into_iter().find_map(|end| word.strip_suffix(end).filter(|rest| rest.len() > 2));
    cut.unwrap_or(&word).to_owned()
}

fn roots(text: &str) -> Vec<String> {
    text.split(|sign: char| !sign.is_alphanumeric()).filter(|word| word.len() > 1).map(root).collect()
}

impl Found {
    /// How much of what somebody asked for its title and its words say, from 0 to 1. The title of an effect says what it
    /// is, so it counts more. The title of music is only a name: a "Dark Waltz" may be cheerful.
    pub fn fits(&self, query: &Query) -> f32 {
        let wanted = roots(&query.words);
        let (named, told) = if query.kind == Kind::Music { (0.5, 1.0) } else { (1.0, 0.7) };
        let (title, about) = (roots(&self.title), roots(&self.words));
        let said = |word: &String| {
            let named = if title.contains(word) { named } else { 0.0_f32 };
            named.max(if about.contains(word) { told } else { 0.0 })
        };
        #[expect(clippy::cast_precision_loss, reason = "somebody asks for a few words")]
        let many = wanted.len().max(1) as f32;
        wanted.iter().map(said).sum::<f32>() / many
    }

    /// Whether the film may have it, and it is as long as somebody asked.
    pub(crate) fn passes(&self, query: &Query) -> bool {
        let long = self.seconds.is_none_or(|seconds| {
            query.shortest.is_none_or(|least| seconds >= least) && query.longest.is_none_or(|most| seconds <= most)
        });
        long && self.licence.terms.forbids(query.film).is_none()
    }
}

/// Everything that the film may use, with what fits the words best first. Within one fit the order of the source stays.
pub fn best(query: &Query, found: Vec<Found>) -> Vec<Found> {
    let mut fit: Vec<(f32, Found)> =
        found.into_iter().filter(|one| one.passes(query)).map(|one| (one.fits(query), one)).collect();
    fit.sort_by(|(one, _), (other, _)| other.total_cmp(one));
    fit.into_iter().map(|(_, one)| one).collect()
}

#[cfg(test)]
mod tests {
    use super::{Found, Kind, Query, best, plain};
    use crate::licence::{Licence, Terms, Use};

    fn sound(title: &str, words: &str, terms: Terms, seconds: f32) -> Found {
        Found {
            id: format!("test:{title}"),
            title: title.to_owned(),
            author: "Ada".to_owned(),
            source: "test".to_owned(),
            page: String::new(),
            file: String::new(),
            licence: Licence::new(terms, None, None),
            credit: None,
            seconds: Some(seconds),
            words: words.to_owned(),
            preview: false,
        }
    }

    #[test]
    fn what_fits_comes_first_and_what_is_forbidden_never_comes() {
        let query = Query { words: "door creaking".to_owned(), longest: Some(10.0), ..Query::default() };
        let all = vec![
            sound("Door", "wood", Terms::Cc0, 2.0),
            sound("Old doors", "creak hinge", Terms::By, 3.0),
            sound("Creaky door creaks", "", Terms::ByNc, 3.0),
            sound("Door creak, long", "", Terms::Cc0, 30.0),
        ];
        let names = |film| {
            let query = Query { film, ..query.clone() };
            best(&query, all.clone()).into_iter().map(|one| one.title).collect::<Vec<_>>()
        };
        assert_eq!(names(Use::Any), ["Old doors", "Door"]);
        assert_eq!(names(Use::Personal), ["Creaky door creaks", "Old doors", "Door"]);
    }

    #[test]
    fn music_is_what_it_feels_like_and_not_what_it_is_called() {
        let query = Query { words: "dark cello".to_owned(), kind: Kind::Music, ..Query::default() };
        let all = vec![
            sound("Grand Dark Waltz", "Relaxed, Calming. Piano, Cellos", Terms::By, 385.0),
            sound("Hopes", "Dark, Somber. Piano, Cello", Terms::By, 210.0),
        ];
        assert_eq!(best(&query, all)[0].title, "Hopes");
    }

    #[test]
    fn the_words_of_a_stranger_are_one_plain_line() {
        assert_eq!(plain("<a href='x'>A\u{1b}[31m door</a>\n  creaks"), "A [31m door creaks");
        assert_eq!(plain(&"x".repeat(999)).len(), 240);
    }
}
