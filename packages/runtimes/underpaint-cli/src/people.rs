//! Finds people in finished pictures, with a free model on this computer. No picture leaves it.
//!
//! The model is YOLOX-m, under the Apache 2.0 licence. It is fetched once, about 100 MB. It says that somebody is there, and not
//! who, and it knows nothing of heads or hands.

use underpaint_draw::Picture;
use underpaint_facts::Frame;
use underpaint_pack::Found;

use crate::Fault;
use crate::local::{Local, cache, reason};

const FINDER: Local = Local {
    name: "the finder of people",
    work: "found people",
    file: "find-people.mjs",
    script: include_str!("find-people.effect.mjs"),
    package: "onnxruntime-node",
    version: "1.31.1",
};

/// Everybody in each of these pictures, which all have one size.
pub(crate) fn find(pictures: &[&Picture]) -> Result<Vec<Vec<Found>>, Fault> {
    let Some(first) = pictures.first() else { return Ok(Vec::new()) };
    let (width, height, count) = (first.width, first.height, pictures.len());
    let mut input = serde_json::to_vec(&serde_json::json!({ "width": width, "height": height, "count": count }))?;
    input.push(b'\n');
    for picture in pictures {
        input.extend(&picture.rgb);
    }
    let done = FINDER.run(&cache("people", "UNDERPAINT_PEOPLE")?, &input)?;
    if !done.status.success() {
        return Err(format!("nobody could be looked for: {}", reason(&done.stderr)).into());
    }
    let all: Vec<Vec<[f32; 5]>> = serde_json::from_slice(&done.stdout)?;
    let one = |[left, top, right, bottom, sure]: [f32; 5]| Found { frame: Frame { left, top, right, bottom }, sure };
    Ok(all.into_iter().map(|some| underpaint_pack::found(some.into_iter().map(one).collect())).collect())
}
