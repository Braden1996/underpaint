//! What does not fit together between a movie, its library and its scenes.

use std::collections::BTreeSet;

use serde::Serialize;
use underpaint_schema::{Movie, Scene};

use crate::{find, references};

/// Every rule about a movie, by the name that the reports use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rule {
    /// Two things in the library share a name.
    TwiceInLibrary,
    /// A scene takes something that the library does not have.
    NotInLibrary,
    /// The library has somebody by this name, and the scene does not take them from it.
    DescribedTwice,
    /// No scene takes this.
    NeverUsed,
    /// The file of a picture is not there.
    NoPicture,
}

impl Rule {
    pub const fn name(self) -> &'static str {
        match self {
            Self::TwiceInLibrary => "twice-in-library",
            Self::NotInLibrary => "not-in-library",
            Self::DescribedTwice => "described-twice",
            Self::NeverUsed => "never-used",
            Self::NoPicture => "no-picture",
        }
    }

    /// Whether the movie cannot be made as it is written.
    pub const fn stops(self) -> bool {
        matches!(self, Self::TwiceInLibrary | Self::NotInLibrary)
    }
}

/// One fault, and one way to settle it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fault {
    pub rule: Rule,
    /// The scene or the entry that has to change.
    pub who: String,
    pub message: String,
    pub fix: String,
}

/// Everything that is wrong. The scenes are as written, each with the name of its file. `there` says whether a picture is there.
pub fn faults(movie: &Movie, scenes: &[(&str, &Scene)], there: impl Fn(&str) -> bool) -> Vec<Fault> {
    let mut found = Vec::new();
    let mut names = BTreeSet::new();
    for entry in movie.library.iter().filter(|entry| !names.insert(&entry.id)) {
        found.push(Fault {
            rule: Rule::TwiceInLibrary,
            who: entry.id.clone(),
            message: format!("two things in the library are called \"{}\"", entry.id),
            fix: "rename one, or make it a version of the other".to_owned(),
        });
    }
    let mut taken = BTreeSet::new();
    for (file, scene) in scenes {
        for (id, is) in takes(scene) {
            match is {
                Some(is) if find(movie, is).is_some() => {
                    taken.insert(is);
                }
                Some(is) => found.push(unknown(movie, file, id, is)),
                None if names.contains(&id.to_owned()) => found.push(Fault {
                    rule: Rule::DescribedTwice,
                    who: (*file).to_owned(),
                    message: format!("\"{id}\" is in the library, and this scene describes them again"),
                    fix: format!("take them from the library: is: \"{id}\", without a look of their own"),
                }),
                None => {}
            }
        }
    }
    found.extend(unused(movie, &taken));
    let files: BTreeSet<String> = references(&mut movie.clone()).map(|one| one.file.clone()).collect();
    found.extend(files.into_iter().filter(|file| !there(file)).map(|file| Fault {
        rule: Rule::NoPicture,
        who: file,
        message: "this picture is not there".to_owned(),
        fix: "put the file there, or take the picture out of the movie".to_owned(),
    }));
    found
}

/// Everybody and everything of a scene, by its name there and in the library.
fn takes(scene: &Scene) -> impl Iterator<Item = (&str, Option<&str>)> {
    let cast = scene.cast.iter().map(|person| (person.id.as_str(), person.is.as_deref()));
    let props = scene.props.iter().map(|prop| (prop.id.as_str(), prop.is.as_deref()));
    let place = scene.place.as_deref().map(|place| ("place", Some(place)));
    cast.chain(props).chain(place)
}

fn unknown(movie: &Movie, file: &str, id: &str, is: &str) -> Fault {
    let name = is.split('/').next().unwrap_or(is);
    let entry = movie.library.iter().find(|entry| entry.id == name);
    let there: Vec<&str> = entry.map_or_else(
        || movie.library.iter().map(|entry| entry.id.as_str()).collect(),
        |entry| entry.versions.keys().map(String::as_str).collect(),
    );
    let of = entry.map_or_else(|| "the library".to_owned(), |entry| format!("\"{}\"", entry.id));
    let fix =
        if there.is_empty() { format!("{of} has none yet: add it") } else { format!("{of} has {}", there.join(", ")) };
    Fault {
        rule: Rule::NotInLibrary,
        who: file.to_owned(),
        message: format!("\"{id}\" is \"{is}\", which is not in the library"),
        fix,
    }
}

/// Entries that no scene takes, and versions that no scene takes of an entry that others do.
fn unused(movie: &Movie, taken: &BTreeSet<&str>) -> Vec<Fault> {
    let fault = |who: String| Fault {
        rule: Rule::NeverUsed,
        message: format!("no scene shows \"{who}\""),
        who,
        fix: "take it into a scene, or out of the library before anybody pays for its pictures".to_owned(),
    };
    let mut found = Vec::new();
    for entry in &movie.library {
        let inside = format!("{}/", entry.id);
        if !taken.iter().any(|one| *one == entry.id || one.starts_with(&inside)) {
            found.push(fault(entry.id.clone()));
            continue;
        }
        let versions = entry.versions.keys().map(|version| format!("{inside}{version}"));
        found.extend(versions.filter(|version| !taken.contains(version.as_str())).map(fault));
    }
    found
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Movie, from_json};

    use super::{Rule, faults};

    const MOVIE: &str = r#"{ "library": [
        { "id": "wren", "kind": "character", "look": "A courier", "versions": { "road": { "look": "a coat" }, "bed": { "look": "a nightshirt" } } },
        { "id": "osric", "kind": "character", "look": "A smith", "pictures": [{ "file": "osric.jpg", "shows": "face" }] },
        { "id": "horse", "kind": "prop", "look": "A grey horse" }
    ] }"#;

    #[test]
    fn a_movie_says_what_does_not_fit() {
        let movie: Movie = serde_json::from_str(MOVIE).unwrap();
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        for person in &mut scene.cast {
            person.is = (person.id == "wren").then(|| "wren/road".to_owned());
        }
        let found = faults(&movie, &[("letter", &scene)], |_| false);
        let told: Vec<_> = found.iter().map(|fault| (fault.rule, fault.who.as_str())).collect();
        let wanted = [
            (Rule::DescribedTwice, "letter"),
            (Rule::NeverUsed, "wren/bed"),
            (Rule::NeverUsed, "osric"),
            (Rule::NeverUsed, "horse"),
            (Rule::NoPicture, "osric.jpg"),
        ];
        assert_eq!(told, wanted);
        for person in &mut scene.cast {
            person.is = Some(if person.id == "wren" { "wren/sea" } else { "osrik" }.to_owned());
        }
        let found = faults(&movie, &[("letter", &scene)], |_| true);
        let unknown: Vec<_> = found.iter().filter(|fault| fault.rule == Rule::NotInLibrary).collect();
        assert_eq!(unknown.len(), 2, "{found:?}");
        assert!(unknown.iter().any(|fault| fault.fix == "\"wren\" has bed, road"), "{found:?}");
    }

    #[test]
    fn a_movie_without_a_library_has_no_faults() {
        let scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        assert_eq!(faults(&Movie::default(), &[("letter", &scene)], |_| true), Vec::new());
    }
}
