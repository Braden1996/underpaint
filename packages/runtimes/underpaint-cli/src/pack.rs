//! A folder that holds everything for one generation.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;

use underpaint_draw::Guide;
use underpaint_lint::{Severity, lint};
use underpaint_pack::{FILM, Media, SEEDANCE_2_5, Video, Words};
use underpaint_schema::Scene;

use crate::Fault;
use crate::film::{For, film};

/// How long the words are, what was left out of them, and whether they are still too long.
pub(crate) fn count(words: &Words, model: &Video, out: &mut impl io::Write) -> io::Result<()> {
    let count = words.text.split_whitespace().count();
    writeln!(out, "{count} words for {}, which plays {}", model.name, model.words)?;
    if !words.left_out.is_empty() {
        writeln!(out, "left out, because the words had no room for it:")?;
        words.left_out.iter().try_for_each(|line| writeln!(out, "  {line}"))?;
    }
    if count > model.words {
        writeln!(
            out,
            "{} words too many. What is left is the camera, who is who, and what you wrote: shorten the looks and the acts, or \
             film fewer shots at once",
            count - model.words
        )?;
    }
    Ok(())
}

/// How the guide film is drawn, and for which model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Options {
    pub guide: Guide,
    /// Pixels. 0 is sharp.
    pub blur: usize,
    pub model: Video,
}

impl Options {
    /// From the words at the end: `--guide empty --blur 6 --model seedance_2_6`.
    pub(crate) fn read(words: &[&str]) -> Result<Self, Fault> {
        let mut options = Self { guide: Guide::default(), blur: 0, model: SEEDANCE_2_5 };
        for pair in words.chunks(2) {
            match pair {
                ["--guide", name] => options.guide = crate::guide(name)?,
                ["--blur", pixels] => {
                    let blur = pixels.parse().ok().filter(|pixels| *pixels <= 40);
                    options.blur = blur.ok_or_else(|| format!("--blur is 0 to 40 pixels, not \"{pixels}\""))?;
                }
                ["--model", name] => options.model = Video::named(name)?,
                _ => return Err(format!("I do not know \"{}\": --guide, --blur or --model", pair.join(" ")).into()),
            }
        }
        Ok(options)
    }
}

/// Writes the pack of the scene at `path` to the folder `to`.
pub(crate) fn pack(
    scene: &Scene,
    path: &str,
    to: &str,
    options: Options,
    out: &mut impl io::Write,
) -> Result<(), Fault> {
    let errors = lint(scene).iter().filter(|finding| finding.severity == Severity::Error).count();
    if errors > 0 {
        return Err(format!("{path}: {errors} errors. Run `underpaint check` first").into());
    }
    let mut pack = underpaint_pack::pack(scene, options.guide, &options.model).map_err(|refused| refused.join("\n"))?;
    let to = Path::new(to);
    fs::create_dir_all(to)?;
    let pictures = pack.request.medias.iter_mut().filter(|media| media.role == "image_references");
    copy(pictures, path, to, 1)?;
    let video = to.join(FILM);
    let frames = film(
        std::slice::from_ref(scene),
        video.to_str().ok_or("the name of the folder is not Unicode")?,
        For::Model(options.guide, options.blur),
        None,
    )?;
    fs::write(to.join("prompt.txt"), &pack.request.prompt)?;
    fs::write(to.join("request.json"), serde_json::to_string_pretty(&pack.request)? + "\n")?;
    let request = &pack.request;
    writeln!(out, "{} for {}: {} s, {frames} frames", to.display(), request.model, request.duration)?;
    let words = Words { text: request.prompt.clone(), left_out: pack.left_out.clone() };
    count(&words, &options.model, out)?;
    for line in &pack.unsaid {
        writeln!(out, "the model will make up: {line}")?;
    }
    Ok(())
}

/// Copies pictures of the scene at `path` into a folder as `image-1.png` and so on, by their number in the words.
pub(crate) fn copy<'a>(
    pictures: impl Iterator<Item = &'a mut Media>,
    path: &str,
    to: &Path,
    first: usize,
) -> Result<(), Fault> {
    let beside = Path::new(path).parent().unwrap_or_else(|| Path::new(""));
    for (index, media) in pictures.enumerate() {
        let from = beside.join(&media.file);
        let kind = from.extension().and_then(OsStr::to_str).unwrap_or("png");
        let name = format!("image-{}.{kind}", index + first);
        fs::copy(&from, to.join(&name)).map_err(|error| format!("{}: {error}", from.display()))?;
        media.file = name;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use underpaint_draw::Guide;

    use underpaint_pack::SEEDANCE_2_5;

    use super::Options;

    #[test]
    fn the_guide_is_plain_and_sharp_unless_the_words_say_otherwise() {
        assert_eq!(Options::read(&[]).unwrap(), Options { guide: Guide::Plain, blur: 0, model: SEEDANCE_2_5 });
        let asked = Options::read(&["--blur", "6", "--guide", "empty", "--model", "seedance-2.6"]).unwrap();
        assert_eq!((asked.guide, asked.blur, asked.model.id), (Guide::Empty, 6, "seedance_2_6"));
        let refused = |words: &[&str]| Options::read(words).unwrap_err().to_string();
        for wrong in [["--blur", "much"], ["--blur", "400"]] {
            assert!(refused(&wrong).contains("0 to 40"), "{wrong:?}");
        }
        assert!(refused(&["--soft", "6"]).contains("--soft 6"));
        assert!(refused(&["--model", "sora"]).contains("seedance_2_5, seedance_2_6"));
        assert!(refused(&["--blur"]).contains("--blur"));
    }
}
