//! What the guide shows of each body, moment by moment, and why.

use std::io;

use block_in_lint::{Choice, Form, Shown, fidelity, shown};
use block_in_schema::{Likeness, Scene};
use serde::Serialize;

use crate::Fault;

/// All of it, for a program.
#[derive(Serialize)]
struct All {
    shapes: Vec<Shown>,
    soft: Vec<Choice>,
}

/// Writes every choice, in the order of the shots.
pub(crate) fn write(scene: &Scene, json: bool, out: &mut impl io::Write) -> Result<(), Fault> {
    let all = fidelity(scene);
    if json {
        let all = All { shapes: shown(scene), soft: all };
        return Ok(writeln!(out, "{}", serde_json::to_string_pretty(&all)?)?);
    }
    for Shown { who, shot, shape, blur, shape_by_hand, blur_by_hand, why, .. } in shown(scene) {
        let shape = match shape {
            Likeness::Box => "box",
            Likeness::Blob => "blob",
            Likeness::Body => "body",
        };
        let hand = |by_hand: bool| if by_hand { " by hand" } else { "" };
        let blur = if blur_by_hand { format!(", blur {blur} by hand") } else { String::new() };
        writeln!(out, "{shot:<16}{who:<14}{shape}{}{blur}. {why}", hand(shape_by_hand))?;
    }
    writeln!(out)?;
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
        "everything else is sharp. An entry in \"guide\" sets the shape or the blur of somebody, in one shot or in all. An entry in \
         \"blurs\" is for some seconds of a shot"
    )?;
    Ok(())
}
