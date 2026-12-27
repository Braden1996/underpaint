//! What touches what in a scene, for whoever makes its sounds and its cuts.

use std::io;

use block_in_motion::{Impact, Kind, Stage};
use block_in_schema::{Material, Scene};
use serde_json::{Value, json};

use crate::Fault;

/// Joules from which on a blow is in the short list.
const HEARD: f32 = 5.0;

pub(crate) fn write(scene: &Scene, json: bool, out: &mut impl io::Write) -> Result<(), Fault> {
    let stage = Stage::new(scene);
    let all = stage.impacts();
    let steps = stage.steps();
    if json {
        let steps: Vec<Value> = steps
            .iter()
            .map(|step| {
                json!({ "kind": "step", "time": short(step.time), "who": step.who, "foot": if step.right { "right" } else { "left" },
                    "at": step.at.to_array().map(short), "speed": short(step.speed), "hitsMaterial": scene.ground.material })
            })
            .collect();
        let impacts = all.iter().map(record).collect::<Vec<_>>();
        let whole = json!({ "scene": scene.id, "causes": scene.causes, "impacts": impacts, "steps": steps });
        writeln!(out, "{}", serde_json::to_string_pretty(&whole)?)?;
        return Ok(());
    }
    for cause in &scene.causes {
        writeln!(out, "{:>6.2} s  cause {}: {}", cause.at, cause.id, cause.does)?;
    }
    let loud: Vec<&Impact> = all.iter().filter(|one| one.speed <= 0.0 || energy(one) >= HEARD).collect();
    for one in &loud {
        let cause = one.cause.as_ref().map_or_else(String::new, |cause| format!(", because of {cause}"));
        let long = if one.end > one.start { format!(" for {:.1} s", one.end - one.start) } else { String::new() };
        writeln!(
            out,
            "{:>6.2} s  {:<6}{} with {}{long}: {:.0} kg at {:.1} m/s, {:.0} J{cause}",
            one.start,
            one.kind.name(),
            one.what,
            one.with,
            one.mass,
            one.speed,
            energy(one),
        )?;
    }
    let quiet = all.len() - loud.len();
    writeln!(
        out,
        "{} contacts, {quiet} of them too soft for this list, and {} steps of people",
        all.len(),
        steps.len()
    )?;
    Ok(())
}

pub(crate) fn record(one: &Impact) -> Value {
    let speeds: Vec<[f64; 2]> = one.speeds.iter().map(|two| two.map(short)).collect();
    json!({
        "kind": one.kind.name(), "time": short(one.start), "end": short(one.end), "what": one.what, "hits": one.with,
        "material": one.material, "hitsMaterial": one.on.map(|on: Material| json!(on)), "breaks": one.kind == Kind::Break, "at": one.at.to_array().map(short),
        "speed": short(one.speed), "mass": short(one.mass), "impulse": short(one.impulse), "energy": short(energy(one)),
        "cause": one.cause, "speeds": speeds,
    })
}

fn energy(one: &Impact) -> f32 {
    0.5 * one.mass * one.speed * one.speed
}

/// To a thousandth, so that the file is short and the same everywhere.
fn short(number: f32) -> f64 {
    (f64::from(number) * 1000.0).round() / 1000.0
}
