//! [Wikimedia Commons](https://commons.wikimedia.org), the files of Wikipedia.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use super::encoded;
use crate::find::{Found, Query, plain};
use crate::licence::{Licence, Terms};

#[derive(Deserialize)]
struct Answer {
    /// It says "too busy" with the status of a good answer.
    error: Option<Wrong>,
    query: Option<Pages>,
}

#[derive(Deserialize)]
struct Wrong {
    info: String,
}

#[derive(Deserialize)]
struct Pages {
    #[serde(default)]
    pages: Vec<Page>,
}

#[derive(Deserialize)]
struct Page {
    pageid: u64,
    title: String,
    /// Where it stands among the answers. The pages themselves are in no order.
    index: Option<u32>,
    #[serde(default)]
    imageinfo: Vec<File>,
}

#[derive(Deserialize)]
struct File {
    url: String,
    descriptionurl: Option<String>,
    duration: Option<f32>,
    #[serde(default)]
    extmetadata: BTreeMap<String, Told>,
}

#[derive(Deserialize)]
struct Told {
    value: Value,
}

impl File {
    fn told(&self, name: &str) -> Option<String> {
        let text = plain(self.extmetadata.get(name)?.value.as_str()?);
        Some(text).filter(|text| !text.is_empty())
    }
}

/// The address of a search. It gives many, because most of them bind the whole film or are words that somebody says.
pub fn ask(query: &Query) -> String {
    format!(
        "https://commons.wikimedia.org/w/api.php?action=query&format=json&formatversion=2&generator=search\
         &gsrnamespace=6&gsrlimit=50&gsrsearch={}&prop=imageinfo&iiprop=url%7Csize%7Cextmetadata&iiextmetadatafilter=\
         LicenseShortName%7CLicense%7CLicenseUrl%7CArtist%7CImageDescription",
        encoded(&format!("{} filetype:audio -intitle:LL-Q", query.words))
    )
}

/// Whether it is a single word, said for a dictionary, or notes without any sound.
fn no_sound(title: &str, about: &str) -> bool {
    let (title, about) = (title.to_lowercase(), about.to_lowercase());
    let word = ["pronunciation", "audio file for the", "lingua libre", "발음"].iter().any(|sign| about.contains(sign));
    word || title.starts_with("ll-q") || [".mid", ".midi"].iter().any(|end| title.ends_with(end))
}

/// What it found. A file with terms that we do not know is left out.
pub fn read(answer: &[u8]) -> Result<Vec<Found>, String> {
    let answer: Answer = serde_json::from_slice(answer).map_err(|error| error.to_string())?;
    if let Some(wrong) = answer.error {
        return Err(plain(&wrong.info));
    }
    // Nothing found is an answer without pages.
    let mut pages = answer.query.map_or_else(Vec::new, |query| query.pages);
    pages.sort_by_key(|page| page.index);
    Ok(pages.into_iter().filter_map(found).collect())
}

fn found(page: Page) -> Option<Found> {
    let file = page.imageinfo.into_iter().next()?;
    let terms = Terms::read(&file.told("License")?)?;
    let short = file.told("LicenseShortName").unwrap_or_default();
    let version = short.split(' ').find(|word| word.starts_with(|sign: char| sign.is_ascii_digit()));
    let title = page.title.trim_start_matches("File:");
    let about = file.told("ImageDescription").unwrap_or_default();
    if no_sound(title, &about) {
        return None;
    }
    let title = title.rsplit_once('.').map_or(title, |(name, _)| name);
    Some(Found {
        id: format!("commons:{}", page.pageid),
        title: plain(title),
        author: file.told("Artist").unwrap_or_else(|| "unknown".to_owned()),
        source: "Wikimedia Commons".to_owned(),
        page: file.descriptionurl.clone().unwrap_or_default(),
        licence: Licence::new(terms, version, file.told("LicenseUrl").as_deref()),
        credit: None,
        seconds: file.duration,
        words: about,
        // What follows the question mark only counts visitors.
        file: file.url.split('?').next().unwrap_or_default().to_owned(),
        preview: false,
    })
}

#[cfg(test)]
mod tests {
    use super::read;
    use crate::licence::Terms;

    /// Cut from a real answer of 26 December 2026.
    const ANSWER: &str = r#"{"batchcomplete":true,"query":{"pages":[
        {"pageid":81069393,"ns":6,"title":"File:Thunder.wav","index":2,"imageinfo":[{"size":6190364,"duration":35.05,
        "url":"https://upload.wikimedia.org/wikipedia/commons/1/1b/Thunder.wav?utm_source=commons.wikimedia.org",
        "descriptionurl":"https://commons.wikimedia.org/wiki/File:Thunder.wav","extmetadata":{
        "ImageDescription":{"value":"Recording of thunder in Bengaluru.","source":"commons-desc-page"},
        "Artist":{"value":"<bdi>Subhashish Panigrahi</bdi>"},"LicenseShortName":{"value":"CC BY-SA 4.0","hidden":""},
        "LicenseUrl":{"value":"https://creativecommons.org/licenses/by-sa/4.0"},"License":{"value":"cc-by-sa-4.0"}}}]},
        {"pageid":7,"title":"File:Rain (1).ogg","index":1,"imageinfo":[{"duration":44.96,
        "url":"https://upload.wikimedia.org/a/Rain.ogg","descriptionurl":"https://commons.wikimedia.org/wiki/File:Rain_(1).ogg",
        "extmetadata":{"License":{"value":"pd"},"Artist":{"value":"ezwa"}}}]},
        {"pageid":8,"title":"File:LL-Q1860 (eng)-Knites-Door creaks.wav","index":3,"imageinfo":[{"duration":0.96,
        "url":"https://upload.wikimedia.org/b.wav","extmetadata":{"License":{"value":"cc0"}}}]},
        {"pageid":9,"title":"File:Webern tone row.mid","index":4,"imageinfo":[{"duration":12,
        "url":"https://upload.wikimedia.org/c.mid","extmetadata":{"License":{"value":"pd"}}}]}]}}"#;

    #[test]
    fn a_real_answer_is_read_in_its_order_without_spoken_words() {
        let found = read(ANSWER.as_bytes()).unwrap();
        assert_eq!(found.iter().map(|one| one.id.as_str()).collect::<Vec<_>>(), ["commons:7", "commons:81069393"]);
        let thunder = &found[1];
        assert_eq!((thunder.author.as_str(), thunder.licence.terms), ("Subhashish Panigrahi", Terms::BySa));
        assert_eq!(thunder.licence.name, "CC BY-SA 4.0");
        assert!(thunder.file.ends_with("Thunder.wav"), "{}", thunder.file);
    }

    #[test]
    fn too_busy_is_a_fault_and_nothing_found_is_not() {
        let busy = r#"{"error":{"code":"cirrussearch-too-busy-error","info":"Search is currently too busy."}}"#;
        assert_eq!(read(busy.as_bytes()).unwrap_err(), "Search is currently too busy.");
        assert_eq!(read(br#"{"batchcomplete":true}"#).unwrap(), []);
    }
}
