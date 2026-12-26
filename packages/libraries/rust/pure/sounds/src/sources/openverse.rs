//! [Openverse](https://openverse.org) searches Freesound for us. Freesound itself wants an account.

use serde::Deserialize;

use super::encoded;
use crate::find::{Found, Query, plain};
use crate::licence::{Licence, Terms, Use};

/// It counts the searches that are left today in this header.
pub const LEFT: &str = "x-ratelimit-available-anon_search";

#[derive(Deserialize)]
struct Answer {
    results: Vec<One>,
}

#[derive(Deserialize)]
struct One {
    id: String,
    title: Option<String>,
    creator: Option<String>,
    foreign_landing_url: Option<String>,
    url: Option<String>,
    license: String,
    license_version: Option<String>,
    license_url: Option<String>,
    /// Thousandths of a second.
    duration: Option<f32>,
    #[serde(default)]
    tags: Option<Vec<Tag>>,
}

#[derive(Deserialize)]
struct Tag {
    name: String,
}

/// The address of a search. It gives as many sounds as it can, because it allows only a few searches a day.
pub fn ask(query: &Query) -> String {
    let licences = if query.film == Use::Personal { "cc0,pdm,by,by-nc" } else { "cc0,pdm,by" };
    // "shortest" is under half a minute.
    let length = if query.longest.is_some_and(|most| most <= 30.0) { "&length=shortest" } else { "" };
    format!(
        "https://api.openverse.org/v1/audio/?q={}&license={licences}&source=freesound&page_size=20{length}",
        encoded(&query.words)
    )
}

/// What it found. A sound without a file or with terms that we do not know is left out.
pub fn read(answer: &[u8]) -> Result<Vec<Found>, String> {
    let answer: Answer = serde_json::from_slice(answer).map_err(|error| error.to_string())?;
    Ok(answer.results.into_iter().filter_map(found).collect())
}

fn found(one: One) -> Option<Found> {
    let terms = Terms::read(&one.license)?;
    let tags: Vec<String> = one.tags.unwrap_or_default().into_iter().map(|tag| tag.name).collect();
    Some(Found {
        id: format!("openverse:{}", one.id),
        title: plain(&one.title.unwrap_or_default()),
        author: plain(&one.creator.unwrap_or_else(|| "unknown".to_owned())),
        source: "Freesound".to_owned(),
        page: one.foreign_landing_url.unwrap_or_default(),
        file: one.url?,
        licence: Licence::new(terms, one.license_version.as_deref(), one.license_url.as_deref()),
        credit: None,
        seconds: one.duration.map(|thousandths| thousandths / 1000.0),
        words: plain(&tags.join(", ")),
        preview: true,
    })
}

#[cfg(test)]
mod tests {
    use super::{ask, read};
    use crate::find::Query;
    use crate::licence::{Terms, Use};

    /// The first sound of a real answer, of 26 December 2026.
    const ANSWER: &str = r#"{"result_count":240,"page_count":120,"page_size":2,"page":1,"results":[{
        "id":"df9fc02e-7a24-4169-85cc-bed6ab42a5f8","title":"01-29 Footsteps, Wood, Barefoot, Running 1.wav",
        "foreign_landing_url":"https://freesound.org/people/SpliceSound/sounds/369639",
        "url":"https://cdn.freesound.org/previews/369/369639_1480854-hq.mp3","creator":"SpliceSound","license":"cc0",
        "license_version":"1.0","license_url":"https://creativecommons.org/publicdomain/zero/1.0/","category":null,
        "tags":[{"name":"barefoot","accuracy":null},{"name":"wood","accuracy":null}],"duration":16436},
        {"id":"x","title":null,"creator":null,"foreign_landing_url":null,"url":null,"license":"cc0","license_version":null,
        "license_url":null,"duration":null,"tags":null}]}"#;

    #[test]
    fn a_real_answer_is_read() {
        let found = read(ANSWER.as_bytes()).unwrap();
        let [one] = found.as_slice() else { panic!("{found:?}") };
        assert_eq!((one.licence.terms, one.seconds, one.author.as_str()), (Terms::Cc0, Some(16.436), "SpliceSound"));
        assert_eq!(one.words, "barefoot, wood");
        assert!(one.preview && read(b"<html>").is_err());
    }

    #[test]
    fn it_is_asked_only_for_what_the_film_may_use() {
        let mut query = Query { words: "door creak".to_owned(), longest: Some(5.0), ..Query::default() };
        let asked = ask(&query);
        assert!(asked.contains("q=door%20creak&license=cc0,pdm,by&") && asked.ends_with("&length=shortest"), "{asked}");
        query.film = Use::Personal;
        assert!(ask(&query).contains("by-nc"));
    }
}
