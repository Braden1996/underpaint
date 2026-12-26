//! What the guide shows of each body, moment by moment, and why.

use std::io;

use block_in_lint::{Form, fidelity};
use block_in_schema::Scene;

use crate::Fault;

/// Writes every choice, in the order of the shots.
pub(crate) fn write(scene: &Scene, json: bool, out: &mut impl io::Write) -> Result<(), Fault> {
    let all = fidelity(scene);
    if json {
        return Ok(writeln!(out, "{}", serde_json::to_string_pretty(&all)?)?);
    }
    for one in &all {
        let form = match one.form {
            Form::Block => "soft block",
            Form::Head => "soft body",
            Form::Thing => "soft thing",
            Form::Picture => "soft picture",
        };
        let who = if one.blur.of.is_empty() { "all of it".to_owned() } else { one.blur.of.join(", ") };
        let shot = one.blur.shot.as_deref().unwrap_or_default();
        writeln!(out, "{form:<13}{:>5.1} to {:<5.1}{shot}: {who}. {}", one.blur.start, one.blur.end, one.why)?;
    }
    for blur in &scene.blurs {
        let who = if blur.of.is_empty() { "all of it".to_owned() } else { blur.of.join(", ") };
        let form = if blur.amount > 0.0 { "soft by hand" } else { "kept sharp" };
        writeln!(out, "{form:<13}{:>5.1} to {:<5.1}{who}. {}", blur.start, blur.end, blur.does)?;
    }
    writeln!(
        out,
        "everything else is a plain solid. An entry in \"blurs\" takes the place of a choice, and with \"amount\": 0 it keeps \
         somebody sharp"
    )?;
    Ok(())
}
