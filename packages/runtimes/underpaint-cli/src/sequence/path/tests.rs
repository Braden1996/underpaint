use glam::Vec2;

use super::{Edge, Mark, OptionShot, solve};
use crate::cameras::Trial;

fn take(cost: f64, x: f32, dx: f32) -> OptionShot {
    let scene = super::super::tests::sample();
    let edge = || Edge {
        subjects: [("red".to_owned(), Mark { centre: Vec2::new(x, 0.0), height: 0.7, travel: Vec2::new(dx, 0.0) })]
            .into(),
        reverse: false,
    };
    OptionShot {
        trial: Trial { shot: scene.shots[0].clone(), why: String::new() },
        start: edge(),
        end: edge(),
        cost,
        samples: 1,
    }
}

#[test]
fn the_first_shot_sacrifices_a_local_win_to_match_the_second() {
    let mut chain = vec![vec![take(0.0, -0.8, -0.1), take(0.1, 0.6, 0.1)], vec![take(0.0, 0.6, 0.1)]];
    let result = solve(&chain);
    assert_eq!(result[0].picks, [1, 0]);
    assert!(result.iter().any(|route| route.picks == [0, 0]));
    // An authored reversal should not be treated as an accidental cross.
    chain[1][0].start.reverse = true;
    assert_eq!(solve(&chain)[0].picks, [1, 0]);
    chain[0][0].end.subjects.get_mut("red").unwrap().centre.x = 0.6;
    assert_eq!(solve(&chain)[0].picks, [0, 0]);
}
