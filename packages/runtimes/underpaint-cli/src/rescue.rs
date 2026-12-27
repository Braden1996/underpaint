//! Regression tests on the editable example. Change one thing at a time and demand the right diagnosis.
use block_in_draw::Guide;
use block_in_lint::{Rule, Severity, guided, lint};
use block_in_schema::{Action, Key, Scene};
use underpaint_pack::{Video, pack};

fn rescue() -> Scene {
    crate::read("../../../examples/rescue.ts").unwrap()
}

fn planted(scene: &Scene, rule: Rule, who: &str, edit: impl FnOnce(&mut Scene)) {
    let mut bad = scene.clone();
    edit(&mut bad);
    let found = lint(&bad);
    assert!(
        found.iter().any(|issue| issue.rule == rule
            && issue.who == who
            && issue.severity == Severity::Error
            && issue.at >= 0.0
            && !issue.fix.is_empty()),
        "{rule:?} on {who}: {found:?}"
    );
}

#[test]
fn faults_in_continuity() {
    let scene = rescue();
    assert_eq!(lint(&scene), []);
    planted(&scene, Rule::ScaleDrift, "cockerel", |s| {
        let bird = s.props.iter_mut().find(|p| p.id == "cockerel").unwrap();
        bird.moves.last_mut().unwrap().size = Some(bird.size.map(|side| side / 2.0));
    });
    planted(&scene, Rule::PositionJump, "cockerel", |s| {
        let bird = s.props.iter_mut().find(|p| p.id == "cockerel").unwrap();
        bird.moves.push(Key { time: 24.94, at: Some([-4.0, 3.95]), ..Key::default() });
    });
    planted(&scene, Rule::ScaleDrift, "traveller", |s| s.cast[0].height *= 1.4);
    planted(&scene, Rule::LostCarry, "cockerel", |s| {
        let bird = s.props.iter_mut().find(|p| p.id == "cockerel").unwrap();
        bird.moves[4].at.as_mut().unwrap()[0] -= 1.5;
    });
}

#[test]
fn faults_in_performance() {
    let scene = rescue();
    planted(&scene, Rule::UnsupportedBody, "alien", |s| {
        if let Action::Walk { to, .. } = &mut s.cast[1].actions[0] {
            *to = [-0.2, -4.0];
        }
    });
    planted(&scene, Rule::EarlyStop, "traveller", |s| {
        if let Action::Walk { end, .. } = &mut s.cast[0].actions[0] {
            *end -= 0.3;
        }
    });
    planted(&scene, Rule::MissingGrip, "alien", |s| s.cast[1].actions.retain(|a| !matches!(a, Action::Reach { .. })));
    planted(&scene, Rule::UnseenMouth, "traveller", |s| {
        for key in &mut s.shots.iter_mut().find(|shot| shot.id == "line").unwrap().path {
            key.eye = [1.55, -0.6, 12.15];
        }
    });
    planted(&scene, Rule::MissingLook, "traveller", |s| {
        for p in &mut s.cast {
            p.look = None;
        }
    });
    planted(&scene, Rule::InvalidDirection, "alien", |s| s.cast.retain(|p| p.id != "alien"));
}

#[test]
fn both_tiers_get_one_continuous_rescue() {
    let scene = guided(&rescue());
    for model in ["seedance_2_6_flash", "seedance_2_6"] {
        let video = Video::named(model).unwrap();
        let request = pack(&scene, Guide::Plain, &video, &[]).unwrap().request;
        let prompt = request.prompt;
        assert_eq!(request.duration, 27);
        assert_eq!(prompt.matches("HARD CUT").count(), 6);
        assert!(prompt.split_whitespace().count() <= video.words, "{prompt}");
        for phrase in [
            "carries the cockerel",
            "full stride",
            "grip",
            "hauls Traveller",
            "both feet",
            "biggest black cockerel",
            "million more",
            "mouth",
        ] {
            assert!(prompt.contains(phrase), "{phrase} missing: {prompt}");
        }
        for phrase in ["Nobody is in the film", "pulls themselves up", "hips and legs still flat"] {
            assert!(!prompt.contains(phrase), "{prompt}");
        }
    }
}
