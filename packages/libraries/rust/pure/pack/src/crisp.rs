//! Words for a picture without the parts that ask for a soft one.

use crate::words::sentence;

/// Words that ask for a soft picture.
const SOFT: [&str; 6] = ["blur", "out of focus", "soft focus", "bokeh", "shutter", "speed line"];

/// The words without the parts that ask for a soft picture. A part ends at a comma or at the end of a sentence.
pub(crate) fn crisp(text: &str, left_out: &mut Vec<String>) -> String {
    let soft = |part: &str| SOFT.iter().any(|word| part.to_lowercase().contains(word));
    if !soft(text) {
        return text.to_owned();
    }
    let sentences = text.split_inclusive(". ").filter_map(|line| {
        let mut kept = Vec::new();
        for part in line.trim_end().trim_end_matches('.').split(", ") {
            if soft(part) { left_out.push(part.trim().to_owned()) } else { kept.push(part) }
        }
        (!kept.is_empty()).then(|| sentence(&kept.join(", ")))
    });
    sentences.collect::<Vec<_>>().join(" ")
}
