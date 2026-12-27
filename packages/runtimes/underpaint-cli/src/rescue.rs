//! Regression tests on the editable example. Change one thing at a time and demand the right diagnosis.
mod reaction;

use block_in_draw::Guide;
use block_in_lint::{Rule, Severity, guided, lint};
use block_in_motion::{ContactGap, Part, Stage};
use block_in_schema::{Action, Angle, Hand, Key, Pose, Scene, Side, Size};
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
        s.cast[0].actions.retain(|a| !matches!(a, Action::Hold { prop, .. } if prop == "cockerel"));
    });
}

#[test]
fn the_bird_stays_under_the_arm_until_the_hand_launches_its_flight() {
    let mut scene = rescue();
    assert!(scene.cast.iter().all(|p| p.on.is_none() && (p.lift - 12.0).abs() < 0.001));
    assert!(!scene.props.iter().any(|p| p.id == "datum"));
    let bird = scene.props.iter().position(|p| p.id == "cockerel").unwrap();
    for (side, sign) in [(Hand::Left, -1.0), (Hand::Right, 1.0)] {
        let mut release = 0.0;
        for action in &mut scene.cast[0].actions {
            if let Action::Hold { hand, end, .. } = action {
                *hand = side;
                release = *end;
            }
        }
        let stage = Stage::new(&scene);
        assert!(scene.props[bird].moves.iter().all(|key| key.time > release));
        for time in [0.5, 1.3, 3.7, release - 0.01] {
            let frame = stage.at(time);
            let centre = frame.props[bird].centre;
            let runner = &frame.people[0];
            let palm = runner.hands[usize::from(side == Hand::Right)];
            assert!((centre.x - runner.marks.chest.x) * sign > 0.2, "{side:?} at {time}");
            assert!((palm.distance(centre) - frame.props[bird].size.y / 2.0).abs() < 0.001);
        }
        let at = |time| stage.at(time).props[bird].centre;
        assert!(at(release.next_down()).distance(at(release)) < 0.001);
        assert!(at(release).distance(at(release + 0.001)) < 0.02);
        let landed = at(6.0);
        assert!((landed.z - 12.6).abs() < 0.001);
        assert!(landed.distance(at(19.5)) < 0.001);
    }
}

#[test]
fn faults_in_performance() {
    let scene = rescue();
    planted(&scene, Rule::UnsupportedBody, "alien", |s| {
        let to = s.cast[1].actions.iter_mut().find_map(|a| {
            let Action::Walk { to, .. } = a else { return None };
            Some(to)
        });
        *to.expect("the helper runs to the lip") = [-0.2, -4.0];
    });
    planted(&scene, Rule::EarlyStop, "traveller", |s| {
        let through = s.cast[0].actions.iter_mut().find_map(|a| {
            let Action::Walk { end, .. } = a else { return None };
            Some(end)
        });
        *through.expect("the traveller runs across the bridge") -= 0.3;
    });
    planted(&scene, Rule::MissingGrip, "alien", |s| s.cast[1].actions.retain(|a| !matches!(a, Action::Reach { .. })));
    planted(&scene, Rule::UnseenMouth, "traveller", |s| {
        let line = s.shots.iter_mut().find(|shot| shot.id == "line").unwrap();
        line.toward = None;
        line.side = Side::Behind;
        line.angle = Angle::GroundLevel;
    });
    planted(&scene, Rule::MissingLook, "traveller", |s| {
        for p in &mut s.cast {
            p.look = None;
        }
    });
    planted(&scene, Rule::InvalidDirection, "alien", |s| s.cast.retain(|p| p.id != "alien"));
}

#[test]
fn the_arm_masks_the_old_single_but_both_lines_and_the_final_reaction_read_now() {
    let mut scene = rescue();
    let stage = Stage::new(&scene);
    assert!(block_in_language::suggest_staged(&stage, None, false).advice.is_empty());
    let visits = block_in_facts::occurrences(&scene);
    for id in ["line", "pasties", "stare"] {
        let visit = *visits.iter().find(|v| scene.shots[v.index].id == id).unwrap();
        let shot = &scene.shots[visit.index];
        assert!(shot.path.is_empty() && shot.size == Size::Close);
        let samples = block_in_facts::project(&stage, visit, [visit.from, visit.until], |_| false).unwrap();
        assert!(!samples.is_empty());
        for sample in samples {
            let face = sample.seen.iter().find(|s| s.name == shot.of).unwrap();
            assert!(face.shows_face(0.7), "{id} at {}: {face:?}", sample.scene_time);
        }
    }
    let line = scene.shots.iter_mut().find(|s| s.id == "line").unwrap();
    (line.angle, line.side, line.size, line.lens) = (Angle::EyeLevel, Side::FrontLeft, Size::MediumClose, 25.0);
    line.toward = Some("alien".to_owned());
    let report = block_in_language::suggest(&scene, None, false);
    assert_eq!(report.advice.len(), 1);
    let note = &report.advice[0];
    assert_eq!(note.code, "speaker-obscured");
    assert_eq!(note.subject.as_deref(), Some("traveller"));
    assert_eq!(note.evidence["shot"], "line");
    assert_eq!(note.evidence["armOver"], "mouth");
    assert_eq!(note.evidence["consecutiveSamples"], note.evidence["samples"]);
    assert!(note.reason.contains("arm") && note.attempt.contains("overhead"), "{report:?}");
    let replacement = &report.alternatives[0];
    let repaired = replacement.scene.shots.iter().find(|s| s.id == "line").unwrap();
    assert_eq!(repaired.angle, Angle::Overhead);
    let original = scene.shots.iter_mut().find(|s| s.id == "line").unwrap();
    original.angle = repaired.angle;
    original.side = repaired.side;
    original.size = repaired.size;
    original.lens = repaired.lens;
    assert_eq!(scene, replacement.scene);
    assert_eq!(replacement.evidence["original"]["clearSamples"], 0);
    let after = &replacement.evidence["candidate"];
    assert_eq!(after["clearSamples"], after["samples"]);
    assert_eq!(after["samples"], note.evidence["samples"]);
}

#[test]
fn getting_up_before_the_traveller_breaks_an_established_grip() {
    let mut scene = rescue();
    for action in &mut scene.cast[1].actions {
        if let Action::Pose { pose: Pose::Prone, end, .. } = action {
            *end = 17.6;
        } else if let Action::Pose { pose: Pose::Crouch, start, .. } = action {
            *start = 17.7;
        }
    }
    for hands in [false, true] {
        scene.motion.hands = hands;
        let findings = lint(&scene);
        let miss = findings.iter().find(|f| f.rule == Rule::MissingGrip).unwrap();
        assert_eq!(miss.who, "alien");
        assert_eq!(miss.severity, Severity::Error);
        assert!((18.25..18.6).contains(&miss.at), "{miss:?}");
        // The optional arm correction can reduce the gap slightly, but cannot take the load.
        let expected = if hands { 0.252 } else { 0.266 };
        assert!((miss.measured.unwrap() - expected).abs() < 0.005, "{miss:?}");
        let stage = Stage::new(&scene);
        assert_eq!(stage.support(&stage.at(miss.at), miss.at)[1].loads, []);
        assert_eq!(miss.limit, Some(ContactGap::LIMIT));
        assert!(miss.message.contains("traveller") && !miss.fix.is_empty());
    }
}

#[test]
fn the_same_wrist_stays_in_reach_as_the_shoulders_clear_the_rim() {
    let mut scene = rescue();
    for hands in [false, true] {
        scene.motion.hands = hands;
        let stage = Stage::new(&scene);
        let Action::Reach { start, end, .. } = scene.cast[1].actions[3] else { panic!("expected a wrist catch") };
        let catch = stage.at(start);
        let mut previous = None;
        // Seek backwards between film frames. Checking the closest wrist alone
        // would miss a jump across the body and back during the rise.
        for tick in 0_u16..=360 {
            let time = (end - f32::from(tick) / 120.0).min(end.next_down());
            let moment = stage.at(time);
            let grip = stage.hand_contacts(&moment, time).into_iter().find(|g| g.who == "alien").unwrap();
            let forearm = moment.people[0].bones.iter().find(|b| b.part == Part::Forearm).unwrap();
            let wrist = forearm.to.lerp(forearm.from, 0.12);
            assert_eq!(grip.wrist, Some(Hand::Left));
            assert_eq!(grip.target, wrist, "{time}: changed wrists");
            let palm = moment.people[1].hands[0];
            assert!(palm.distance(wrist) <= ContactGap::LIMIT, "{time}: {grip:?}");
            let joints = [forearm.from, wrist, palm];
            if let Some(last) = previous {
                for (a, b) in joints.into_iter().zip(last) {
                    assert!(a.distance(b) * 120.0 < 9.0, "{time}: arm jumped from {a} to {b}");
                }
            }
            previous = Some(joints);
        }
        assert_eq!(stage.at(start), catch);
    }
}

#[test]
fn a_heavier_traveller_changes_the_brace_and_an_early_release_unloads_it() {
    let scene = rescue();
    let mut heavy = scene.clone();
    let mut build = heavy.cast[0].build.unwrap_or_default();
    build.wide *= 1.2;
    heavy.cast[0].build = Some(build);
    let mut early = scene.clone();
    let Action::Reach { end, .. } = &mut early.cast[1].actions[3] else { panic!("expected a wrist catch") };
    *end = 18.5;

    let stage = Stage::new(&scene);
    let heavier = Stage::new(&heavy);
    let released = Stage::new(&early);
    let lift = 19.2;
    let original = stage.at(lift);
    let held = stage.support(&original, lift);
    let bearing = heavier.at(lift);
    let more = heavier.support(&bearing, lift);
    let alone = released.at(lift);
    let free = released.support(&alone, lift);
    assert_eq!(held[1].loads.len(), 1);
    assert_eq!(held[1].loads[0].hand, Hand::Left);
    assert!((held[0].carried - held[1].carrying).abs() < 0.01);
    assert!((held[1].ground - held[1].weight - held[0].carried).abs() < 0.01);
    assert!(held[0].carried > stage.support(&stage.at(10.0), 10.0)[0].carried);
    assert!(more[1].carrying > held[1].carrying * 1.3);
    assert!(bearing.people[1].marks.waist.z < original.people[1].marks.waist.z - 0.002);
    assert!(free[1].loads.is_empty() && free[0].edge > held[0].edge);
    assert!(released.response(1, lift).length() < 0.0001);
    assert!(stage.response(0, lift).z > 0.0 && stage.response(1, lift).z < 0.0);
    assert!(stage.response(1, 19.4).length() > 0.005);
    assert!(stage.response(1, 20.5).length() < 0.0001);
    // Once on the floor he can still be towed without his weight hanging from the wrist.
    assert_eq!(stage.support(&stage.at(20.5), 20.5)[1].loads, []);
    assert_eq!(original, stage.at(lift));
}

#[test]
fn only_the_helpers_steps_draw_the_traveller_across_the_floor() {
    let mut scene = rescue();
    let (start, end) = scene.cast[1]
        .actions
        .iter()
        .find_map(|a| {
            let Action::Reach { start, end, .. } = a else { return None };
            Some((*start, *end))
        })
        .unwrap();
    let retreat = scene.cast[1]
        .actions
        .iter()
        .find_map(|a| {
            let Action::Walk { start: at, .. } = a else { return None };
            (*at > start).then_some(*at)
        })
        .unwrap();
    assert!(retreat < end);
    assert!(!scene.cast[0].actions.iter().any(|a| matches!(a, Action::Walk {start:at,..} if *at >= start)));
    let stage = Stage::new(&scene);
    let waist = |time| stage.at(time).people[0].marks.waist.y;
    let stop = waist(end + 0.6);
    let at_release = waist(end);
    assert!(at_release - waist(retreat) > 1.5);
    assert!((0.03..0.3).contains(&(stop - at_release)));
    assert!((stop - waist(end + 1.5)).abs() < 0.01);
    let halfway = waist(end + 0.15);
    assert!(halfway - at_release > stop - halfway && stop > halfway);
    let grip = stage.hand_contacts(&stage.at(end.next_down()), end.next_down());
    assert!(grip.iter().any(|g| g.who == "alien" && g.gap < ContactGap::LIMIT));
    assert!(!stage.hand_contacts(&stage.at(end), end).iter().any(|g| g.who == "alien"));
    scene.cast[1].actions.retain(|a| !matches!(a, Action::Reach { .. }));
    let alone = Stage::new(&scene);
    assert!(stop - alone.at(end + 0.6).people[0].marks.waist.y > 1.5);
}

#[test]
fn the_rescuer_keeps_her_legs_apart_as_she_rises() {
    let scene = rescue();
    let stage = Stage::new(&scene);
    let helper = scene.cast.iter().find(|a| a.id == "alien").unwrap();
    let (rise, release) = helper
        .actions
        .iter()
        .find_map(|a| {
            let Action::Pose { pose: Pose::Crouch, start, end, .. } = a else { return None };
            Some((*start, *end))
        })
        .unwrap();
    // Each shot rounds to whole frames. Recover the instant in the reported image on the performance clock.
    let brace = scene
        .shots
        .iter()
        .flat_map(|shot| block_in_facts::frame_times(&scene, shot).map(move |time| shot.from + time))
        .nth(463)
        .unwrap();
    assert!((rise..release).contains(&brace));
    let mut times =
        (0..=u16::MAX).map(|i| rise + f32::from(i) / 120.0).take_while(|t| *t < release).collect::<Vec<_>>();
    times.extend([brace, release]);
    times.sort_by(f32::total_cmp);
    times.dedup();
    let mut previous = None;
    for time in times {
        let moment = stage.at(time);
        let ledge = moment.props.iter().find(|p| p.id == "ledge").unwrap();
        let actor = moment.people.iter().find(|p| p.id == helper.id).unwrap();
        let bone = |part, i| actor.bones.iter().filter(|b| b.part == part).nth(i).unwrap();
        let [left, right] = [0, 1].map(|side| bone(Part::Thigh, side).from);
        let middle = left.midpoint(right);
        let across = (right - left).reject_from_normalized(ledge.axes[2]).normalize();
        let knees = [0, 1].map(|side| bone(Part::Shin, side).from);
        if let Some(last) = previous {
            for (a, b) in knees.into_iter().zip(last) {
                assert!(a.distance(b) < 0.075, "{time}: knee jumped from {b} to {a}");
            }
        }
        previous = Some(knees);
        // Separation alone can hide both heels sliding across to one side of the pelvis.
        for (side, outward) in [(0, -across), (1, across)] {
            let shin = bone(Part::Shin, side);
            let foot = bone(Part::Foot, side * 2);
            for point in [shin.from, shin.to, foot.from, foot.to] {
                assert!((point - middle).dot(outward) > 0.0, "{time}: leg {side} crossed at {point}");
            }
            if time >= brace {
                let splay = (shin.from - shin.to).dot(outward).abs();
                assert!(splay < actor.height * 0.12, "{time}: knee {side} splayed {splay} m from ankle");
                assert!((shin.to - middle).dot(outward) > actor.height * 0.04, "{time}: narrow stance {side}");
                let ball = ledge.local(foot.to);
                let half = ledge.size / 2.0;
                assert!(ball.truncate().abs().cmple(half.truncate()).all(), "{time}: foot {side} off ledge");
                let gap = ball.z - half.z - foot.to_radius;
                assert!(gap.abs() < 0.03, "{time}: foot {side} has a {gap} m gap at the ball");
            }
        }
    }
    // The first planted foot after the brace must still be measured, and must
    // stay in place as the heel turns. Compare points on the same recorded step.
    let mut plants = (0_u16..=120).filter_map(|i| {
        let t = release + f32::from(i) / 120.0;
        stage.footfalls(&stage.at(t), t).into_iter().find(|foot| foot.who == helper.id)
    });
    let start = plants.next().unwrap();
    let later = plants.nth(8).unwrap();
    assert_eq!((start.side, start.step), (later.side, later.step));
    let drift = glam::Vec2::from(start.at).distance(later.at.into());
    assert!(drift < 0.01, "first foot moved {drift} m in 75 ms");
}

#[test]
fn both_tiers_get_one_continuous_rescue() {
    let scene = guided(&rescue());
    for model in ["seedance_2_6_flash", "seedance_2_6"] {
        let video = Video::named(model).unwrap();
        let request = pack(&scene, Guide::Plain, &video, &[]).unwrap().request;
        let prompt = request.prompt;
        assert_eq!(request.duration, 27);
        assert_eq!(prompt.matches("HARD CUT").count(), 7);
        assert!(prompt.split_whitespace().count() <= video.words, "{prompt}");
        for phrase in [
            "carries the cockerel tucked under the left arm until 4.8s",
            "full stride",
            "left-hand grip on Traveller's left wrist",
            "hauls Traveller",
            "both feet",
            "biggest black cockerel",
            "million more",
            "mouth",
        ] {
            assert!(prompt.contains(phrase), "{phrase} missing: {prompt}");
        }
        for phrase in ["Nobody is in the film", "pulls themselves up", "hips and legs still flat", "up to the cockerel"]
        {
            assert!(!prompt.contains(phrase), "{prompt}");
        }
    }
}
