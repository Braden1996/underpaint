//! Look up a name in the same declarations used for the topic pages.

use std::collections::BTreeSet;

use super::{LIBRARY, declarations, listing};
use crate::types::camera_variant;

/// Return all definitions of this exact SDK name, including local types and their scope.
/// Some names (Spot, About) have different meanings in different modules.
pub fn symbol(name: &str) -> Option<String> {
    let mut known = BTreeSet::new();
    let mut sections = Vec::new();
    for (file, source) in LIBRARY {
        let topic = file.trim_end_matches(".ts");
        for (access, title, content) in declarations(topic, source) {
            if title == name {
                let (_, qualifier) = access.row();
                sections.push(format!("## {name}{qualifier}\n\nFrom `underpaint sdk {topic}`\n\n{content}"));
            }
            if title.starts_with(char::is_uppercase) {
                known.insert(title);
            }
        }
    }
    if sections.is_empty() {
        return None;
    }

    // Generic Options<...> alone would force readers to search the full union for the fields.
    if let Some((kind, code)) = name.strip_prefix("camera.").and_then(camera_variant) {
        let fields = listing("text", &code);
        sections.push(format!("The helper supplies `kind` and returns this `{kind}` value.\n\n{fields}\n"));
    }
    let mut result = sections.join("\n");
    let related = result
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|word| *word != name && known.contains(*word))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|word| format!("`underpaint sdk {word}`"))
        .collect::<Vec<_>>();
    if !related.is_empty() {
        result.extend(["\nRelated types · ", &related.join(", "), "\n"]);
    }
    let more = match name {
        "Motion" => {
            "\nFor actor and prop references see `underpaint sdk MotionOptions`. For examples run `underpaint sdk moving`.\n"
        }
        "MotionOptions" => "\nFor contact examples run `underpaint sdk moving`.\n",
        "Body" | "Cause" => "\nFor examples run `underpaint sdk causes`.\n",
        "CameraMotion" | "FilmLanguage" | "Profile" | "Genre" => {
            "\nFor the directing catalogue run `underpaint sdk language`.\n"
        }
        _ => "",
    };
    result.push_str(more);
    Some(result)
}
