//! Exercise the full path through Stage, including carrier composition and the jointed solids.
use block_in_schema::{Scene, from_json};
use glam::{Vec2, Vec3};

use super::{Base, Paw};
use crate::Stage;

fn chase() -> Scene {
    let mut scene = from_json(
        br#"{
        "version":1, "id":"crossing", "fps":24,
        "shots":[{"id":"go","of":"hound","from":0,"seconds":3,"size":"full","lens":24}],
        "props":[
            {"id":"deck","at":[0,0],"size":[0.02,0.02,0.01],
             "moves":[{"time":0,"at":[0,0],"tilt":[0,0]},{"time":3,"at":[11,1],"tilt":[0,90]}]},
            {"id":"hound","on":"deck","at":[0,0],"size":[0.36,1.15,0.42],"shape":"ball",
             "movedBy":"its own legs","guide":[{"at":[0,0],"size":[0.4,1.2,1]}],
             "moves":[{"time":0,"at":[0,0],"lift":0.58},
                      {"time":1,"at":[0,6],"lift":0.62,"tilt":[6,0]},
                      {"time":2,"at":[0,12],"lift":0.54,"tilt":[-6,0]},
                      {"time":3,"at":[0,18],"lift":0.58}]},
            {"id":"hound-leg-back-left","on":"hound","at":[-0.108,-0.38],
             "size":[0.13,0.17,0.36],"shape":"cylinder","lift":0.189,"tilt":[180,0]},
            {"id":"hound-leg-back-left-shin","on":"hound-leg-back-left","at":[0,0],
             "size":[0.08,0.09,0.383],"shape":"cylinder","lift":0.336},
            {"id":"rider","on":"hound","at":[0,0],"size":[0.23,0.17,0.44],"lift":0.37}
        ]
    }"#,
    )
    .unwrap();
    for (name, side, end) in [("front-left", -1.0, 1.0), ("back-right", 1.0, -1.0), ("front-right", 1.0, 1.0)] {
        let mut thigh = scene.props[2].clone();
        let mut shin = scene.props[3].clone();
        thigh.id = format!("hound-leg-{name}");
        thigh.at = [0.108 * side, 0.38 * end];
        shin.id = format!("{}-shin", thigh.id);
        shin.on = Some(thigh.id.clone());
        scene.props.extend([thigh, shin]);
    }
    scene
}

fn overlap(trunk: &crate::Solid, thigh: &crate::Solid) -> bool {
    let cap = Base::of(thigh).place;
    let inside = |point| (2.0 * trunk.local(point) / trunk.size).length() < 1.0;
    inside(cap)
        || (0_u8..32).any(|i| {
            let (s, c) = libm::sincosf(f32::from(i) * std::f32::consts::TAU / 32.0);
            let along = thigh.axes[0] * thigh.size.x * c + thigh.axes[1] * thigh.size.y * s;
            inside(cap + along * 0.5)
        })
}

#[test]
fn four_paws_hold_their_own_floor_while_it_turns() {
    let original = chase();
    let mut repaired = original.clone();
    repaired.motion.paws.push("hound".into());
    let mut ground = repaired.clone();
    ground.props[1].on = None;
    let [source, solved, flat] = [&original, &repaired, &ground].map(Stage::new);
    assert_eq!(source.beasts().collect::<Vec<_>>(), vec!["hound"]);
    let mut previous = Vec::<Paw>::new();
    let (mut bad, mut holds, mut lifts) = (0, 0, 0);
    for frame in 0_u16..144 {
        let time = f32::from(frame) / 48.0;
        let [before, after, level] = [&source, &solved, &flat].map(|stage| stage.filmed(&original.shots[0], time));
        for index in [0, 1, 4] {
            assert_eq!(before.props[index], after.props[index]);
        }
        let contacts = solved.paw_contacts(&after, time);
        let initial = source.paw_contacts(&before, time);
        let stationary = flat.paw_contacts(&level, time);
        assert_eq!(contacts.len(), 4);
        for p in &contacts {
            let start = &initial[p.leg];
            let fixed = &stationary[p.leg];
            assert_eq!((start.step, start.planted), (p.step, p.planted));
            assert!((fixed.gap - p.gap).abs() < 1e-4);
            assert!(Vec2::from(fixed.at).distance(p.at.into()) < 1e-4);
            assert!(p.gap > -0.002);
            if p.planted {
                bad += usize::from(start.gap.abs() > 0.03);
                assert!(p.gap.abs() < 0.03);
                if let Some(last) = previous.get(p.leg).filter(|last| last.planted && last.step == p.step) {
                    holds += 1;
                    assert!(Vec2::from(last.at).distance(p.at.into()) < 0.01);
                }
            } else if p.gap > 0.08 {
                lifts += 1;
            }
            let leg = solved.beasts[0].legs[p.leg];
            let thigh = &after.props[leg.thigh];
            assert_eq!(thigh.size, before.props[leg.thigh].size);
            assert!(overlap(&after.props[1], thigh));
            let shin = &after.props[leg.shin];
            assert_eq!(shin.size, before.props[leg.shin].size);
            let knee = Base::of(thigh).out(Vec3::Z * leg.upper);
            assert!(knee.distance(Base::of(shin).place) < 1e-4);
            assert!(shin.axes[0].cross(shin.axes[1]).distance(shin.axes[2]) < 1e-4);
        }
        previous = contacts;
    }
    assert!(holds > 50 && lifts > 55 && bad > 50);
    assert_eq!(solved.at(0.5), Stage::new(&repaired).at(0.5));
}

#[test]
fn a_pause_between_two_runs_sets_every_paw_down() {
    let mut scene = chase();
    scene.props[1].moves[2].at = Some([0.0, 6.0]);
    scene.motion.paws.push("hound".into());
    let stage = Stage::new(&scene);
    let paused = |time| stage.paw_contacts(&stage.at(time), time);
    let paws = paused(1.1);
    assert_eq!(paws.len(), 4);
    for (a, b) in paws.iter().zip(paused(1.9)) {
        assert!(a.planted && b.planted);
        assert_eq!(a.step, b.step);
        assert!(Vec2::from(a.at).distance(b.at.into()) < 1e-3);
    }
}

#[test]
fn a_leap_and_an_incomplete_rig_keep_the_authored_pose() {
    let mut take = chase();
    take.props[1].moves[1].lift = Some(1.2);
    let mut copy = take.clone();
    copy.motion.paws.push("hound".into());
    let solved = Stage::new(&copy);
    let airborne = solved.at(1.0);
    assert_eq!(airborne, Stage::new(&take).at(1.0));
    assert!(solved.paw_contacts(&airborne, 1.0).iter().all(|paw| !paw.planted));
    copy.props[4].on = Some("hound-leg-back-left".into());
    assert!(Stage::new(&copy).beasts().next().is_none());
    copy.props.pop();
    assert!(Stage::new(&copy).beasts().next().is_none());
}
