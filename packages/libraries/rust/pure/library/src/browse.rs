//! The whole library as a page shows it: every entry with its versions, what the scenes take that is not in it yet, and
//! where and when each scene happens.

use serde::Serialize;
use underpaint_schema::{Entry, Kind, Movie, Reference, Setting, Shows, Style};

use crate::{Name, Want, setting, style};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Browsed {
    /// That of the whole movie.
    pub style: Style,
    /// One for each scene, in the order of the movie.
    pub places: Vec<Place>,
    /// Whoever and whatever still needs the most useful picture comes first.
    pub items: Vec<Item>,
}

/// Where and when a scene happens, with everything that its sequence says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    pub scene: String,
    /// The sequence that it belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence: Option<String>,
    pub setting: Setting,
    /// Only when it is another one than that of the movie.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

/// Somebody or something.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Item {
    pub id: String,
    pub kind: Kind,
    /// Whether the library has it. Without that, only the scenes know it.
    pub known: bool,
    /// Whether anybody says how it looks.
    pub described: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    pub keep: Vec<String>,
    pub avoid: Vec<String>,
    /// The pictures that hold for every version.
    pub pictures: Vec<Reference>,
    pub ways: Vec<Way>,
}

/// One version of it, or itself when it has none.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Way {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    pub pictures: Vec<Reference>,
    /// The pictures that the scenes ask for and that nobody has chosen yet.
    pub missing: Vec<Shows>,
    /// Seconds in the picture.
    pub seconds: f32,
    /// Where the scenes have it. Nothing stands here when no camera sees it.
    pub names: Vec<Name>,
}

/// Puts the library together with what the scenes ask of it. `files` are the scenes in their order.
pub fn browse(movie: &Movie, files: &[String], wants: &[Want]) -> Browsed {
    let whole = movie.style.clone().unwrap_or_default();
    let places = files.iter().map(|file| {
        let own = style(movie, file);
        let inside = movie.sequences.iter().find(|one| one.scenes.iter().any(|placed| placed.file() == file));
        Place {
            scene: file.clone(),
            sequence: inside.map(|one| one.id.clone()),
            setting: setting(movie, file),
            style: (own != whole).then_some(own),
        }
    });
    let mut items: Vec<Item> = Vec::new();
    for want in wants {
        let id = want.of.split('/').next().unwrap_or(&want.of);
        if items.iter().any(|item| item.id == id && item.known == want.known) {
            continue;
        }
        let entry = movie.library.iter().find(|entry| want.known && entry.id == id);
        items.push(entry.map_or_else(|| stranger(want), |entry| item(entry, wants)));
    }
    // Nobody has filmed these yet.
    for entry in &movie.library {
        if !items.iter().any(|item| item.known && item.id == entry.id) {
            items.push(item(entry, wants));
        }
    }
    Browsed { places: places.collect(), style: whole, items }
}

fn item(entry: &Entry, wants: &[Want]) -> Item {
    let way = |version: Option<&str>, look: Option<&str>, pictures: &[Reference]| {
        let of = version.map_or_else(|| entry.id.clone(), |version| format!("{}/{version}", entry.id));
        let want = wants.iter().find(|want| want.known && want.of == of);
        Way {
            version: version.map(str::to_owned),
            look: look.map(str::to_owned),
            pictures: pictures.to_vec(),
            missing: want.map_or_default(|want| want.missing.clone()),
            seconds: want.map_or(0.0, |want| want.seconds),
            names: want.map_or_default(|want| want.names.clone()),
        }
    };
    let plain = way(None, None, &[]);
    let versions = entry.versions.iter().map(|(name, one)| way(Some(name), Some(&one.look), &one.pictures));
    let mut ways: Vec<Way> = versions.collect();
    if ways.is_empty() || !plain.names.is_empty() {
        ways.insert(0, plain);
    }
    Item {
        id: entry.id.clone(),
        kind: entry.kind,
        known: true,
        described: true,
        look: Some(entry.look.clone()),
        keep: entry.keep.clone(),
        avoid: entry.avoid.clone(),
        pictures: entry.pictures.clone(),
        ways,
    }
}

/// Somebody whom only the scenes know.
fn stranger(want: &Want) -> Item {
    let way = Way {
        version: None,
        look: None,
        pictures: Vec::new(),
        missing: want.missing.clone(),
        seconds: want.seconds,
        names: want.names.clone(),
    };
    Item {
        id: want.of.clone(),
        kind: want.kind,
        known: false,
        described: want.described,
        look: None,
        keep: Vec::new(),
        avoid: Vec::new(),
        pictures: Vec::new(),
        ways: vec![way],
    }
}

/// Every picture that the movie names, for whoever has to find or to move their files.
pub fn references(movie: &mut Movie) -> impl Iterator<Item = &mut Reference> {
    let Movie { style, library, sequences, scenes, .. } = movie;
    let inside = sequences.iter_mut().flat_map(|one| {
        let own = one.scenes.iter_mut().flat_map(placed);
        let setting = one.setting.iter_mut().flat_map(|setting| &mut setting.pictures);
        own.chain(setting).chain(one.style.iter_mut().flat_map(|style| &mut style.pictures))
    });
    let entries = library.iter_mut().flat_map(|entry| {
        let versions = entry.versions.values_mut().flat_map(|version| &mut version.pictures);
        entry.pictures.iter_mut().chain(versions)
    });
    let alone = scenes.iter_mut().flatten().flat_map(placed);
    style.iter_mut().flat_map(|style| &mut style.pictures).chain(entries).chain(inside).chain(alone)
}

fn placed(placed: &mut underpaint_schema::Placed) -> impl Iterator<Item = &mut Reference> {
    let own = match placed {
        underpaint_schema::Placed::File(_) => None,
        underpaint_schema::Placed::Own(own) => Some(own.as_mut()),
    };
    own.into_iter().flat_map(|own| {
        let setting = own.setting.iter_mut().flat_map(|setting| &mut setting.pictures);
        setting.chain(own.style.iter_mut().flat_map(|style| &mut style.pictures))
    })
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Movie, from_json};

    use super::{browse, references};
    use crate::wants;

    const MOVIE: &str = r#"{
        "style": { "medium": "Live action", "pictures": [{ "file": "style.jpg", "shows": "frame" }] },
        "library": [
            { "id": "osric", "kind": "character", "look": "A smith", "pictures": [{ "file": "face.jpg", "shows": "face", "chosen": true }],
              "versions": { "work": { "look": "An apron" }, "sunday": { "look": "A coat", "pictures": [{ "file": "coat.jpg", "shows": "whole" }] } } },
            { "id": "church", "kind": "set", "look": "A small church" }
        ],
        "sequences": [{ "id": "night", "setting": { "hour": "Midnight", "pictures": [{ "file": "sky.jpg", "shows": "sky" }] },
            "scenes": [{ "file": "letter", "style": { "light": "One candle" }, "setting": { "weather": "Rain" } }] }]
    }"#;

    #[test]
    fn a_page_gets_versions_strangers_and_places() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        for person in scene.cast.iter_mut().filter(|person| person.id == "osric") {
            person.is = Some("osric/work".to_owned());
        }
        let movie: Movie = serde_json::from_str(MOVIE).unwrap();
        let page = browse(&movie, &["letter".to_owned()], &wants(&movie, &[("letter", &scene)]));
        let osric = page.items.iter().find(|item| item.id == "osric").unwrap();
        let filmed: Vec<_> = osric.ways.iter().map(|way| (way.version.as_deref().unwrap(), way.names.len())).collect();
        assert_eq!(filmed, [("sunday", 0), ("work", 1)]);
        assert!(page.items.iter().any(|item| !item.known), "the others of the scene are there too");
        assert!(page.items.iter().any(|item| item.id == "church" && item.ways[0].names.is_empty()));
        let [place] = page.places.as_slice() else { panic!("one scene") };
        assert_eq!((place.setting.hour.as_deref(), place.setting.weather.as_deref()), (Some("Midnight"), Some("Rain")));
        assert_eq!(place.style.as_ref().unwrap().medium.as_deref(), Some("Live action"));
    }

    #[test]
    fn every_picture_of_a_movie_is_found() {
        let mut movie: Movie = serde_json::from_str(MOVIE).unwrap();
        let files: Vec<String> = references(&mut movie).map(|one| one.file.clone()).collect();
        assert_eq!(files, ["style.jpg", "face.jpg", "coat.jpg", "sky.jpg"]);
    }
}
