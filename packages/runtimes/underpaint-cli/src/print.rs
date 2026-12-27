//! Numbers that say whether something was made from the scene as it is now, and files that are only written when they change.

use std::fs;
use std::path::Path;
use std::time::SystemTime;

use block_in_schema::{Action, Scene, to_json};

use crate::Fault;

/// Says which plan the picture or the film beside it was drawn from.
pub(crate) const DRAWN: &str = "drawn.txt";

/// Keep relative names in movie files portable, leaving external paths in their native form.
pub(crate) fn relative(file: &Path, folder: &Path) -> String {
    match file.strip_prefix(folder) {
        Ok(name) => name.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/"),
        Err(_) => file.to_string_lossy().into_owned(),
    }
}

/// Another number for another plan. Pictures of people and things may still come after somebody has agreed.
pub(crate) fn fingerprint(scene: &Scene) -> Result<String, Fault> {
    let mut plan = scene.clone();
    bare(&mut plan);
    Ok(hash(&to_json(&plan)?))
}

/// Another number for another film. Words do not change where anybody stands, so what was drawn or measured stays true.
pub(crate) fn drawn(scene: &Scene) -> Result<String, Fault> {
    let mut plan = scene.clone();
    bare(&mut plan);
    // That something has a look at all says that it is a thing of its own.
    let blank = |words: &mut Option<String>| words.iter_mut().for_each(String::clear);
    blank(&mut plan.look);
    for person in &mut plan.cast {
        blank(&mut person.look);
        for one in &mut person.outfits {
            blank(&mut one.look);
            blank(&mut one.how);
        }
        for action in &mut person.actions {
            if let Action::Act { does, .. } = action {
                does.clear();
            }
        }
    }
    for one in &mut plan.scenery {
        blank(&mut one.look);
        blank(&mut one.how);
    }
    for prop in &mut plan.props {
        blank(&mut prop.look);
        blank(&mut prop.does);
        prop.moved_by = None;
    }
    for shot in &mut plan.shots {
        blank(&mut shot.story);
        shot.events.iter_mut().for_each(|event| event.what.clear());
    }
    plan.blurs.iter_mut().for_each(|blur| blur.does.clear());
    plan.guide.iter_mut().for_each(|one| one.why = None);
    for cause in &mut plan.causes {
        cause.does.clear();
        cause.answers.clear();
    }
    plan.sounds.clear();
    plan.expect.clear();
    let mut bytes = to_json(&plan)?;
    // Another solver takes the same scene to another place.
    if plan.props.iter().any(|prop| prop.body.is_some()) {
        bytes.extend(block_in_motion::PHYSICS.to_le_bytes());
    }
    // Old actor geometry predates the joint limits and response to physical loads.
    if !plan.cast.is_empty() {
        bytes.extend(b"actors-v4");
    }
    Ok(hash(&bytes))
}

fn bare(plan: &mut Scene) {
    // Preferences never change what is drawn or what a person approved.
    plan.film_language = None;
    (plan.image, plan.sky) = (None, None);
    for person in &mut plan.cast {
        (person.image, person.face) = (None, None);
        person.outfits.iter_mut().for_each(|one| one.image = None);
    }
    plan.scenery.iter_mut().for_each(|one| (one.image, one.sky) = (None, None));
    plan.props.iter_mut().for_each(|prop| prop.image = None);
    plan.shots.iter_mut().for_each(|shot| shot.image = None);
}

/// FNV-1a: the same on every machine and in every version.
pub(crate) fn hash(bytes: &[u8]) -> String {
    let hash = bytes
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3));
    format!("{hash:016x}")
}

/// Writes a file, unless that is what it says already. So the time of a file is the time of its last change.
pub(crate) fn keep(path: &Path, bytes: &[u8]) -> Result<(), Fault> {
    if !fs::read(path).is_ok_and(|old| old == bytes) {
        fs::write(path, bytes).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    Ok(())
}

pub(crate) fn when(file: &Path) -> Option<SystemTime> {
    fs::metadata(file).and_then(|known| known.modified()).ok()
}

/// Whether a file says that it is about this.
pub(crate) fn says(file: &Path, text: &str) -> bool {
    fs::read_to_string(file).is_ok_and(|said| said.trim() == text.trim())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use block_in_schema::from_json;

    use super::{drawn, fingerprint, keep, when};

    #[test]
    fn other_words_are_another_plan_and_the_same_film() {
        let scene = from_json(&fs::read("../../../examples/letter.scene.json").unwrap()).unwrap();
        let mut other = scene.clone();
        other.shots[0].story = Some("The rain beats on the shutters".to_owned());
        other.cast[0].look = Some("An old man".to_owned());
        assert_ne!(fingerprint(&scene).unwrap(), fingerprint(&other).unwrap());
        assert_eq!(drawn(&scene).unwrap(), drawn(&other).unwrap());
        other.shots[0].lens += 1.0;
        assert_ne!(drawn(&scene).unwrap(), drawn(&other).unwrap());
        other.clone_from(&scene);
        other.cast[0].image = Some("one.png".to_owned());
        assert_eq!(fingerprint(&scene).unwrap(), fingerprint(&other).unwrap());
        other.film_language = Some(block_in_schema::FilmLanguage::default());
        assert_eq!(fingerprint(&scene).unwrap(), fingerprint(&other).unwrap());
        assert_eq!(drawn(&scene).unwrap(), drawn(&other).unwrap());
    }

    #[test]
    fn a_file_that_stays_the_same_keeps_its_time() {
        let file = std::env::temp_dir().join(format!("underpaint-keep-{}", std::process::id()));
        keep(&file, b"one").unwrap();
        let before = when(&file);
        std::thread::sleep(std::time::Duration::from_millis(20));
        keep(&file, b"one").unwrap();
        assert_eq!(when(&file), before);
        keep(&file, b"two").unwrap();
        assert_ne!(when(&file), before);
        fs::remove_file(&file).unwrap();
    }
}
