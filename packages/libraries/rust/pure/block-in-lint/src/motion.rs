//! The contact solvers can only adjust named people and recognised four-legged rigs.
//! A misspelt id otherwise looks as though the requested adjustment ran.

use block_in_motion::Stage;

use crate::{Finding, Rule, Severity};

fn invalid(who: &str, at: f32, message: String, fix: String) -> Finding {
    Finding {
        rule: Rule::InvalidMotion,
        severity: Severity::Error,
        who: who.to_owned(),
        at,
        measured: None,
        limit: None,
        message,
        fix,
    }
}

pub(super) fn check(stage: &Stage<'_>) -> Vec<Finding> {
    let scene = stage.scene();
    let motion = &scene.motion;
    let mut found = Vec::new();
    for (field, names) in [("feet", &motion.feet), ("stride", &motion.stride)] {
        for (index, name) in names.iter().enumerate() {
            if !scene.cast.iter().any(|actor| actor.id == *name) {
                found.push(invalid(
                    name,
                    0.0,
                    format!("motion.{field}[{index}] names {name:?}, which is not in the cast"),
                    format!("use an actor's id or remove motion.{field}[{index}]"),
                ));
            }
        }
    }
    for (index, name) in motion.paws.iter().enumerate() {
        if !stage.beasts().any(|root| root == name) {
            found.push(invalid(
                name,
                0.0,
                format!("motion.paws[{index}] cannot find a four-legged rig rooted at {name:?}"),
                format!("use the trunk id of a complete beast or remove motion.paws[{index}]"),
            ));
        }
    }
    // The optimiser can pad either side of a contact. Overlapping intervals and ends past a cut are valid.
    for (index, &[start, end]) in motion.protect.iter().enumerate() {
        if !start.is_finite() || !end.is_finite() || start < 0.0 || start >= end {
            found.push(invalid(
                &scene.id,
                if start.is_finite() && start >= 0.0 { start } else { 0.0 },
                format!("motion.protect[{index}] has invalid scene seconds [{start}, {end}]"),
                format!("give motion.protect[{index}] a nonnegative start and a later finite end, or remove it"),
            ));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Scene, from_json};

    use crate::{Rule, Severity, lint};

    fn crossing() -> Scene {
        from_json(
            br#"{
          "version":1,"id":"crossing","fps":24,
          "cast":[{"id":"jo","height":1.7,"at":[0,0],"facing":0}],
          "props":[{"id":"post","at":[5,0],"size":[0.1,0.1,1]}],
          "motion":{"feet":["jo"],"stride":["jo"],"hands":true,"protect":[[0,0.1],[0.05,1]]}
        }"#,
        )
        .unwrap()
    }

    #[test]
    fn contact_targets_use_the_correct_kind_of_object() {
        let mut scene = crossing();
        assert_eq!(lint(&scene), []);
        scene.motion.feet.push("post".into());
        scene.motion.stride.push("joe".into());
        scene.motion.paws.push("post".into());
        let found = lint(&scene);
        assert_eq!(found.len(), 3);
        for (fault, (who, field)) in found.iter().zip([("post", "feet[1]"), ("joe", "stride[1]"), ("post", "paws[0]")])
        {
            assert_eq!((fault.rule, fault.severity), (Rule::InvalidMotion, Severity::Error));
            assert_eq!(fault.who, who);
            assert!(fault.message.contains(field) && fault.fix.contains(field));
        }
    }

    #[test]
    fn protected_intervals_use_increasing_scene_seconds() {
        let mut scene = crossing();
        for interval in [[-1.0, 1.0], [0.5, 0.5], [1.0, 0.5], [f32::NAN, 0.5], [0.0, f32::INFINITY]] {
            scene.motion.protect = vec![interval];
            let found = lint(&scene);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].rule, Rule::InvalidMotion);
            assert_eq!(found[0].who, "crossing");
            assert!(found[0].at.is_finite());
            assert!(found[0].fix.contains("motion.protect[0]"));
        }
    }
}
