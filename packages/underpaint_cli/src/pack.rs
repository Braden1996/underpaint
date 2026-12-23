//! A folder that holds everything for one generation.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;

use underpaint_draw::Guide;
use underpaint_lint::{Severity, lint};
use underpaint_pack::FILM;
use underpaint_schema::Scene;

use crate::Fault;
use crate::film::{For, film};

/// Writes the pack of the scene at `path` to the folder `to`.
pub(crate) fn pack(scene: &Scene, path: &str, to: &str, guide: Guide, out: &mut impl io::Write) -> Result<(), Fault> {
    let errors = lint(scene).iter().filter(|finding| finding.severity == Severity::Error).count();
    if errors > 0 {
        return Err(format!("{path}: {errors} errors. Run `underpaint check` first").into());
    }
    let mut pack = underpaint_pack::pack(scene, guide).map_err(|refused| refused.join("\n"))?;
    let to = Path::new(to);
    fs::create_dir_all(to)?;
    let beside = Path::new(path).parent().unwrap_or_else(|| Path::new(""));
    let pictures = pack.request.medias.iter_mut().filter(|media| media.role == "image_references");
    for (index, media) in pictures.enumerate() {
        let from = beside.join(&media.file);
        let kind = from.extension().and_then(OsStr::to_str).unwrap_or("png");
        let name = format!("image-{}.{kind}", index + 1);
        fs::copy(&from, to.join(&name)).map_err(|error| format!("{}: {error}", from.display()))?;
        media.file = name;
    }
    let video = to.join(FILM);
    let frames = film(scene, video.to_str().ok_or("the name of the folder is not Unicode")?, For::Model(guide))?;
    fs::write(to.join("prompt.txt"), &pack.request.prompt)?;
    fs::write(to.join("request.json"), serde_json::to_string_pretty(&pack.request)? + "\n")?;
    let request = &pack.request;
    writeln!(out, "{} for {}: {} s, {frames} frames", to.display(), request.model, request.duration)?;
    for line in &pack.unsaid {
        writeln!(out, "the model will make up: {line}")?;
    }
    Ok(())
}
