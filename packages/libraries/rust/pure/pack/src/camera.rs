//! What a video model reads about the camera of a shot.

use block_in_schema::{Move, Operator, Scene, Shot};

use crate::words::subject;

pub(crate) const STILL: &str = "The camera stays where it is, without a tilt or a pan.";
pub(crate) const PATH: &str = "The camera travels exactly the way of the rehearsal, in one unbroken move.";

pub(crate) fn camera(scene: &Scene, shot: &Shot) -> String {
    if let Some(rig) = &shot.rig {
        if let Some([from, seconds]) = rig.clock {
            let first = (shot.from - from) / seconds * 100.0;
            let last = first + shot.seconds / seconds * 100.0;
            return format!("Follow only {first:.1}–{last:.1}% of this continuous move: {}.", rig.summary());
        }
        // The compact prompt already numbers each shot and marks the cuts.
        if !scene.direction.is_empty() {
            return format!("Without cutting, {}.", rig.summary());
        }
        return format!("In one continuous shot, {}.", rig.summary());
    }
    if !shot.path.is_empty() {
        return PATH.to_owned();
    }
    let has = |one: Move| shot.moves.contains(&one);
    if has(Move::Lead) || has(Move::Chase) {
        let way = if has(Move::Lead) { "runs backwards just ahead of" } else { "follows close behind" };
        let shakes = if shot.operator == Operator::Handheld { ", with small natural shakes" } else { "" };
        return format!(
            "The camera {way} {}, along the same way and round the same corners, in one unbroken move{shakes}.",
            subject(scene, &shot.of)
        );
    }
    let still = shot.moves.is_empty();
    let holds = match shot.operator {
        // One model starts a held shot on the hands and tilts up to the face when nobody forbids it.
        Operator::Locked | Operator::Tripod if still => STILL,
        Operator::Locked | Operator::Tripod => "The camera moves on its own, smoothly.",
        Operator::Dolly => "The camera rolls smoothly along.",
        Operator::Steadicam => "The camera drifts along.",
        Operator::Handheld => "The camera is handheld, with small natural shakes.",
    };
    let moves = shot.moves.iter().map(|one| match one {
        Move::PushIn => " It pushes in slowly.",
        Move::PullOut => " It pulls out slowly.",
        Move::OrbitLeft => " It orbits to the left.",
        Move::OrbitRight => " It orbits to the right.",
        Move::CraneUp => " It cranes up.",
        Move::CraneDown => " It cranes down.",
        Move::ZoomIn => " It zooms in.",
        Move::ZoomOut => " It zooms out.",
        Move::Lead | Move::Chase => "",
        Move::DollyZoom => " It makes a dolly zoom: the subject keeps its size while the background stretches.",
    });
    std::iter::once(holds).chain(moves).collect()
}

#[cfg(test)]
mod tests {
    use block_in_draw::Guide;
    use block_in_schema::{Direction, from_json};

    #[test]
    fn both_prompt_modes_keep_the_rig_description() {
        let mut scene = from_json(
            br#"{
            "version":1,"id":"move","fps":24,"props":[{"id":"post","at":[0,0],"size":[1,1,2]}],
            "shots":[{"id":"first","from":0,"seconds":3,"of":"post","size":"wide","lens":36,
            "rig":{"base":{"kind":"subject"},"cues":[{"kind":"orbit","degrees":180}]}}]
        }"#,
        )
        .unwrap();
        for _ in 0..2 {
            let prompt = crate::prompt(&scene, Guide::Plain);
            assert!(prompt.contains("orbit 180°") && !prompt.contains(super::STILL), "{prompt}");
            scene.direction.push(Direction::Fixed { what: "post".to_owned(), speed: 0.0 });
        }
    }
}
