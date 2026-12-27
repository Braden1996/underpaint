//! Check written controls before solving geometry. Even an intentional shot needs an unambiguous camera.

use block_in_facts::camera;
use block_in_motion::Stage;
use block_in_schema::{Angle, CameraAnchor, CameraBase, CameraCue, CameraRig, Scene, Shot, Side};
use glam::Vec3;

use crate::{Finding, Rule, Severity};

pub(super) fn check(scene: &Scene) -> Vec<Finding> {
    scene.shots.iter().filter_map(|shot| check_shot(scene, shot, shot.rig.as_ref()?)).collect()
}

fn error(shot: &Shot, at: f32, message: impl Into<String>, fix: impl Into<String>) -> Finding {
    Finding {
        rule: Rule::InvalidRig,
        severity: Severity::Error,
        who: shot.id.clone(),
        at,
        measured: None,
        limit: None,
        message: message.into(),
        fix: fix.into(),
    }
}

fn check_shot(scene: &Scene, shot: &Shot, rig: &CameraRig) -> Option<Finding> {
    let fail = |message: &str, fix: &str| Some(error(shot, shot.from, message, fix));
    if !shot.moves.is_empty() || !shot.path.is_empty() {
        return fail("the rig has a second camera trajectory", "remove move and path from this shot");
    }
    let angled = shot.angle != Angle::EyeLevel && !matches!(rig.base, CameraBase::Group { .. });
    if !matches!(rig.base, CameraBase::Subject)
        && (shot.over.is_some() || shot.toward.is_some() || angled || shot.side != Side::Front)
    {
        return fail(
            "only a subject rig uses side, over or toward, and only subject and group rigs use angle",
            "remove the unsupported fields or use the subject base",
        );
    }
    let [from, seconds] = rig.clock.unwrap_or([shot.from, shot.seconds]);
    if ![from, seconds, shot.from, shot.seconds, shot.lens, from + seconds].into_iter().all(f32::is_finite)
        || shot.lens <= 0.0
        || shot.seconds <= 0.0
        || seconds <= 0.0
        || from < 0.0
        || from > shot.from
        || shot.from + shot.seconds > from + seconds + 0.0001
    {
        return fail(
            "invalid shot, lens or original rig clock",
            "use positive seconds and millimetres, a nonnegative start and omit clock on a whole shot",
        );
    }
    if let Some(problem) = base(scene, shot, &rig.base) {
        return Some(problem);
    }
    for (index, &cue) in rig.cues.iter().enumerate() {
        let [start, end] = cue.timing().0;
        if !(0.0..=1.0).contains(&start) || !(0.0..=1.0).contains(&end) || start >= end {
            return Some(error(
                shot,
                shot.from,
                format!("rig.cues[{index}] needs an increasing span within the shot"),
                "set span to [0, 1] or an increasing part of that interval",
            ));
        }
        let amount = cue.amount();
        if !amount.is_finite() || (writes_lens(cue) || writes_distance(cue)) && amount <= 0.0 {
            return Some(error(
                shot,
                from + start * seconds,
                format!("invalid amount for {} in rig.cues[{index}]", cue.name()),
                "use a finite number, strictly positive for distanceRatio and lens",
            ));
        }
        for (prior, &other) in rig.cues[..index].iter().enumerate() {
            if std::mem::discriminant(&cue) == std::mem::discriminant(&other)
                || (writes_lens(cue) && writes_lens(other))
                || (writes_distance(cue) && writes_distance(other))
            {
                let [a, b] = other.timing().0;
                let (left, right) = (a.max(start), b.min(end));
                if left < right {
                    let (begin, finish) = (from + left * seconds, from + right * seconds);
                    return Some(error(
                        shot,
                        begin,
                        format!(
                            "rig.cues[{prior}] and rig.cues[{index}] both write the same channel from {begin:.3} to {finish:.3} s"
                        ),
                        format!("split their spans at a common boundary, or remove rig.cues[{index}]"),
                    ));
                }
                if a > start {
                    return Some(error(
                        shot,
                        from + start * seconds,
                        format!("rig.cues[{index}] runs before rig.cues[{prior}] on the same channel"),
                        format!("move rig.cues[{index}] before rig.cues[{prior}]"),
                    ));
                }
            }
        }
    }
    None
}

const fn writes_lens(cue: CameraCue) -> bool {
    matches!(cue, CameraCue::Zoom { .. } | CameraCue::DollyZoom { .. })
}

const fn writes_distance(cue: CameraCue) -> bool {
    matches!(cue, CameraCue::Dolly { .. } | CameraCue::DollyZoom { .. })
}

fn base(scene: &Scene, shot: &Shot, base: &CameraBase) -> Option<Finding> {
    let fail = |message: &str, fix: &str| Some(error(shot, shot.from, message, fix));
    let person = |name: &str| scene.cast.iter().any(|item| item.id == name);
    let prop = |name: &str| scene.props.iter().any(|item| item.id == name);
    let finite = |point: &[f32; 3]| point.iter().all(|value| value.is_finite());
    let same = |a, b| Vec3::from_array(a).distance_squared(Vec3::from_array(b)) <= 1e-10;
    let valid = |time: &f32| time.is_finite() && *time >= 0.0;
    match base {
        CameraBase::Subject => {
            if shot.over.as_ref().is_some_and(|name| !person(name) || *name == shot.of) {
                return fail("the shoulder needs another person", "set over to the other actor's id");
            }
        }
        CameraBase::Fixed { eye, at } => {
            if !finite(eye) || !finite(at) || same(*eye, *at) {
                return fail("the fixed camera has no direction", "choose two different finite points for eye and at");
            }
        }
        CameraBase::Route { offset, smoothing, look_ahead, delay } => {
            if !finite(offset) || ![smoothing, look_ahead, delay].into_iter().all(valid) {
                return fail("invalid route offset or time", "use finite metres and nonnegative seconds");
            }
        }
        CameraBase::Mount { host, anchor, offset, aim, smoothing, .. } => {
            let present = if *anchor == CameraAnchor::Prop { prop(host) } else { person(host) };
            if !present {
                return fail(
                    &format!("no {anchor:?} anchor on {host}"),
                    "use prop on a named prop or eyes, head or chest on a named actor",
                );
            }
            if !finite(offset) || aim.as_ref().is_some_and(|at| !finite(at) || same(*at, *offset)) || !valid(smoothing)
            {
                return fail(
                    "invalid mount or zero length aim",
                    "use distinct finite local points and nonnegative smoothing",
                );
            }
        }
        CameraBase::Group { targets, margin, headroom, screen } => {
            if targets.is_empty() {
                return fail("the group has no other targets", "add a second subject to targets");
            }
            for (index, target) in targets.iter().enumerate() {
                if (!person(target) && !prop(target))
                    || *target == shot.of
                    || targets[..index].contains(target)
                    || shot.without.contains(target)
                {
                    return fail(
                        &format!("unavailable or repeated group target {target}"),
                        "name each other visible actor or prop once",
                    );
                }
            }
            if !valid(margin)
                || !valid(headroom)
                || !screen.iter().all(|value| value.is_finite())
                || screen[0] <= *margin
                || screen[0] >= 1.0 - margin
                || screen[1] <= margin + headroom
                || screen[1] >= 1.0 - margin
            {
                return fail(
                    "group centre outside its safe margins",
                    "use margin 0.08, headroom 0 and screen [0.5, 0.5]",
                );
            }
        }
    }
    None
}

/// Dynamic anchors can coincide even with finite inputs. Check frame times and the closing pose.
pub(super) fn aims(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let fps = f32::from(scene.fps.max(1));
    scene
        .shots
        .iter()
        .filter(|shot| shot.rig.is_some())
        .filter_map(|shot| {
            let times = (0_u16..u16::MAX).map(|frame| f32::from(frame) / fps).take_while(|dt| *dt < shot.seconds);
            let at = times
                .chain([shot.seconds])
                .map(|dt| shot.from + dt)
                .find(|&time| camera(stage, shot, time).is_none())?;
            Some(error(
                shot,
                at,
                "the rig cannot resolve a finite view of its subject",
                "check the subject and anchor, separate the eye from the aim and keep the lens positive",
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use block_in_schema::from_json;

    use crate::{Finding, Rule, lint};

    fn test(base: &str, cues: &str, extra: &str) -> Vec<Finding> {
        let text = format!(
            r#"{{
            "version":1,"id":"move","fps":24,
            "props":[{{"id":"stone","at":[0,0],"size":[1,1,2]}}],
            "shots":[{{"id":"rock","from":2,"seconds":4,"of":"stone","size":"full","lens":36,
                {extra} "rig":{{"base":{base},"cues":[{cues}]}}}}]
        }}"#
        );
        let scene = from_json(text.as_bytes()).unwrap();
        lint(&scene)
    }

    const FIXED: &str = r#"{"kind":"fixed","eye":[0,-8,1],"at":[0,0,1]}"#;

    #[test]
    fn a_clean_rig_is_quiet_and_two_channels_can_run_at_once() {
        let cues = r#"{"kind":"orbit","degrees":15,"span":[0,0.5]},
        {"kind":"orbit","degrees":-15,"span":[0.5,1]},{"kind":"dolly","distanceRatio":0.9}"#;
        let found = test(FIXED, cues, r#""angle":"eye level","side":"front","#);
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_dolly_zoom_conflicts_with_both_channels_and_names_the_overlap() {
        for cue in
            [r#"{"kind":"zoom","lens":52,"span":[0.25,1]}"#, r#"{"kind":"dolly","distanceRatio":2,"span":[0.25,1]}"#]
        {
            let cues = format!(r#"{{"kind":"dollyZoom","distanceRatio":0.7,"span":[0,0.5]}},{cue}"#);
            let found = test(FIXED, &cues, "");
            assert_eq!(found[0].rule, Rule::InvalidRig);
            assert!((found[0].at - 3.0).abs() < 1e-5);
            assert!(["cues[0]", "cues[1]", "3.000", "4.000"].iter().all(|n| found[0].message.contains(n)));
        }
    }

    #[test]
    fn group_visibility_includes_the_second_subject() {
        let mut scene = from_json(
            br#"{
            "version":1,"id":"pair","fps":12,
            "props":[{"id":"a","at":[-1.5,0],"size":[1,1,2]},{"id":"b","at":[1.5,0],"size":[1,1,2]}],
            "shots":[{"id":"both","from":0,"seconds":1,"of":"a","size":"wide","lens":36,
                "rig":{"base":{"kind":"group","targets":["b"]}}}]
        }"#,
        )
        .unwrap();
        let found = lint(&scene);
        assert!(found.is_empty(), "{found:?}");
        let mut wall = scene.props[0].clone();
        wall.at = [1.1, -1.5];
        wall.id = "wall".into();
        wall.size = [2.0, 0.2, 3.0];
        scene.props.push(wall);
        let found = lint(&scene);
        assert!(found.iter().any(|f| f.rule == Rule::HiddenSubject && f.message.contains("hides b")), "{found:?}");
    }

    #[test]
    fn riding_a_person_requires_a_clear_eye_and_keeps_walls_in_the_way() {
        let mut scene = from_json(
            br#"{
            "version":1,"id":"ride","fps":12,
            "props":[{"id":"sign","at":[0,5],"size":[1,1,2]}],
            "cast":[{"id":"rider","at":[0,0],"height":1.8,"facing":0}],
            "shots":[{"id":"pov","from":0,"seconds":1,"of":"sign","size":"wide","lens":36,
                "rig":{"base":{"kind":"mount","host":"rider","anchor":"eyes","offset":[0,0.45,0]}}}]
        }"#,
        )
        .unwrap();
        let found = lint(&scene);
        assert!(found.is_empty(), "{found:?}");
        let mut wall = scene.props[0].clone();
        wall.at = [0.0, 2.5];
        wall.id = "wall".into();
        wall.size = [4.0, 0.2, 3.0];
        scene.props.push(wall);
        assert!(lint(&scene).iter().any(|f| f.rule == Rule::HiddenSubject && f.message.contains("wall")));
        scene.props.pop();
        if let Some(block_in_schema::CameraBase::Mount { offset, .. }) =
            scene.shots[0].rig.as_mut().map(|rig| &mut rig.base)
        {
            *offset = [0.0; 3];
        }
        assert!(lint(&scene).iter().any(|f| f.rule == Rule::CameraBlocked && f.message.contains("rider")));
    }

    #[test]
    fn conflicting_sources_impossible_bases_and_invalid_numbers_are_reported() {
        for (base, cues, extra) in [
            (FIXED, "", r#""move":["lead"],"#),
            (FIXED, "", r#""path":[{"time":2,"eye":[1,1,1],"at":[0,0,0]}],"#),
            (FIXED, "", r#""angle":"dutch","#),
            (r#"{"kind":"group","targets":["stone"]}"#, "", r#""side":"left","#),
            (FIXED, r#"{"kind":"zoom","lens":0}"#, ""),
            (FIXED, r#"{"kind":"orbit","degrees":10,"span":[0.5,0.5]}"#, ""),
            (r#"{"kind":"fixed","eye":[0,1,1],"at":[0,1,1]}"#, "", ""),
            (r#"{"kind":"mount","anchor":"eyes","host":"stone","offset":[0,0,0]}"#, "", ""),
            (r#"{"kind":"group","targets":["stone"],"margin":0.6}"#, "", ""),
            (r#"{"kind":"route","offset":[0,0,0]}"#, "", ""),
        ] {
            let found = test(base, cues, extra);
            assert_eq!(found[0].rule, Rule::InvalidRig, "{base} {extra} {cues}");
            assert_eq!(found[0].who, "rock");
            assert!(found[0].fix.contains(' '));
        }
    }
}
