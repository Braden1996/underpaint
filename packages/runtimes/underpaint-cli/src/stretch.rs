//! A stretch of a scene, by its seconds of the film: `night.ts@5-10`. Every command that takes a scene takes one.

use std::path::Path;

/// The file, and the seconds if the path names any.
pub(crate) fn split(path: &str) -> (&str, Option<[f32; 2]>) {
    let seconds = |text: &str| {
        let (from, to) = text.split_once('-')?;
        let (from, to): (f32, f32) = (from.parse().ok()?, to.parse().ok()?);
        (from >= 0.0 && to > from).then_some([from, to])
    };
    match path.rsplit_once('@') {
        Some((file, text)) if !Path::new(path).exists() => {
            seconds(text).map_or((path, None), |stretch| (file, Some(stretch)))
        }
        _ => (path, None),
    }
}

/// The same path with the seconds of a take.
pub(crate) fn join(path: &str, [from, to]: [f32; 2]) -> String {
    format!("{path}@{}", name([from, to]))
}

/// "5-10".
pub(crate) fn name([from, to]: [f32; 2]) -> String {
    format!("{}-{}", underpaint_pack::clock(from), underpaint_pack::clock(to))
}

#[cfg(test)]
mod tests {
    use super::{join, split};

    #[test]
    fn a_path_may_name_a_stretch() {
        assert_eq!(split("a/night.ts@5-10.5"), ("a/night.ts", Some([5.0, 10.5])));
        assert_eq!(join("night.ts", [0.0, 5.0]), "night.ts@0-5");
        for whole in ["night.ts", "me@home/night.ts", "night.ts@10-5", "night.ts@soon"] {
            assert_eq!(split(whole), (whole, None));
        }
    }
}
