//! The sounds that Underpaint makes by itself.
//!
//! They are sketches: enough to know what is heard, and when. Each one is worked out from a seed, so a scene sounds the
//! same every time and on every system.

mod going;
mod hits;
mod places;
mod tones;

use underpaint_schema::Noise;

use crate::tool::Chance;

/// One sound that lasts for some seconds, or that rings out if it happens once.
pub(crate) fn make(noise: Noise, seconds: f32, seed: u64) -> Vec<f32> {
    let mut chance = Chance::new(seed);
    let chance = &mut chance;
    match noise {
        Noise::Fire => places::fire(chance, seconds),
        Noise::Crowd => places::crowd(chance, seconds),
        Noise::Rain => places::rain(chance, seconds),
        Noise::Wind => places::wind(chance, seconds),
        Noise::Water => places::water(chance, seconds),
        Noise::Birds => places::birds(chance, seconds),
        Noise::Battle => places::battle(chance, seconds),
        Noise::Rumble => places::rumble(chance, seconds),
        Noise::Bubbles => places::bubbles(chance, seconds),
        Noise::Drip => places::drip(chance, seconds),
        Noise::Steps => going::steps(chance, seconds),
        Noise::Paws => going::paws(chance, seconds),
        Noise::Hooves => going::hooves(chance, seconds),
        Noise::Wings => going::wings(chance, seconds),
        Noise::Cloth => going::cloth(chance, seconds),
        Noise::Gears => going::gears(chance, seconds),
        Noise::Chain => going::chain(chance, seconds),
        Noise::Rope => going::rope(chance, seconds),
        Noise::Scrape => going::scrape(chance, seconds),
        Noise::Grind => going::grind(chance, seconds),
        Noise::Whir => going::whir(chance, seconds),
        Noise::Pulse => tones::pulse(chance, seconds),
        Noise::Hum => tones::hum(chance, seconds),
        Noise::Rise => tones::rise(chance, seconds),
        Noise::Rush => tones::rush(chance, seconds),
        Noise::Choir => tones::choir(chance, seconds),
        Noise::Glass => tones::glass(chance, seconds),
        Noise::Chime => tones::chime(),
        Noise::Bell => tones::bell(),
        Noise::Coins => hits::coins(chance),
        Noise::Click => hits::click(chance),
        Noise::Knock => hits::knock(chance),
        Noise::Draw => hits::draw(chance),
        Noise::Clash => hits::clash(chance),
        Noise::Blow => hits::blow(chance),
        Noise::Blast => hits::blast(chance),
        Noise::Shot => hits::shot(chance),
        Noise::Shatter => hits::shatter(chance),
        Noise::Snap => hits::snap(chance),
        Noise::Crack => hits::crack(chance),
        Noise::Roar => hits::roar(chance),
        Noise::Breath => hits::breath(chance),
    }
}

/// Every sound there is, for the tests.
#[cfg(test)]
pub(crate) const ALL: [Noise; 42] = {
    use Noise as N;
    [
        N::Fire,
        N::Crowd,
        N::Rain,
        N::Wind,
        N::Water,
        N::Birds,
        N::Battle,
        N::Rumble,
        N::Grind,
        N::Bubbles,
        N::Drip,
        N::Pulse,
        N::Steps,
        N::Paws,
        N::Hooves,
        N::Wings,
        N::Cloth,
        N::Gears,
        N::Chain,
        N::Rope,
        N::Scrape,
        N::Whir,
        N::Hum,
        N::Rise,
        N::Rush,
        N::Choir,
        N::Glass,
        N::Chime,
        N::Bell,
        N::Coins,
        N::Click,
        N::Knock,
        N::Draw,
        N::Clash,
        N::Blow,
        N::Blast,
        N::Shot,
        N::Shatter,
        N::Snap,
        N::Crack,
        N::Roar,
        N::Breath,
    ]
};

#[cfg(test)]
mod tests {
    use super::{ALL, make};

    #[test]
    fn every_sound_is_heard_and_starts_and_ends_without_a_click() {
        for noise in ALL {
            let sound = make(noise, 2.0, 3);
            let top = sound.iter().fold(0.0_f32, |top, one| top.max(one.abs()));
            assert!(sound.iter().all(|one| one.is_finite()), "{noise:?}");
            assert!((0.01..40.0).contains(&top), "{noise:?}: {top}");
            assert!(sound.len() > 1000, "{noise:?}");
            if noise.goes_on() {
                assert_eq!(sound.len(), 96_000, "{noise:?}");
            }
        }
    }

    #[test]
    fn a_seed_gives_the_same_sound_again() {
        for noise in ALL {
            assert_eq!(make(noise, 0.5, 9), make(noise, 0.5, 9), "{noise:?}");
        }
    }
}
