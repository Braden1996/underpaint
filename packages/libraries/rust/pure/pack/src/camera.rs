//! What a video model reads about the camera of a shot.

use block_in_schema::{Move, Operator, Scene, Shot};

use crate::words::subject;

pub(crate) const STILL: &str = "The camera stays where it is, without a tilt or a pan.";
pub(crate) const PATH: &str = "The camera travels exactly the way of the rehearsal, in one unbroken move.";

pub(crate) fn camera(scene: &Scene, shot: &Shot) -> String {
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
