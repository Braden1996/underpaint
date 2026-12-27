//! A quick pass through decoded frames. No detector, rendering, network or judge model.
use std::io::Write;
use std::process::ExitCode;

use block_in_draw::COLOURS;
use block_in_schema::Scene;
use serde_json::{Value, json};
use underpaint_pack::flow;

use crate::review::{change, watch};
use crate::{Fault, Outcome};

/// Mean difference of one code value out of 255. Camera noise can still hide a pause.
const STILL: f32 = 1.0 / 255.0;
/// Fraction of a second for which a near-static passage is worth inspecting.
const HOLD: f32 = 0.3;

pub(crate) fn run(scene: &Scene, args: &[&str], out: &mut impl Write) -> Outcome {
    let clay = args.first() == Some(&"--clay");
    let videos = if clay { &args[1..] } else { args };
    if videos.is_empty() {
        return Err("pulse needs at least one video".into());
    }
    let mut results = Vec::new();
    for path in videos {
        results.push(measure(scene, path, clay)?);
    }
    writeln!(out, "{}", serde_json::to_string_pretty(&results)?)?;
    Ok(ExitCode::SUCCESS)
}

fn measure(scene: &Scene, path: &str, clay: bool) -> Result<Value, Fault> {
    let mut changes = Vec::new();
    let mut previous = Vec::new();
    let mut paint = Vec::new();
    watch(scene, path, |rgb| {
        changes.push(if previous.is_empty() { 0.0 } else { change(&previous, rgb) });
        previous.clear();
        previous.extend_from_slice(rgb);
        if clay {
            paint.push(coverage(rgb));
        }
    })?;
    Ok(report(scene, path, &changes, &paint))
}

// The sample order is fixed. Normalising by the brightest channel removes shading.
// Grey, ambiguous hues and dark pixels give no evidence. Tinted scenery may share a person's colour.
fn coverage(rgb: &[u8]) -> [f32; COLOURS.len()] {
    let mut amounts = [0.0; COLOURS.len()];
    let mut samples = 0.0;
    for pixel in rgb.as_chunks::<3>().0.iter().step_by(17) {
        samples += 1.0;
        let bright = f32::from(pixel[0].max(pixel[1]).max(pixel[2]));
        if bright < 32.0 {
            continue;
        }
        let mut best = 0.075;
        let mut nearest = None;
        for (index, (_, tint)) in COLOURS.iter().enumerate() {
            let mut error = 0.0;
            for (channel, base) in pixel.iter().zip(tint) {
                let d = f32::from(*channel) / bright - base;
                error += d * d;
            }
            if error < best {
                best = error;
                nearest = Some(index);
            }
        }
        if let Some(index) = nearest {
            amounts[index] += 1.0;
        }
    }
    if samples > 0.0 { amounts.map(|n| n / samples) } else { amounts }
}

fn report(scene: &Scene, path: &str, changes: &[f32], paint: &[[f32; COLOURS.len()]]) -> Value {
    let fps = f32::from(scene.fps.max(1));
    let time = |frame: usize| f32::from(u16::try_from(frame).unwrap_or(u16::MAX)) / fps;
    let measured = flow(changes);
    let times = |frames: Vec<usize>| frames.into_iter().map(time).collect::<Vec<_>>();
    let review = underpaint_pack::review(scene, time(changes.len()), &times(measured.cuts));
    let mut shots = Vec::new();
    let mut first = 0;
    for (shot, asked) in scene.shots.iter().zip(&review.questions) {
        let [start, end] = asked.film;
        let mut last = first;
        while last < changes.len() && time(last) < end {
            last += 1;
        }
        let mut hold = None;
        let mut holds = Vec::new();
        let mut activity = Vec::new();
        for (at, &value) in changes.iter().enumerate().take(last).skip(first + 1) {
            activity.push(value);
            if value <= STILL {
                hold.get_or_insert_with(|| time(at - 1));
            } else if let Some(since) = hold.take()
                && time(at - 1) - since >= HOLD
            {
                holds.push([since, time(at - 1)]);
            }
        }
        if let Some(since) = hold
            && time(last.saturating_sub(1)) - since >= HOLD
        {
            holds.push([since, time(last - 1)]);
        }
        activity.sort_by(f32::total_cmp);
        let mut summary = json!({"shot":shot.id,"planned":[start,end],"frames":last-first,
            "median_change":activity.get(activity.len()/2),"still_intervals":holds});
        if !paint.is_empty()
            && last > first
            && let Some(index) = scene.cast.iter().position(|person| person.id == shot.of)
            && let Some((colour, _)) = COLOURS.get(index)
        {
            let mut fractions: Vec<_> = paint[first..last].iter().map(|row| row[index]).collect();
            fractions.sort_by(f32::total_cmp);
            let median = fractions[fractions.len() / 2];
            let flag = if median < 0.001 {
                Some("check missing subject or very wide framing")
            } else if median > 0.65 {
                Some("check extreme crop")
            } else {
                None
            };
            summary["guide_subject"] =
                json!({"name":shot.of,"colour":colour,"median_frame_share":median,"inspect":flag});
        }
        shots.push(summary);
        first = last;
    }
    json!({"video":path,"scene":scene.id,"fps":scene.fps,"planned_seconds":review.planned_seconds,
        "seconds":review.seconds,"duration_error":review.seconds-review.planned_seconds,
        "cuts":review.cuts,"extra_cuts":review.extra,"jumps":times(measured.leaps),
        "repeated_frames":times(measured.repeats),"shots":shots})
}

#[cfg(test)]
mod tests {
    use super::{coverage, report};
    use block_in_schema::from_json;

    #[test]
    fn colour_survives_unlit_shadows_but_grey_is_unknown() {
        assert_eq!(coverage(&[185, 42, 32])[0], 1.0);
        assert_eq!(coverage(&[31, 66, 155])[1], 1.0);
        assert_eq!(coverage(&[80, 80, 80]), [0.0; 6]);
    }

    #[test]
    fn a_pause_ends_at_the_cut_and_a_missing_shot_stays_unknown() {
        let scene = from_json(
            br#"{"version":1,"id":"test","fps":24,"cast":[{"id":"runner","height":1.8,"at":[0,0],"facing":0}],
            "shots":[{"id":"still","of":"runner","from":0,"seconds":1,"size":"wide","lens":24},
            {"id":"later","of":"runner","from":1,"seconds":1,"size":"wide","lens":24}]}"#,
        )
        .unwrap();
        let mut changes = [0.0; 24];
        changes[2] = 0.4;
        let review = report(&scene, "test", &changes, &[[0.0; 6]; 24]);
        let first = &review["shots"][0];
        assert!(first["still_intervals"][0][0].is_number());
        assert!(first["guide_subject"]["inspect"].is_string());
        assert!(review["shots"][1]["median_change"].is_null());
        assert_eq!(review["duration_error"], -1.0);
    }
}
