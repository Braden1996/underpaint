//! [Incompetech](https://incompetech.com), the music of Kevin `MacLeod`. Its whole catalogue is one file, and it asks programs
//! to read that.

use serde::Deserialize;

use crate::find::{Found, plain};
use crate::licence::{Licence, Terms};

pub const CATALOGUE: &str = "https://incompetech.com/music/royalty-free/pieces.json";

#[derive(Deserialize)]
struct Piece {
    title: String,
    filename: String,
    length: Option<String>,
    instruments: Option<String>,
    bpm: Option<String>,
    description: Option<String>,
    feel: Option<String>,
    url: String,
    license: String,
    credit: Option<String>,
}

/// "00:05:07" as seconds.
fn seconds(length: &str) -> Option<f32> {
    length.split(':').try_fold(0.0, |sum, part| Some(sum * 60.0 + part.trim().parse::<f32>().ok()?))
}

/// Every piece of the catalogue.
pub fn read(catalogue: &[u8]) -> Result<Vec<Found>, String> {
    let pieces: Vec<Piece> = serde_json::from_slice(catalogue).map_err(|error| error.to_string())?;
    Ok(pieces.into_iter().filter_map(found).collect())
}

fn found(piece: Piece) -> Option<Found> {
    let (_, version) = piece.license.split_once("creativecommons.org/licenses/by/")?;
    let beats = piece.bpm.filter(|bpm| !bpm.is_empty()).map(|bpm| format!("{bpm} beats a minute"));
    let words = [piece.feel, piece.instruments, beats, piece.description];
    let words: Vec<String> = words.into_iter().flatten().collect();
    Some(Found {
        id: format!("incompetech:{}", piece.filename.trim_end_matches(".mp3")),
        title: plain(&piece.title),
        author: "Kevin MacLeod".to_owned(),
        source: "Incompetech".to_owned(),
        page: "https://incompetech.com/music/royalty-free/".to_owned(),
        file: piece.url,
        licence: Licence::new(Terms::By, Some(version.trim_end_matches('/')), Some(&piece.license)),
        credit: piece.credit.map(|credit| plain(&credit)),
        seconds: piece.length.as_deref().and_then(seconds),
        words: plain(&words.join(". ")),
        preview: false,
    })
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn a_real_piece_is_read() {
        let catalogue = r#"[{"title":"The Britons","filename":"The Britons.mp3","length":"00:05:07",
            "instruments":"Lute, Recorder, Drums, Flute, Guitar","genre":"22","bpm":"180",
            "description":"Tavern music like from the olden days.","feel":"Ren Faire, Medieval","uploaded":"2026-06-29",
            "isrc":"USUAN2600004","collection":null,"url":"https://incompetech.com/music/royalty-free/mp3-royaltyfree/The%20Britons.mp3",
            "license":"https://creativecommons.org/licenses/by/4.0/",
            "credit":"\"The Britons\" Kevin MacLeod (incompetech.com)\nLicensed under Creative Commons: By Attribution 4.0 License\nhttp://creativecommons.org/licenses/by/4.0/"},
            {"title":"x","filename":"x.mp3","length":null,"instruments":null,"bpm":null,"description":null,"feel":null,
            "url":"https://incompetech.com/x.mp3","license":"all rights reserved","credit":null}]"#;
        let found = read(catalogue.as_bytes()).unwrap();
        let [one] = found.as_slice() else { panic!("{found:?}") };
        assert_eq!((one.id.as_str(), one.seconds), ("incompetech:The Britons", Some(307.0)));
        assert_eq!(one.licence.name, "CC BY 4.0");
        assert!(one.words.contains("180 beats a minute"), "{}", one.words);
        assert!(one.credit.as_deref().is_some_and(|credit| !credit.contains('\n')));
    }
}
