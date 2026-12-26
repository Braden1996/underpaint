//! What somebody chose in the desk: `guide.json` beside the scenes. A script stays as its author wrote it, and a choice goes
//! before what the script says about the same person in the same shot.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use block_in_schema::{Detail, Likeness, Movie, Scene};
use serde::{Deserialize, Serialize};

use crate::Fault;
use crate::print::keep;

const FILE: &str = "guide.json";

/// Everything that was chosen in one folder.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct Chosen {
    /// For every scene of the film.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    film: Vec<Detail>,
    /// For one scene, by the name of its file.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    scenes: BTreeMap<String, Vec<Detail>>,
}

/// How far a choice goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Reach {
    Shot,
    Scene,
    Film,
}

/// What is chosen. Nothing gives it back to Underpaint.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Set {
    Shape(Option<Likeness>),
    Blur(Option<f32>),
}

/// One press in the desk.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Choice {
    /// The file of the scene.
    pub scene: String,
    pub shot: String,
    pub who: String,
    pub reach: Reach,
    pub set: Set,
}

fn read(folder: &Path) -> Result<Chosen, Fault> {
    let path = folder.join(FILE);
    if !path.is_file() {
        return Ok(Chosen::default());
    }
    serde_json::from_slice(&fs::read(&path)?).map_err(|error| format!("{FILE}: {error}").into())
}

/// Adds what was chosen for the whole film to what the movie says.
pub(crate) fn film(folder: &Path, movie: &mut Movie) -> Result<(), Fault> {
    movie.guide.extend(read(folder)?.film);
    Ok(())
}

/// Adds what was chosen for one scene to what its script says.
pub(crate) fn scene(folder: &Path, name: &str, scene: &mut Scene) -> Result<(), Fault> {
    scene.guide.extend(read(folder)?.scenes.remove(name).unwrap_or_default());
    Ok(())
}

/// Writes one choice down. It takes the place of every narrower one before it, so that it shows wherever it is meant to.
pub(crate) fn choose(folder: &Path, scene: &Scene, choice: &Choice) -> Result<(), Fault> {
    let Choice { scene: file, shot, who, reach, set } = choice;
    if !scene.shots.iter().any(|one| one.id == *shot) || !scene.cast.iter().any(|one| one.id == *who) {
        return Err(format!("{file} has no shot \"{shot}\" with \"{who}\"").into());
    }
    if let Set::Blur(Some(blur)) = set
        && !(0.0..=1.0).contains(blur)
    {
        return Err(format!("a blur is from 0 to 1, not {blur}").into());
    }
    let mut all = read(folder)?;
    let forget = |entries: &mut Vec<Detail>, only: Option<&str>| {
        for one in entries.iter_mut().filter(|one| one.of == [who.as_str()]) {
            if only.is_none() || one.shot.as_deref() == only {
                match set {
                    Set::Shape(_) => one.shape = None,
                    Set::Blur(_) => one.blur = None,
                }
            }
        }
        entries.retain(|one| one.shape.is_some() || one.blur.is_some());
    };
    let own = all.scenes.entry(file.clone()).or_default();
    match reach {
        Reach::Shot => forget(own, Some(shot)),
        Reach::Scene => forget(own, None),
        Reach::Film => {
            all.scenes.values_mut().for_each(|entries| forget(entries, None));
            forget(&mut all.film, None);
        }
    }
    let entries = if *reach == Reach::Film { &mut all.film } else { all.scenes.entry(file.clone()).or_default() };
    let shot = (*reach == Reach::Shot).then(|| shot.clone());
    let (shape, blur) = match *set {
        Set::Shape(shape) => (shape, None),
        Set::Blur(blur) => (None, blur),
    };
    if shape.is_some() || blur.is_some() {
        let here = entries.iter().position(|one| one.of == [who.as_str()] && one.shot == shot);
        let mut one = here.map_or_else(
            || Detail { of: vec![who.clone()], shot, why: Some("chosen in the desk".to_owned()), ..Detail::default() },
            |at| entries.remove(at),
        );
        (one.shape, one.blur) = (shape.or(one.shape), blur.or(one.blur));
        entries.push(one);
    }
    all.scenes.retain(|_, entries| !entries.is_empty());
    keep(&folder.join(FILE), (serde_json::to_string_pretty(&all)? + "\n").as_bytes())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use block_in_lint::{Shown, shown};
    use block_in_schema::Likeness;

    use super::{Choice, Reach, Set, choose};

    #[test]
    fn a_choice_shows_where_it_was_made_and_goes_away_again() {
        let folder = std::env::temp_dir().join(format!("underpaint-chosen-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let name = "letter.scene.json";
        let path = folder.join(name);
        fs::copy("../../../examples/letter.scene.json", &path).unwrap();
        let read = || crate::read(path.to_str().unwrap()).unwrap();
        let all = || shown(&read());
        let Shown { who, shot, shape, .. } = all().remove(0);
        assert_ne!(shape, Likeness::Box);
        let press = |reach, set| {
            choose(
                &folder,
                &read(),
                &Choice { scene: name.to_owned(), shot: shot.clone(), who: who.clone(), reach, set },
            )
        };
        let boxes = || all().iter().filter(|one| one.shape == Likeness::Box && one.shape_by_hand).count();
        press(Reach::Shot, Set::Shape(Some(Likeness::Box))).unwrap();
        press(Reach::Shot, Set::Blur(Some(0.5))).unwrap();
        let first = all().remove(0);
        assert_eq!((boxes(), first.blur, first.blur_by_hand), (1, 0.5, true));
        // The wider choice is seen also where a narrower one was made before.
        press(Reach::Film, Set::Shape(Some(Likeness::Body))).unwrap();
        assert!(all().iter().filter(|one| one.who == who).all(|one| one.shape == Likeness::Body));
        assert_eq!(all().remove(0).blur, 0.5);
        press(Reach::Film, Set::Shape(None)).unwrap();
        press(Reach::Scene, Set::Blur(None)).unwrap();
        assert!(all().iter().all(|one| !one.shape_by_hand && !one.blur_by_hand));
        assert!(press(Reach::Shot, Set::Blur(Some(3.0))).unwrap_err().to_string().contains("0 to 1"));
        fs::remove_dir_all(&folder).unwrap();
    }
}
