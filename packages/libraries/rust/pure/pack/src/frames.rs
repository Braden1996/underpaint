//! What a video model is told about the finished frames that go with its request.

use crate::Media;
use crate::words::clock;

/// How near a frame is to the start or the end of the film when it is meant to be that very frame.
const THERE: f32 = 0.02;

/// The frames that the film begins and ends on, and the others with their seconds. They come last in the request, so the
/// numbers of the others stay the same however the service counts them.
pub(crate) fn ends(frames: &[(f32, String)], long: f32) -> (Vec<Media>, Vec<(f32, String)>) {
    let role = |time: f32| match time {
        time if time < THERE => Some("start_image"),
        time if time > long - THERE => Some("end_image"),
        _ => None,
    };
    let ends = frames.iter().filter_map(|(time, file)| Some(Media::new(role(*time)?, file)));
    (ends.collect(), frames.iter().filter(|(time, _)| role(*time).is_none()).cloned().collect())
}

/// Which images are frames of the film, and when each one is there.
pub(crate) fn between(before: usize, frames: &[(f32, String)]) -> Option<String> {
    let all: Vec<String> = (frames.iter().enumerate())
        .map(|(index, (time, _))| format!("image {} at {} seconds", before + index + 1, clock(*time)))
        .collect();
    (!all.is_empty()).then(|| {
        format!(
            "These images are finished frames of this film: {}. Each is there at its second, with its camera, its light, its \
             clothes and every thing in the room. Between two of them everything goes on without a stop or a leap.",
            all.join(", ")
        )
    })
}

/// That the film goes on where another take stops. A model that is not told begins with everybody at rest.
pub(crate) fn told(ends: &[Media]) -> Option<String> {
    let has = |role: &str| ends.iter().any(|one| one.role == role);
    let (which, way) = match (has("start_image"), has("end_image")) {
        (true, true) => ("begins exactly on its start image and ends exactly on its end image", "at both ends"),
        (true, false) => ("begins exactly on its start image", "in the first frame"),
        (false, true) => ("ends exactly on its end image", "in the last frame"),
        (false, false) => return None,
    };
    Some(format!(
        "This film {which}. It is a piece of a longer one, so {way} everybody and the camera are in full movement, at the speed of \
         the guide film: nobody starts, stops or waits there."
    ))
}

#[cfg(test)]
mod tests {
    use super::{between, ends, told};

    #[test]
    fn a_frame_at_an_end_is_the_one_that_the_film_ends_on() {
        let frames = [0.0, 2.5, 6.0].map(|time| (time, format!("{time}.png")));
        let (outer, inner) = ends(&frames, 6.0);
        assert_eq!(
            outer.iter().map(|one| (one.role, one.file.as_str())).collect::<Vec<_>>(),
            [("start_image", "0.png"), ("end_image", "6.png")]
        );
        assert!(between(2, &inner).unwrap().contains("image 3 at 2.5 seconds"));
        assert!(told(&outer).unwrap().contains("begins exactly on its start image and ends exactly"));
        assert_eq!((told(&[]), between(0, &[])), (None, None));
    }
}
