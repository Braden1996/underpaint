//! What moves: feet, wings, wheels and ropes.

use crate::tool::{Chance, Drift, Filter, RATE_F, burst, fall, fill, lay, ring, sin, slide, still, swell};

/// A soft weight that lands: a foot on the ground.
fn thud(chance: &mut Chance, hertz: f32, long: f32, grit: f32) -> Vec<f32> {
    let mut out = slide(hertz * 1.6, hertz, long, |share| fall(share, 1.0) * (share * 30.0).min(1.0));
    lay(&mut out, 0.0, &burst(chance, long * 0.6, 500.0, 3200.0), grit);
    out
}

pub(super) fn steps(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for (index, at) in chance.beats(seconds, 0.54, 0.05).into_iter().enumerate() {
        let left = if index % 2 == 0 { 1.0 } else { 0.86 };
        lay(&mut out, at, &thud(chance, 88.0 * left, 0.11, 0.5), left);
        // The ball of the foot, after the heel.
        lay(&mut out, at + 0.09, &burst(chance, 0.07, 900.0, 4200.0), 0.3 * left);
    }
    out
}

pub(super) fn paws(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for at in chance.beats(seconds, 0.105, 0.22) {
        let (loud, dry) = (chance.between(0.4, 1.0), chance.between(1500.0, 3000.0));
        lay(&mut out, at, &burst(chance, 0.045, dry, 7000.0), loud);
        lay(&mut out, at, &thud(chance, 190.0, 0.04, 0.1), loud * 0.4);
    }
    out
}

pub(super) fn hooves(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    // Three beats and a breath are a gallop. The second horse runs a little behind.
    for (late, loud) in [(0.0, 1.0), (0.17, 0.55)] {
        for start in chance.beats(seconds, 0.46, 0.03) {
            for (beat, weight) in [(0.0, 0.8), (0.1, 0.7), (0.2, 1.0)] {
                let hertz = chance.between(0.92, 1.08);
                let at = start + late + beat;
                lay(&mut out, at, &thud(chance, 72.0 * hertz, 0.13, 0.35), loud * weight);
                let clop = ring(&[(430.0 * hertz, 0.05, 0.5), (820.0 * hertz, 0.035, 0.35), (1500.0, 0.02, 0.2)]);
                lay(&mut out, at, &clop, loud * weight * 0.5);
            }
        }
    }
    out
}

/// One stroke of air.
fn stroke(chance: &mut Chance, long: f32, low: f32, high: f32) -> Vec<f32> {
    let mut filter = Filter::default();
    fill(long, |time| {
        let force = swell(time / long);
        filter.pass(chance.hiss(), low + (high - low) * force, 1.1).band * force
    })
}

pub(super) fn wings(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for at in chance.beats(seconds, 0.95, 0.06) {
        lay(&mut out, at, &stroke(chance, 0.5, 90.0, 520.0), 1.0);
        lay(&mut out, at + 0.46, &stroke(chance, 0.38, 140.0, 800.0), 0.35);
    }
    out
}

pub(super) fn cloth(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for at in chance.moments(seconds, 7.0) {
        let (long, high, loud) = (chance.between(0.05, 0.16), chance.between(700.0, 2400.0), chance.between(0.3, 1.0));
        lay(&mut out, at, &stroke(chance, long, 200.0, high), loud);
    }
    out
}

pub(super) fn gears(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut turns = 0.0;
    let mut out = fill(seconds, |time| {
        turns += (62.0 + 3.0 * sin(time * 1.7)) / RATE_F;
        (sin(turns) + 0.5 * sin(turns * 3.0)) * 0.05
    });
    for (every, hertz, loud) in [(0.072, 2300.0, 0.7), (0.216, 1350.0, 1.0), (0.031, 4100.0, 0.18)] {
        for at in chance.beats(seconds, every, 0.05) {
            let hertz = hertz * chance.between(0.97, 1.03);
            lay(&mut out, at, &ring(&[(hertz, 0.03, 0.6), (hertz * 1.51, 0.018, 0.4)]), loud);
            lay(&mut out, at, &burst(chance, 0.006, 1500.0, 9000.0), loud * 0.5);
        }
    }
    out
}

pub(super) fn chain(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for start in chance.moments(seconds, 2.4) {
        for link in chance.moments(0.3, 22.0) {
            let (hertz, loud) = (chance.between(700.0, 1700.0), chance.between(0.2, 0.9));
            let iron = [(hertz, 0.12, 0.6), (hertz * 2.32, 0.09, 0.5), (hertz * 3.77, 0.05, 0.35)];
            lay(&mut out, start + link, &ring(&iron), loud);
        }
    }
    out
}

/// Sticks, and slips: small jerks that come faster and slower, in the hollow of the wood.
fn creak(chance: &mut Chance, long: f32, slow: f32, hollow: f32) -> Vec<f32> {
    let (mut wood, mut edge) = (Filter::default(), Filter::default());
    let mut turns = 0.0;
    let lean = chance.between(0.5, 1.8);
    fill(long, |time| {
        let share = time / long;
        turns += slow * (0.7 + lean * swell(share)) / RATE_F;
        let jerk = if turns >= 1.0 { chance.between(0.6, 1.0) * 14.0 } else { 0.0 };
        turns -= libm::floorf(turns);
        (wood.pass(jerk, hollow, 9.0).band + edge.pass(jerk, hollow * 2.7, 7.0).band * 0.5) * swell(libm::sqrtf(share))
    })
}

pub(super) fn rope(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for at in chance.beats(seconds, 1.15, 0.3) {
        let (long, slow, hollow) = (chance.between(0.4, 0.9), chance.between(26.0, 60.0), chance.between(330.0, 620.0));
        lay(&mut out, at, &creak(chance, long, slow, hollow), 1.0);
    }
    out
}

pub(super) fn scrape(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let (mut body, mut dust) = (Filter::default(), Filter::default());
    let (mut grip, mut slow) = (Drift::new(chance, 38.0), Drift::new(chance, 2.0));
    fill(seconds, |_| {
        let hiss = chance.hiss();
        let grip = grip.next(chance);
        let force = grip * grip * (0.4 + 0.6 * slow.next(chance));
        (body.pass(hiss, 420.0, 2.5).band * 1.4 + dust.pass(hiss, 1700.0, 1.5).band * 0.6) * force
    })
}

pub(super) fn grind(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut stone = Filter::default();
    let mut grain = Drift::new(chance, 70.0);
    fill(seconds, |time| {
        let round = 0.25 + 0.75 * swell(libm::fmodf(time * 1.5, 1.0));
        stone.pass(chance.hiss(), 700.0 + 700.0 * round, 1.6).band * round * grain.next(chance)
    })
}

pub(super) fn whir(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut air = Filter::default();
    let mut turns = 0.0;
    fill(seconds, |time| {
        turns += (118.0 + 6.0 * sin(time * 0.8)) / RATE_F;
        let round = 0.3 + 0.7 * swell(libm::fmodf(time * 5.5, 1.0));
        (air.pass(chance.hiss(), 520.0 + 500.0 * round, 3.0).band * 0.7 + sin(turns) * 0.3) * round
    })
}
