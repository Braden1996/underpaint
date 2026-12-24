//! Tones: what hums, rings and sings.

use crate::tool::{Chance, Drift, Filter, RATE_F, ease, fall, fill, lay, ring, sin, slide, still};

pub(super) fn pulse(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for at in chance.beats(seconds, 1.15, 0.01) {
        for (late, loud) in [(0.0, 1.0), (0.27, 0.65)] {
            let beat = slide(78.0, 46.0, 0.24, |share| fall(share, 1.0) * (share * 14.0).min(1.0));
            lay(&mut out, at + late, &beat, loud);
        }
    }
    out
}

/// Slowly in, and slowly out again.
fn held(time: f32, seconds: f32, edge: f32) -> f32 {
    let edge = edge.min(seconds / 2.0).max(0.01);
    ease(time / edge) * ease((seconds - time) / edge)
}

pub(super) fn hum(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut drift = Drift::new(chance, 0.8);
    fill(seconds, |time| {
        let body = sin(55.0 * time) + 0.6 * sin(110.4 * time) + 0.32 * sin(165.3 * time) + 0.16 * sin(220.9 * time);
        body * (0.7 + 0.3 * drift.next(chance)) * held(time, seconds, 0.5) * 0.4
    })
}

pub(super) fn rise(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut air = Filter::default();
    let mut turns = [0.0_f32; 3];
    fill(seconds, |time| {
        let share = time / seconds;
        let hertz = 90.0 * libm::powf(7.0, share);
        let mut tone = 0.0;
        for (angle, apart) in turns.iter_mut().zip([1.0, 1.506, 2.011]) {
            *angle += hertz * apart / RATE_F;
            tone += sin(*angle) + 0.3 * sin(*angle * 2.0);
        }
        let flutter = 1.0 - 0.35 * share * (0.5 + 0.5 * sin(time * (5.0 + 14.0 * share)));
        let breath = air.pass(chance.hiss(), hertz * 4.0, 2.5).band;
        (tone * 0.16 + breath * 0.5) * (0.06 + 0.94 * share * share) * flutter * ease((seconds - time) / 0.03)
    })
}

pub(super) fn rush(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let (mut wide, mut high) = (Filter::default(), Filter::default());
    let (mut turn, mut force) = (Drift::new(chance, 0.9), Drift::new(chance, 0.5));
    fill(seconds, |time| {
        let (hiss, turn) = (chance.hiss(), turn.next(chance));
        let force = 0.55 + 0.45 * force.next(chance);
        let air =
            wide.pass(hiss, 240.0 + 380.0 * turn, 0.9).band + high.pass(hiss, 1300.0 + 900.0 * turn, 1.4).band * 0.18;
        let warm = sin(65.4 * time) + 0.6 * sin(98.1 * time) + 0.35 * sin(164.9 * time);
        (air * force + warm * 0.09) * held(time, seconds, 0.35)
    })
}

/// Six throats on one chord, each a little off, through the hollows of an open mouth.
pub(super) fn choir(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for hertz in [146.8, 220.0, 293.7, 369.9, 440.0, 587.3] {
        let (shake, late) = (chance.between(4.6, 5.8), chance.share());
        let hertz = hertz * chance.between(0.997, 1.003);
        let mut mouth: [Filter; 3] = Default::default();
        let mut turns = late;
        for (sample, time) in out.iter_mut().zip(fill(seconds, |time| time)) {
            turns += hertz * (1.0 + 0.006 * sin(time * shake + late)) / RATE_F;
            let throat = 1.0 - 2.0 * (turns - libm::floorf(turns)) + chance.hiss() * 0.08;
            let sung: f32 = (mouth.iter_mut().zip([(680.0, 1.0), (1080.0, 0.5), (2600.0, 0.16)]))
                .map(|(hollow, (hertz, loud))| hollow.pass(throat, hertz, 6.0).band * loud)
                .sum();
            *sample += sung * 0.2;
        }
    }
    for (sample, time) in out.iter_mut().zip(fill(seconds, |time| time)) {
        *sample *= held(time, seconds, 0.9);
    }
    out
}

pub(super) fn glass(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for hertz in [523.3, 784.0, 1174.7, 1568.0, 2349.3] {
        let mut force = Drift::new(chance, 0.8);
        let apart = chance.between(0.4, 1.3);
        for (sample, time) in out.iter_mut().zip(fill(seconds, |time| time)) {
            let force = force.next(chance);
            let pair = sin(hertz * time) + sin((hertz + apart) * time);
            *sample += pair * force * force * 180.0 / hertz * held(time, seconds, 0.6);
        }
    }
    out
}

pub(super) fn chime() -> Vec<f32> {
    ring(&[(1046.5, 2.6, 0.5), (1053.0, 2.4, 0.3), (2093.0, 1.5, 0.22), (2888.0, 0.9, 0.14), (5650.0, 0.4, 0.06)])
}

pub(super) fn bell() -> Vec<f32> {
    ring(&[
        (131.0, 5.0, 0.35),
        (262.0, 4.2, 0.5),
        (311.0, 3.2, 0.32),
        (392.5, 2.6, 0.22),
        (524.0, 2.2, 0.3),
        (717.0, 1.3, 0.14),
        (1050.0, 0.8, 0.1),
    ])
}
