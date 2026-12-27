//! A new, editable scene beside the measurements. Keep the references to the original media.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use block_in_schema::{Action, Scene, to_json};

use crate::Fault;

/// The way back to the original folder. On separate drives only an absolute path works.
fn back(folder: &Path, original: &Path) -> PathBuf {
    let mut up = PathBuf::new();
    for ancestor in folder.ancestors() {
        if let Ok(down) = original.strip_prefix(ancestor) {
            return up.join(down);
        }
        up.push("..");
    }
    original.to_owned()
}

/// Resolve the two existing folders, including any links on the way to them. Leave the media
/// themselves alone. A picture may still be in the making, or reached through a link of its own.
pub(crate) fn write(scene: &Scene, source: &str, folder: &Path) -> Result<(), Fault> {
    let parent = Path::new(source).parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let folder = fs::canonicalize(folder)?;
    let base = back(&folder, &fs::canonicalize(parent)?);
    let rebase = |file: &mut Option<String>| -> Result<(), Fault> {
        let Some(name) = file else { return Ok(()) };
        if name.is_empty() || Path::new(name).is_absolute() || name.contains("://") {
            return Ok(());
        }
        let path = base.join(name.as_str());
        let text = path.to_str().ok_or("the path to the original media is not Unicode")?;
        *name = if path.is_absolute() { text.to_owned() } else { text.replace(std::path::MAIN_SEPARATOR, "/") };
        Ok(())
    };
    let mut candidate = scene.clone();
    rebase(&mut candidate.image)?;
    rebase(&mut candidate.sky)?;
    for place in &mut candidate.scenery {
        rebase(&mut place.image)?;
        rebase(&mut place.sky)?;
    }
    for prop in &mut candidate.props {
        rebase(&mut prop.image)?;
    }
    for person in &mut candidate.cast {
        rebase(&mut person.image)?;
        rebase(&mut person.face)?;
        for clothes in &mut person.outfits {
            rebase(&mut clothes.image)?;
        }
        for action in &mut person.actions {
            if let Action::Say { file, .. } = action {
                rebase(file)?;
            }
        }
    }
    for sound in &mut candidate.sounds {
        rebase(&mut sound.file)?;
    }
    for shot in &mut candidate.shots {
        rebase(&mut shot.image)?;
    }
    let bytes = to_json(&candidate)?;
    fs::File::create_new(folder.join("candidate.scene.json"))?.write_all(&bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use block_in_schema::from_json;

    use super::{back, write};

    #[test]
    fn an_output_below_the_scene_refers_back_to_its_parent() {
        let here = std::env::current_dir().unwrap();
        let base = back(&here.join("review"), &here);
        assert_eq!(base, std::path::Path::new(".."));
        assert_eq!(back(&here, &here.join("scenes")), std::path::Path::new("scenes"));
    }

    #[test]
    fn another_folder_keeps_the_original_pictures_and_recordings() {
        let root = std::env::temp_dir().join(format!("underpaint-snapshot-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let original = root.join("the film");
        let out = root.join("review/v2");
        fs::create_dir_all(&out).unwrap();
        fs::create_dir_all(original.join("media")).unwrap();
        fs::write(original.join("media/line.wav"), b"voice").unwrap();
        let source = original.join("test.ts");
        let source = source.to_str().unwrap();
        let text = r#"{
            "version":1,"fps":24,"id":"test","image":"media/set.png","sky":"media/sun.png",
            "scenery":[{"start":0,"end":0,"image":"media/dock.png","sky":"media/rain.png"}],
            "props":[{"id":"key","at":[1,1],"size":[1,1,1],"image":"media/key.png"}],
            "cast":[{"id":"ada","height":1.6,"at":[0,0],"facing":0,"face":"media/face.png","image":"media/ada.png",
                "outfits":[{"start":1,"end":2,"image":"media/coat.png"}],
                "actions":[{"kind":"say","line":"Look up.","start":0,"end":1,"file":"media/line.wav"}]}],
            "sounds":[{"start":0,"file":"media/horn.wav"},{"start":1,"file":"../rain.wav"}],
            "shots":[{"id":"line","of":"ada","from":0,"seconds":2,"size":"medium","lens":50,"image":"media/view.png"}]
        }"#;
        let scene = from_json(text.as_bytes()).unwrap();
        write(&scene, source, &out).unwrap();
        assert!(write(&scene, source, &out).is_err());
        let file = out.join("candidate.scene.json");
        let result = crate::read(file.to_str().unwrap()).unwrap();
        let expected =
            text.replace("media/", "../../the film/media/").replace("../rain.wav", "../../the film/../rain.wav");
        assert_eq!(result, from_json(expected.as_bytes()).unwrap());
        let recorded = underpaint_pack::recorded(&result);
        assert_eq!(fs::read(out.join(recorded[0].file)).unwrap(), b"voice");
        assert_eq!(fs::read_dir(&out).unwrap().count(), 1);
        assert_eq!(scene, from_json(text.as_bytes()).unwrap());
        fs::remove_dir_all(&root).unwrap();
    }
}
