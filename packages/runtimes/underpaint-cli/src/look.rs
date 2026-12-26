//! How far the look of a scene is decided, and what to settle next.

use std::io;

use block_in_lint::{Look, look};
use block_in_schema::Scene;

use crate::Fault;

/// What is said of the look in one line, beside something else.
pub(crate) fn short(scene: &Scene) -> String {
    let Look { score, gaps, .. } = look(scene);
    let first = gaps.first().map_or_else(String::new, |gap| format!(" First: {}. {}", gap.message, gap.fix));
    format!("the look is {score:.0} of 100 decided.{first}")
}

/// Writes the score of every shot, and then what is missing, the most useful first.
pub(crate) fn write(scene: &Scene, json: bool, out: &mut impl io::Write) -> Result<(), Fault> {
    let look = look(scene);
    if json {
        return Ok(writeln!(out, "{}", serde_json::to_string_pretty(&look)?)?);
    }
    writeln!(out, "{:.0} of 100", look.score)?;
    for shot in &look.shots {
        let parts = shot.parts.iter().map(|(part, points)| format!("{part:?} {points:.0}").to_lowercase());
        writeln!(out, "{:<16}{:>4.0}  {}", shot.shot, shot.score, parts.collect::<Vec<_>>().join(", "))?;
    }
    // What is worth less than half a point is not worth a line.
    for gap in look.gaps.iter().filter(|gap| gap.worth >= 0.5) {
        writeln!(out, "\n+{:.0}  {}: {}", gap.worth, gap.shots.join(", "), gap.message)?;
        writeln!(out, "     fix: {}", gap.fix)?;
    }
    if look.gaps.is_empty() {
        writeln!(out, "nothing is missing")?;
    }
    Ok(())
}
