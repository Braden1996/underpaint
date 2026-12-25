//! Which pictures a movie still needs. Nobody writes this list: it is worked out from what the camera sees.

use std::collections::{BTreeMap, BTreeSet};
use std::iter::successors;

use rayon::prelude::*;
use serde::Serialize;
use underpaint_facts::{Seen, seen_of};
use underpaint_motion::Stage;
use underpaint_pack::handled;
use underpaint_schema::{Kind, Movie, Prop, Scene, Shows};

use crate::{find, pictures};

/// Looks at the picture in each second.
const RATE: f32 = 2.0;
/// Shares of the height of the picture. Below the first nobody can say what it is, unless somebody holds or uses it.
const SPECK: f32 = 0.08;
/// From here on somebody is seen from about the waist up, and their face tells who they are.
const NEAR: f32 = 1.6;
/// A prop as large as this is looked at.
const LARGE: f32 = 0.4;
/// Degrees that a head is turned away, up to which a face is seen, and from which it is a back.
const FACE: f32 = 75.0;
const BACK: f32 = 120.0;
/// Seconds that somebody has to be seen from behind before the back needs a picture.
const LONG: f32 = 1.0;

/// Where the scenes have somebody or something.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Name {
    /// The file of the scene.
    pub scene: String,
    /// What they are called in it. A set is its `place`.
    pub id: String,
}

/// Somebody or something, and the pictures that are missing.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Want {
    /// "ada/shop" in the library, or the name in the scenes when the library does not have it yet.
    pub of: String,
    pub kind: Kind,
    /// Whether the library has it.
    pub known: bool,
    /// Whether anybody says how it looks.
    pub described: bool,
    /// Where the camera sees it.
    pub names: Vec<Name>,
    /// Seconds in the picture.
    pub seconds: f32,
    /// Its largest height as a share of the picture. Above 1 only a part of it fits.
    pub tall: f32,
    /// The jobs that no chosen picture has yet, the most useful one first. Nothing stands here when it has them all.
    pub missing: Vec<Shows>,
}

/// What the camera sees of one version.
#[derive(Default)]
struct Sum {
    person: bool,
    described: bool,
    names: BTreeSet<Name>,
    seconds: f32,
    tall: f32,
    face: bool,
    behind: f32,
}

/// Everybody and everything that the scenes show, those with missing pictures first, and of those whoever is seen longest and largest.
/// The scenes are as written or dressed, each with the name of its file.
pub fn wants(movie: &Movie, scenes: &[(&str, &Scene)]) -> Vec<Want> {
    let seen: Vec<BTreeMap<String, Sum>> = scenes.par_iter().map(|(file, scene)| look(file, scene)).collect();
    let mut all: BTreeMap<String, Sum> = BTreeMap::new();
    for (of, one) in seen.into_iter().flatten() {
        let sum = all.entry(of).or_default();
        sum.person |= one.person;
        sum.described |= one.described;
        sum.names.extend(one.names);
        sum.seconds += one.seconds;
        sum.tall = sum.tall.max(one.tall);
        sum.face |= one.face;
        sum.behind += one.behind;
    }
    let mut wants: Vec<Want> = all.into_iter().map(|(of, sum)| want(movie, of, sum)).collect();
    for (file, scene) in scenes {
        let Some(is) = &scene.place else { continue };
        let long = scene.shots.iter().map(|shot| shot.seconds).sum::<f32>();
        let name = Name { scene: (*file).to_owned(), id: "place".to_owned() };
        if let Some(want) = wants.iter_mut().find(|want| want.of == *is && want.kind == Kind::Set) {
            want.names.push(name);
            want.seconds += long;
        } else {
            let names = BTreeSet::from([name]);
            let sum = Sum { described: find(movie, is).is_some(), names, seconds: long, tall: 1.0, ..Sum::default() };
            wants.push(Want { kind: Kind::Set, ..want(movie, is.clone(), sum) });
        }
    }
    let worth = |want: &Want| if want.missing.is_empty() { 0.0 } else { want.seconds * want.tall.min(2.0) };
    wants.sort_by(|a, b| worth(b).total_cmp(&worth(a)).then_with(|| a.of.cmp(&b.of)));
    wants
}

fn look(file: &str, scene: &Scene) -> BTreeMap<String, Sum> {
    let stage = Stage::new(scene);
    let told = |id: &str| scene.props.iter().any(|prop| prop.id == id && (prop.look.is_some() || prop.is.is_some()));
    // What stands in a set and plays no part is in the picture of the set.
    let handled = handled(scene);
    let stands = |id: &str| {
        let own = |prop: &Prop| prop.id == id && prop.is.is_none() && !handled.contains(id);
        scene.place.is_some() && scene.props.iter().any(own)
    };
    let mut found: BTreeMap<String, Sum> = BTreeMap::new();
    for shot in &scene.shots {
        let count = (shot.seconds * RATE).ceil().max(1.0);
        let step = shot.seconds / count;
        let looks = successors(Some(0.5), |look| Some(look + 1.0).filter(|next| *next < count));
        for at in looks.map(|look: f32| look.mul_add(step, shot.from)) {
            for one in seen_of(&stage, shot, at, told)
                .into_iter()
                .filter(|one| !stands(&one.name) && (one.tall > SPECK || handled.contains(one.name.as_str())))
            {
                let (is, described) = known(scene, &one.name);
                let sum = found.entry(is.to_owned()).or_default();
                sum.person |= one.person;
                sum.described |= described;
                sum.names.insert(Name { scene: file.to_owned(), id: one.name.clone() });
                add(sum, &one, step);
            }
        }
    }
    found
}

/// The name in the library, or else the one in the scene, and whether anybody says how it looks.
fn known<'a>(scene: &'a Scene, id: &'a str) -> (&'a str, bool) {
    let cast = scene.cast.iter().map(|one| (&one.id, &one.is, &one.look));
    let mut all = cast.chain(scene.props.iter().map(|one| (&one.id, &one.is, &one.look)));
    all.find(|one| one.0 == id)
        .map_or((id, false), |(_, is, look)| (is.as_deref().unwrap_or(id), look.is_some() || is.is_some()))
}

fn add(sum: &mut Sum, one: &Seen, step: f32) {
    sum.seconds += step;
    sum.tall = sum.tall.max(one.tall);
    let turned = one.turned.map_or(BACK, f32::abs);
    sum.face |= one.person && one.tall > NEAR && turned < FACE;
    if one.person && turned > BACK && one.tall > LARGE {
        sum.behind += step;
    }
}

fn want(movie: &Movie, of: String, sum: Sum) -> Want {
    let entry = find(movie, &of);
    let kind = entry.map_or(if sum.person { Kind::Character } else { Kind::Prop }, |(entry, _)| entry.kind);
    let needs = match kind {
        Kind::Character => [(true, Shows::Whole), (sum.face, Shows::Face), (sum.behind >= LONG, Shows::Back)],
        Kind::Extras => [(true, Shows::Whole), (false, Shows::Face), (false, Shows::Back)],
        Kind::Prop => [(true, Shows::Whole), (sum.tall > 1.0, Shows::Detail), (false, Shows::Back)],
        Kind::Set => [(true, Shows::Place), (false, Shows::Detail), (false, Shows::Sky)],
    };
    let has = |shows: Shows| {
        entry.is_some_and(|(entry, version)| pictures(entry, version).any(|one| one.chosen && one.shows == shows))
    };
    let mut missing: Vec<Shows> =
        needs.into_iter().filter(|(needed, shows)| *needed && !has(*shows)).map(|(_, shows)| shows).collect();
    // Whoever is seen from close by is known by the face.
    missing.sort_by_key(|shows| *shows != Shows::Face);
    Want {
        kind,
        known: entry.is_some(),
        described: sum.described,
        names: sum.names.into_iter().collect(),
        seconds: sum.seconds,
        tall: sum.tall,
        missing,
        of,
    }
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Movie, Shows, Size, from_json};

    use super::wants;

    #[test]
    fn whoever_is_in_a_close_up_needs_a_face_and_a_chosen_picture_settles_it() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        for person in &mut scene.cast {
            person.is = Some(person.id.clone());
        }
        let text = |chosen: bool| {
            format!(
                r#"{{ "library": [{{ "id": "osric", "kind": "character", "look": "A smith",
                "pictures": [{{ "file": "a.jpg", "shows": "face", "chosen": {chosen} }}] }}] }}"#
            )
        };
        let missing = |text: &str, scene: &_| {
            let movie: Movie = serde_json::from_str(text).unwrap();
            let all = wants(&movie, &[("letter", scene)]);
            all.into_iter().find(|want| want.of == "osric").unwrap()
        };
        let osric = missing(&text(false), &scene);
        assert!(osric.known && osric.missing.starts_with(&[Shows::Face]), "{osric:?}");
        assert!(!missing(&text(true), &scene).missing.contains(&Shows::Face));
        for shot in &mut scene.shots {
            (shot.size, shot.over) = (Size::Wide, None);
        }
        let far = missing(&text(false), &scene);
        assert_eq!(far.missing.first(), Some(&Shows::Whole), "{far:?}");
    }
}
