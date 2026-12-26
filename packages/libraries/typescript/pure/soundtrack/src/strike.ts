import { forceOf, type Take } from "./choose.ts";
import type { Contact } from "./contact.ts";
import { clamp, count, faded, lay, loudest, low, part, run, shaped, silence, type Stereo } from "./tone.ts";

/** Seconds before a hit that belong to it, and seconds in which the blow itself is over. */
const BEFORE = 0.008;
const BLOW = 0.035;
/** The longest that a hit rings. */
const RINGS = 3;
/** The energy, in joules, of a hit that is as loud as a voice: a chair that falls over. */
const PLAIN = 40;

/** Decibels for the force of a contact. Ten times the energy is six decibels, less than in the open air, so that a mix can hold both. */
export function loudnessOf(contact: Contact): number {
  const { mass, speed } = forceOf(contact);
  if (contact.kind === "step") {
    return clamp(-9 + 14 * Math.log10(speed / 1.5) + 4 * Math.log10(mass / 70), -20, -2);
  }
  return clamp(6 * Math.log10((0.5 * mass * speed ** 2) / PLAIN), -24, 8);
}

/** One hit out of a recording that may hold several, as loud as every other one. */
export function hitOf(sound: Stereo, { recording, hit }: Take): Stereo {
  const hits = recording.hits ?? [0];
  const [at, next] = [hits[hit] ?? 0, hits[hit + 1]];
  const long = next === undefined ? RINGS : Math.min(RINGS, next - at - BEFORE);
  const one = part(sound, count(at) - count(BEFORE), count(at + long));
  const top = loudest(one);
  return shaped(faded(one, 0.002, Math.min(0.15, long / 3)), () => 1 / Math.max(top, 1e-6));
}

/**
 * A recording as it would sound with another mass and another speed.
 *
 * The blow and the ring are two sounds. A heavier thing rings lower and longer, because it is larger: its size goes with the third root of its mass. A
 * faster one has a sharper blow, and a glancing one a duller one. So one good recording stands for many things.
 */
export function struck(recorded: Stereo, take: Take, contact: Contact, vary: number): Stereo {
  const [wanted, has] = [forceOf(contact), forceOf(take.recording)];
  const larger = clamp((wanted.mass / has.mass) ** (1 / 3), 0.62, 1.7);
  const faster = clamp(wanted.speed / has.speed, 0.1, 4);
  const one = hitOf(recorded, take);
  const edge = count(BEFORE + BLOW);
  // Both halves cross over in the last third of the blow.
  const share = (sample: number): number => clamp((sample - edge * 0.66) / (edge * 0.34), 0, 1);
  const blow = part(
    shaped(one, (sample) => 1 - share(sample)),
    0,
    edge,
  );
  const ring = shaped(one, share);
  const slightly = 2 ** ((vary - 0.5) / 8);
  // The ear hears a small change of the blow as another thing, so it follows the size only half way.
  const sharp = low(run(blow, slightly / Math.sqrt(larger)), clamp(15_000 * Math.sqrt(faster), 1200, 20_000));
  const long = run(ring, slightly / larger);
  const starts = count(BEFORE);
  const out = silence(Math.max(sharp[0].length, long[0].length));
  lay(out, sharp, 0, clamp(faster ** 0.35, 0.5, 1.5));
  // The ring has moved with its tape, and has to begin where the blow ends.
  lay(out, long, Math.round(starts - starts * larger), clamp(faster ** 0.15, 0.7, 1.2));
  return out;
}

/** The pieces that fall after something breaks: more of them, and smaller ones, the harder it breaks. */
export function pieces(recorded: Stereo, take: Take, contact: Contact, random: () => number): Stereo {
  const { mass, speed } = forceOf(contact);
  const many = Math.round(clamp(3 + 2.5 * Math.log2(1 + (mass * speed ** 2) / 20), 3, 24));
  const out = silence(count(RINGS));
  const hits = take.recording.hits?.length ?? 1;
  for (let piece = 0; piece < many; piece += 1) {
    const one = hitOf(recorded, { recording: take.recording, hit: Math.floor(random() * hits) });
    const later = 0.05 - 0.45 * Math.log(1 - random() * 0.97);
    lay(out, run(one, 0.8 + random() * 0.9), count(later), 0.6 * (0.25 + 0.75 * random()) * Math.exp(-later));
  }
  return faded(out, 0.001, 0.3);
}

/** A recording that goes on for as long as it is wanted, with its end faded into its start. */
export function going(recorded: Stereo, seconds: number, from = 0): Stereo {
  const source = part(recorded, count(from), recorded[0].length);
  const [wanted, has] = [count(seconds), source[0].length];
  const over = Math.min(count(0.1), Math.floor(has / 4));
  const out = silence(wanted);
  const step = Math.max(1, has - over);
  const round = shaped(source, (sample) =>
    Math.min(1, Math.sin((Math.PI / 2) * Math.min(1, (has - sample) / Math.max(1, over)))),
  );
  const again = shaped(round, (sample) => Math.sin((Math.PI / 2) * Math.min(1, sample / Math.max(1, over))));
  for (let start = 0; start < wanted; start += step) {
    lay(out, start === 0 ? round : again, start);
  }
  return out;
}
