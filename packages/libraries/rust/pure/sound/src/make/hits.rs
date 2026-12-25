//! What happens once and rings out.

use crate::tool::{Chance, Drift, Filter, RATE_F, burst, ease, fall, fill, lay, ring, slide, still, swell};

/// The tones of a struck piece of metal: none of them fits another.
fn metal(chance: &mut Chance, hertz: f32, long: f32) -> Vec<f32> {
    let parts = [1.0, 1.59, 2.28, 2.92, 3.74, 4.61, 5.83, 7.2];
    let tones: Vec<_> = (parts.into_iter().zip([0.5, 0.42, 0.5, 0.34, 0.36, 0.24, 0.2, 0.12]))
        .map(|(part, loud)| (hertz * part * chance.between(0.985, 1.015), long / libm::powf(part, 0.6), loud))
        .collect();
    ring(&tones)
}

pub(super) fn coins(chance: &mut Chance) -> Vec<f32> {
    let mut out = still(1.1);
    lay(&mut out, 0.0, &knock(chance), 0.5);
    for (index, at) in chance.moments(0.55, 26.0).into_iter().enumerate() {
        let (hertz, loud) = (chance.between(2900.0, 5200.0), if index == 0 { 1.0 } else { chance.between(0.15, 0.8) });
        let coin = [(hertz, 0.16, 0.5), (hertz * 1.43, 0.12, 0.45), (hertz * 2.11, 0.07, 0.3)];
        lay(&mut out, at, &ring(&coin), loud * (1.0 - at));
    }
    out
}

pub(super) fn click(chance: &mut Chance) -> Vec<f32> {
    let mut out = ring(&[(165.0, 0.13, 0.9), (340.0, 0.07, 0.5), (1900.0, 0.025, 0.4)]);
    lay(&mut out, 0.0, &burst(chance, 0.008, 1200.0, 9000.0), 0.9);
    out
}

pub(super) fn knock(chance: &mut Chance) -> Vec<f32> {
    let mut out = ring(&[(118.0, 0.2, 0.9), (246.0, 0.12, 0.6), (415.0, 0.07, 0.35), (890.0, 0.03, 0.2)]);
    lay(&mut out, 0.0, &burst(chance, 0.02, 300.0, 2500.0), 0.6);
    out
}

pub(super) fn draw(chance: &mut Chance) -> Vec<f32> {
    let mut edge = Filter::default();
    let mut out = still(1.2);
    let slip = fill(0.32, |time| {
        let share = time / 0.32;
        edge.pass(chance.hiss(), 2400.0 + 4200.0 * share, 5.0).band * swell(libm::powf(share, 1.6))
    });
    lay(&mut out, 0.0, &slip, 1.0);
    lay(&mut out, 0.23, &metal(chance, 1750.0, 0.9), 0.28);
    out
}

pub(super) fn clash(chance: &mut Chance) -> Vec<f32> {
    let mut out = still(1.6);
    let hertz = chance.between(760.0, 1050.0);
    lay(&mut out, 0.0, &burst(chance, 0.03, 1500.0, 11_000.0), 1.0);
    lay(&mut out, 0.0, &metal(chance, hertz, 1.5), 0.7);
    lay(&mut out, 0.012, &metal(chance, hertz * 1.27, 1.1), 0.45);
    out
}

pub(super) fn blow(chance: &mut Chance) -> Vec<f32> {
    let mut out = still(2.2);
    let deep = slide(105.0, 34.0, 1.3, |share| fall(share, 1.1) * (share * 200.0).min(1.0));
    lay(&mut out, 0.0, &deep, 1.4);
    lay(&mut out, 0.0, &burst(chance, 0.35, 60.0, 700.0), 1.6);
    lay(&mut out, 0.0, &burst(chance, 0.05, 900.0, 6000.0), 0.6);
    lay(&mut out, 0.0, &metal(chance, 210.0, 2.0), 0.35);
    out
}

pub(super) fn blast(chance: &mut Chance) -> Vec<f32> {
    let (mut wide, mut roll) = (Filter::default(), Drift::new(chance, 9.0));
    let mut out = fill(2.8, |time| {
        let hertz = 160.0 + 5200.0 * fall(time, 1.3);
        let rolls = 0.6 + 0.4 * roll.next(chance);
        wide.pass(chance.hiss(), hertz, 0.8).low * fall(time, 2.6) * rolls * ease(time / 0.012)
    });
    lay(&mut out, 0.0, &slide(80.0, 28.0, 1.6, |share| fall(share, 1.2) * (share * 90.0).min(1.0)), 0.9);
    out
}

pub(super) fn shot(chance: &mut Chance) -> Vec<f32> {
    let mut out = still(1.8);
    lay(&mut out, 0.0, &burst(chance, 0.09, 80.0, 9000.0), 2.0);
    lay(&mut out, 0.0, &slide(170.0, 42.0, 0.3, |share| fall(share, 1.0)), 1.2);
    // The echo from whatever stands far away.
    for (late, loud) in [(0.11, 0.3), (0.24, 0.2), (0.43, 0.13)] {
        lay(&mut out, late, &burst(chance, 0.9, 60.0, 900.0), loud);
    }
    out
}

pub(super) fn shatter(chance: &mut Chance) -> Vec<f32> {
    let mut out = still(1.2);
    lay(&mut out, 0.0, &burst(chance, 0.05, 1800.0, 12_000.0), 1.0);
    lay(&mut out, 0.0, &ring(&[(520.0, 0.06, 0.6)]), 0.7);
    for at in chance.moments(0.6, 55.0) {
        let (hertz, loud) = (chance.between(2600.0, 8800.0), chance.between(0.1, 0.6));
        lay(&mut out, at, &ring(&[(hertz, 0.14, 0.6), (hertz * 1.37, 0.08, 0.4)]), loud * fall(at, 1.1));
    }
    out
}

pub(super) fn snap(chance: &mut Chance) -> Vec<f32> {
    let mut out = ring(&[(1250.0, 0.035, 0.6), (2300.0, 0.025, 0.5), (480.0, 0.05, 0.3)]);
    lay(&mut out, 0.0, &burst(chance, 0.012, 1000.0, 9000.0), 1.0);
    out
}

/// High sound runs through ice faster than low sound, so every split in it falls in pitch.
pub(super) fn crack(chance: &mut Chance) -> Vec<f32> {
    let mut out = still(1.7);
    lay(&mut out, 0.0, &burst(chance, 0.05, 400.0, 9000.0), 1.3);
    lay(&mut out, 0.0, &slide(140.0, 50.0, 0.4, |share| fall(share, 1.0)), 0.9);
    for at in chance.moments(0.9, 11.0) {
        let (high, loud) = (chance.between(1800.0, 4200.0), chance.between(0.2, 0.7) * (1.0 - at * 0.8));
        lay(&mut out, at, &slide(high, 260.0, 0.13, |share| fall(share, 0.9)), loud * 0.5);
        lay(&mut out, at, &burst(chance, 0.02, 1500.0, 9000.0), loud);
    }
    out
}

pub(super) fn roar(chance: &mut Chance) -> Vec<f32> {
    const LONG: f32 = 2.3;
    let mut hollows: [Filter; 3] = Default::default();
    let mut rough = Drift::new(chance, 34.0);
    let mut turns = 0.0;
    fill(LONG, |time| {
        let share = time / LONG;
        let open = swell(libm::powf(share, 0.7));
        turns += (48.0 + 34.0 * open + 9.0 * rough.next(chance)) / RATE_F;
        let throat = 1.0 - 2.0 * (turns - libm::floorf(turns)) + chance.hiss() * 0.7;
        let voice: f32 = (hollows.iter_mut())
            .zip([(210.0 + 120.0 * open, 1.0), (560.0 + 260.0 * open, 0.8), (1500.0, 0.3)])
            .map(|(hollow, (hertz, loud))| hollow.pass(throat, hertz, 3.0).band * loud)
            .sum();
        libm::tanhf(voice * 3.0) * open
    })
}

pub(super) fn breath(chance: &mut Chance) -> Vec<f32> {
    let (mut mouth, mut teeth) = (Filter::default(), Filter::default());
    fill(1.2, |time| {
        let force = swell(libm::powf(time / 1.2, 0.6));
        let hiss = chance.hiss();
        (mouth.pass(hiss, 900.0 - 350.0 * time, 1.6).band + teeth.pass(hiss, 3200.0, 1.2).band * 0.25) * force
    })
}
