//! What a place sounds like.

use crate::tool::{Chance, Drift, Filter, burst, count, fall, fill, lay, ring, second, sin, slide, still, swell};

pub(super) fn fire(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let (mut deep, mut air) = (Filter::default(), Filter::default());
    let mut drift = Drift::new(chance, 3.0);
    let mut out = fill(seconds, |_| {
        let hiss = chance.hiss();
        let lives = 0.4 + 0.6 * drift.next(chance);
        deep.pass(hiss, 140.0, 0.8).low * 1.1 * lives + air.pass(hiss, 3200.0, 0.8).band * 0.02
    });
    for at in chance.moments(seconds, 11.0) {
        let (long, loud) = (chance.between(0.004, 0.02), chance.share());
        let low = chance.between(900.0, 3000.0);
        lay(&mut out, at, &burst(chance, long, low, 9000.0), 0.1 + 0.9 * loud * loud * loud);
    }
    for at in chance.moments(seconds, 0.5) {
        let hertz = chance.between(500.0, 1100.0);
        lay(&mut out, at, &ring(&[(hertz, 0.05, 0.5), (hertz * 1.7, 0.03, 0.3)]), 0.7);
    }
    out
}

/// People who talk: tones at the pitch of a voice, through the two hollows of a mouth, a few syllables at a time.
pub(super) fn crowd(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for _ in 0..14 {
        let (pitch, loud) = (chance.between(85.0, 210.0), chance.between(0.2, 1.0));
        let speed = chance.between(3.0, 5.5);
        let (mut first, mut other) = (Filter::default(), Filter::default());
        let (mut tone, mut mouth) = (Drift::new(chance, 2.0), Drift::new(chance, speed));
        let (mut speaks, mut syllable) = (Drift::new(chance, 0.5), Drift::new(chance, speed * 1.6));
        let mut turns = chance.share();
        for sample in &mut out {
            turns += pitch * (0.85 + 0.3 * tone.next(chance)) / crate::tool::RATE_F;
            let throat = 1.0 - 2.0 * (turns - libm::floorf(turns)) + chance.hiss() * 0.15;
            let open = mouth.next(chance);
            let gate = ((speaks.next(chance) - 0.35) * 5.0).clamp(0.0, 1.0) * syllable.next(chance);
            let low = first.pass(throat, 320.0 + 480.0 * open, 4.0).band;
            let high = other.pass(throat, 1900.0 - 800.0 * open, 5.0).band;
            *sample += (low + high * 0.35) * gate * loud * 0.25;
        }
    }
    // A room swallows the edges of the words.
    let mut wall = Filter::default();
    out.iter().map(|sample| wall.pass(*sample, 1100.0, 0.7).low).collect()
}

pub(super) fn rain(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let (mut low, mut high) = (Filter::default(), Filter::default());
    let mut drift = Drift::new(chance, 0.7);
    let mut out = fill(seconds, |_| {
        let kept = low.pass(chance.hiss(), 900.0, 0.7).high;
        high.pass(kept, 7000.0, 0.7).low * (0.16 + 0.06 * drift.next(chance))
    });
    for at in chance.moments(seconds, 90.0) {
        let (hertz, loud) = (chance.between(1500.0, 5200.0), chance.share());
        lay(&mut out, at, &ring(&[(hertz, 0.02, 1.0)]), 0.3 * loud * loud);
    }
    out
}

pub(super) fn wind(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let (mut body, mut edge) = (Filter::default(), Filter::default());
    let (mut pitch, mut force) = (Drift::new(chance, 0.6), Drift::new(chance, 0.45));
    fill(seconds, |_| {
        let (hiss, force) = (chance.hiss(), force.next(chance));
        let hertz = 220.0 + 420.0 * pitch.next(chance) * (0.4 + force);
        let gust = 0.25 + 0.75 * force * force;
        body.pass(hiss, hertz, 1.6).band * gust + edge.pass(hiss, hertz * 3.1, 5.0).band * gust * force * 0.25
    })
}

pub(super) fn water(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let (mut deep, mut foam) = (Filter::default(), Filter::default());
    let mut drift = Drift::new(chance, 0.35);
    let mut out = fill(seconds, |time| {
        let hiss = chance.hiss();
        let wave = swell(libm::fmodf(time, 4.3) / 4.3) * 0.7 + 0.3 * drift.next(chance);
        deep.pass(hiss, 260.0 + 340.0 * wave, 0.7).low * (0.2 + 0.8 * wave)
            + foam.pass(hiss, 2600.0, 0.7).band * wave * wave * 0.12
    });
    for at in chance.moments(seconds, 3.5) {
        let hertz = chance.between(260.0, 700.0);
        lay(&mut out, at, &slide(hertz, hertz * 1.6, 0.07, |share| swell(share) * (1.0 - share)), 0.25);
    }
    out
}

pub(super) fn birds(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    // Each bird has its own song, and sings it again and again.
    for _ in 0..4 {
        let (base, far) = (chance.between(2400.0, 4300.0), chance.between(0.15, 0.7));
        let notes: Vec<(f32, f32, f32)> = (0..3 + count(chance.share() * 3.0 / crate::tool::RATE_F))
            .map(|_| (chance.between(0.85, 1.35), chance.between(0.7, 1.4), chance.between(0.05, 0.13)))
            .collect();
        for start in chance.moments(seconds, 0.45) {
            let mut at = start;
            for (from, to, long) in &notes {
                let note = slide(base * from, base * from * to, *long, swell);
                lay(&mut out, at, &note, far);
                lay(&mut out, at + 0.11, &note, far * 0.18);
                at += long + 0.045;
            }
        }
    }
    let mut leaves = Filter::default();
    let mut drift = Drift::new(chance, 0.5);
    for sample in &mut out {
        *sample += leaves.pass(chance.hiss(), 2200.0, 0.7).band * 0.03 * drift.next(chance);
    }
    out
}

/// A fight heard from some way off: steel, weight and shouts, with the edges gone.
pub(super) fn battle(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for at in chance.moments(seconds, 3.2) {
        let (hit, loud) = (super::hits::clash(chance), chance.between(0.1, 0.5));
        lay(&mut out, at, &hit, loud);
    }
    for at in chance.moments(seconds, 1.6) {
        let loud = chance.between(0.2, 0.6);
        lay(&mut out, at, &super::hits::knock(chance), loud);
    }
    for at in chance.moments(seconds, 1.8) {
        let (pitch, loud, long) = (chance.between(140.0, 260.0), chance.between(0.4, 1.0), chance.between(0.3, 0.8));
        lay(&mut out, at, &shout(chance, pitch, long), loud);
    }
    let mut far = Filter::default();
    let mut boil = Filter::default();
    out.iter()
        .map(|sample| far.pass(*sample, 1500.0, 0.7).low + boil.pass(chance.hiss(), 220.0, 0.7).low * 0.25)
        .collect()
}

/// Somebody who calls out, without words.
fn shout(chance: &mut Chance, pitch: f32, long: f32) -> Vec<f32> {
    let (mut first, mut other) = (Filter::default(), Filter::default());
    let mut turns = 0.0;
    fill(long, |time| {
        let share = time / long;
        turns += pitch * (1.0 + 0.25 * swell(share)) / crate::tool::RATE_F;
        let throat = 1.0 - 2.0 * (turns - libm::floorf(turns)) + chance.hiss() * 0.3;
        (first.pass(throat, 760.0, 4.0).band + other.pass(throat, 1250.0, 5.0).band * 0.6) * swell(libm::sqrtf(share))
    })
}

pub(super) fn rumble(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let (mut deep, mut mud) = (Filter::default(), Filter::default());
    let mut force = Drift::new(chance, 1.1);
    let mut out = fill(seconds, |time| {
        let force = 0.35 + 0.65 * force.next(chance);
        let hiss = chance.hiss();
        (deep.pass(hiss, 70.0, 1.2).low * 3.0 + mud.pass(hiss, 240.0, 0.7).low * 0.5) * force + sin(41.0 * time) * 0.1
    });
    for at in chance.moments(seconds, 1.6) {
        let hertz = chance.between(60.0, 130.0);
        lay(&mut out, at, &slide(hertz, hertz * 1.9, 0.16, swell), 0.4);
    }
    out
}

pub(super) fn bubbles(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for at in chance.moments(seconds, 15.0) {
        let (hertz, long, loud) = (chance.between(280.0, 950.0), chance.between(0.03, 0.09), chance.share());
        lay(&mut out, at, &slide(hertz, hertz * 1.7, long, |share| swell(share) * (1.0 - share)), 0.2 + 0.8 * loud);
    }
    out
}

pub(super) fn drip(chance: &mut Chance, seconds: f32) -> Vec<f32> {
    let mut out = still(seconds);
    for at in chance.moments(seconds, 1.7) {
        let (hertz, loud) = (chance.between(700.0, 1500.0), chance.between(0.3, 1.0));
        let drop = slide(hertz, hertz * 1.5, 0.09, |share| fall(share, 1.0) * (share * 40.0).min(1.0));
        for echo in 0..5_u8 {
            let times = f32::from(echo);
            lay(&mut out, at + times * 0.13, &drop, loud * libm::powf(0.42, times));
        }
    }
    let mut air = Filter::default();
    for (index, sample) in out.iter_mut().enumerate() {
        *sample += air.pass(chance.hiss(), 400.0, 0.7).low * 0.02 * (1.0 + 0.3 * sin(second(index) * 0.2));
    }
    out
}
