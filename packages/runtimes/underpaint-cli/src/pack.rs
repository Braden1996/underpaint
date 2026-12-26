//! A folder that holds everything for one generation.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use block_in_draw::Guide;
use block_in_lint::guided;
use block_in_schema::Scene;
use underpaint_pack::{FILM, Media, SEEDANCE_2_5, Video, Words, full, part};

use crate::Fault;
use crate::film::{For, film};
use crate::gate;
use crate::next::PLAN;
use crate::print::{DRAWN, drawn, fingerprint, keep, says};
use crate::stretch::{join, split};
use crate::uploads::REQUEST;

/// The last frame of the take before.
const BEFORE: &str = "before.png";
/// Stands in the plan of a pack that goes on from a finished take, before the name of the take.
pub(crate) const AFTER: &str = "after";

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
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Options {
    pub guide: Guide,
    /// Pixels. 0 is sharp.
    pub blur: usize,
    pub model: Video,
    /// The folder of the finished key frames, and the seconds of those that somebody takes as they are.
    pub frames: Option<String>,
    pub accept: Vec<f32>,
    /// The take that ends where this one begins.
    pub after: Option<String>,
}

impl Options {
    pub(crate) fn new() -> Self {
        Self { guide: Guide::default(), blur: 0, model: SEEDANCE_2_5, frames: None, accept: Vec::new(), after: None }
    }

    /// From the words at the end: `--guide empty --blur 6 --model seedance_2_6`.
    pub(crate) fn read(words: &[&str]) -> Result<Self, Fault> {
        let mut options = Self::new();
        for pair in words.chunks(2) {
            match pair {
                ["--guide", name] => options.guide = crate::guide(name)?,
                ["--blur", pixels] => {
                    let blur = pixels.parse().ok().filter(|pixels| *pixels <= 40);
                    options.blur = blur.ok_or_else(|| format!("--blur is 0 to 40 pixels, not \"{pixels}\""))?;
                }
                ["--model", name] => options.model = Video::named(name)?,
                ["--frames", folder] => options.frames = Some((*folder).to_owned()),
                ["--accept", all] => options.accept = crate::frames::seconds("--accept", all)?,
                ["--after", take] => options.after = Some((*take).to_owned()),
                _ => {
                    return Err(format!(
                        "I do not know \"{}\": --guide, --blur, --model, --frames, --accept or --after",
                        pair.join(" ")
                    )
                    .into());
                }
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
    options: &Options,
    out: &mut impl io::Write,
) -> Result<(), Fault> {
    gate::pass(scene, path)?;
    fits(scene, path, options)?;
    let mut frames = match (&options.frames, split(path)) {
        (Some(folder), (file, Some(_))) => gate::finished(&crate::read(file)?, path, folder, &options.accept, out)?,
        (Some(folder), _) => gate::finished(scene, path, folder, &options.accept, out)?,
        (None, _) => Vec::new(),
    };
    let to = Path::new(to);
    fs::create_dir_all(to)?;
    if let Some(take) = &options.after {
        let last = to.join(BEFORE);
        end(take, &last)?;
        frames.retain(|(second, _)| *second > 0.02);
        frames.insert(0, (0.0, fs::canonicalize(last)?.to_string_lossy().into_owned()));
    }
    // Whoever packs by hand gets every file anew, also one that somebody has changed.
    let old = to.join(DRAWN);
    if old.exists() {
        fs::remove_file(old)?;
    }
    write(scene, path, to, options, Frames::Copied(&frames), out)?;
    let after = options.after.as_ref().map_or_else(String::new, |take| format!("{AFTER} {take}\n"));
    fs::write(to.join(PLAN), fingerprint(scene)? + "\n" + &after)?;
    Ok(())
}

/// The finished key frames of a pack.
#[derive(Clone, Copy)]
pub(crate) enum Frames<'a> {
    /// They are copied into it, so that the folder has everything.
    Copied(&'a [(f32, String)]),
    /// They stay where they are, or where they will be, by their way from the pack.
    Linked(&'a [(f32, String)]),
}

/// Writes the guide film, the words and the request. A film that would be the same is not drawn again.
pub(crate) fn write(
    scene: &Scene,
    path: &str,
    to: &Path,
    options: &Options,
    frames: Frames<'_>,
    out: &mut impl io::Write,
) -> Result<(), Fault> {
    let (Frames::Copied(given) | Frames::Linked(given)) = frames;
    let scene = &guided(scene);
    let packed = underpaint_pack::pack(scene, options.guide, &options.model, given);
    let mut pack = packed.map_err(|refused| refused.join("\n"))?;
    // The film goes first, then the pictures of the scene, then the frames, and then the recorded lines.
    let voices = underpaint_pack::recorded(scene);
    let (pictures, lines) = {
        let medias = &mut pack.request.medias;
        let first = medias.len() - voices.len();
        medias.split_at_mut(first)
    };
    let own = if matches!(frames, Frames::Copied(_)) { pictures.len() } else { pictures.len() - given.len() };
    copy(pictures[1..own].iter_mut(), path, to, 1)?;
    crate::recorded::copy(&voices, lines, path, to, &options.model)?;
    let (video, mark) = (to.join(FILM), to.join(DRAWN));
    let drawn = format!("{} {:?} {}", drawn(scene)?, options.guide, options.blur);
    if !video.is_file() || !says(&mark, &drawn) {
        let new = to.join("new.mp4");
        let name = new.to_str().ok_or("the name of the folder is not Unicode")?;
        film(std::slice::from_ref(scene), name, For::Model(options.guide, options.blur), None)?;
        // The same film keeps its time, so a take that was made with it still counts.
        if fs::read(&video).is_ok_and(|old| fs::read(&new).is_ok_and(|new| new == old)) {
            fs::remove_file(&new)?;
        } else {
            fs::rename(&new, &video)?;
        }
        fs::write(mark, drawn + "\n")?;
    }
    keep(&to.join("prompt.txt"), pack.request.prompt.as_bytes())?;
    keep(&to.join(REQUEST), (serde_json::to_string_pretty(&pack.request)? + "\n").as_bytes())?;
    let request = &pack.request;
    writeln!(out, "{} for {}: {} s", to.display(), request.model, request.duration)?;
    let words = Words { text: request.prompt.clone(), left_out: pack.left_out.clone() };
    count(&words, &options.model, out)?;
    for line in crate::tries::before(path)? {
        writeln!(out, "before: {line}")?;
    }
    writeln!(out, "{}", crate::look::short(scene))?;
    for line in &pack.unsaid {
        writeln!(out, "the model will make up: {line}")?;
    }
    Ok(())
}

/// Refuses a scene of which the model would leave out a part that nobody chose, and says in which takes it fits. Whoever
/// names a stretch has chosen.
fn fits(scene: &Scene, path: &str, options: &Options) -> Result<(), Fault> {
    let (file, None) = split(path) else { return Ok(()) };
    let scene = &guided(scene);
    let long: f32 = scene.shots.iter().map(|shot| shot.seconds).sum();
    let full = full(scene, options.guide, &options.model);
    if !full && long < f32::from(options.model.seconds[1]) + 0.02 {
        return Ok(());
    }
    let takes = underpaint_pack::takes(scene, options.guide, &options.model);
    let way = if takes.len() > 1 {
        let all = takes.iter().map(|take| {
            let text = underpaint_pack::write(&part(scene, *take), options.guide, &options.model).text;
            let (words, most) = (text.split_whitespace().count(), options.model.words);
            let still = if words > most { ", still too many: shorten what is in it, or move some of it" } else { "" };
            format!("  {}  {words} words of {most}{still}", join(file, *take))
        });
        format!(
            "Film it in {} takes. `underpaint prepare` packs all of them, and they can be made at once, because each ends on the key \
             frame that the next one begins on:\n{}",
            takes.len(),
            all.collect::<Vec<_>>().join("\n")
        )
    } else {
        "Shorten the looks and the acts.".to_owned()
    };
    Err(format!(
        "{path} is too full for one take of {}: it would leave things out, and nobody could choose which.\n{way}\nOr pack {} \
         to send all of it as it is",
        options.model.name,
        join(file, [0.0, long])
    )
    .into())
}

/// Writes the last frame of a take to a file.
fn end(take: &str, to: &Path) -> Result<(), Fault> {
    // The last frame that is written over all others of the last half second.
    let done = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-sseof", "-0.5", "-i", take, "-update", "1"])
        .arg(to)
        .status()
        .map_err(|error| format!("ffmpeg did not start ({error})"))?;
    if !done.success() || !to.is_file() {
        return Err(format!("{take}: ffmpeg could not read its last frame").into());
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
        let bytes = fs::read(&from).map_err(|error| format!("{}: {error}", from.display()))?;
        keep(&to.join(&name), &bytes)?;
        media.file = name;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use block_in_draw::Guide;

    use super::Options;

    #[test]
    fn the_guide_is_plain_and_sharp_unless_the_words_say_otherwise() {
        assert_eq!(Options::read(&[]).unwrap(), Options::new());
        assert_eq!((Options::new().guide, Options::new().blur), (Guide::Plain, 0));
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
