import type { Second } from "@underpaint/overpaint";

import type { Chase, SoundtrackPlan, Tension } from "./plan.ts";
import type { Sounds } from "./mix.ts";
import { going } from "./strike.ts";
import {
  along,
  lead,
  clamp,
  count,
  eachEar,
  faded,
  gainOf,
  high,
  lay,
  loudest,
  low,
  middle,
  part,
  RATE,
  shaped,
  silence,
  type Stereo,
  strength,
} from "./tone.ts";

/** Decibels against the takes, whose own steps and hits stay in front. These are the ones of a film that its owner liked. */
const [DARK, LIT, RISE] = [-10, -4, 0];
/** Decibels of a beat without danger, and what the nearest danger adds. */
const [BEAT, NEARER] = [-12, 14];
/** Seconds between two beats without danger, and what the nearest danger takes away. */
const [SLOW, QUICKER] = [1.05, 0.6];
/** A heart beats twice: seconds until the second beat, and its decibels. */
const [AGAIN, SOFTER] = [0.16, -7];
/** The most beats in a second that are still beats, and not a buzz. */
export const FASTEST: Second = 0.2;

const even = (sound: Stereo): Stereo => {
  const gain = 1 / Math.max(strength(sound), 1e-6);
  return shaped(sound, () => gain);
};

const topped = (sound: Stereo): Stereo => {
  const gain = 1 / Math.max(loudest(sound), 1e-6);
  return shaped(sound, () => gain);
};

/** Gives a deep sound overtones, so that a phone has something to play. */
const warm = (sound: Stereo, much: number): Stereo =>
  eachEar(sound, (one) => one.map((value) => Math.tanh(value * much) / Math.tanh(much)));

/** The seconds on which the drum beats. */
export function beatsOf(danger: Tension["danger"], { from, until, every }: Chase): readonly Second[] {
  const beats: Second[] = [];
  for (let at = from; at < until;) {
    beats.push(at);
    const wait =
      every === undefined
        ? SLOW - QUICKER * along(danger, at)
        : every[0] * (every[1] / every[0]) ** ((at - from) / (until - from));
    at += Math.max(FASTEST, wait);
  }
  return beats;
}

/** One low sound under the whole film. Only its depth is there at first, and the nearer the danger is, the more of it is heard. */
function drone(out: Stereo, recorded: Stereo, near: (sample: number) => number): void {
  const one = even(going(recorded, out[0].length / RATE));
  const dark = even(low(low(one, 300), 300));
  const lit = even(high(high(warm(one, 0.8), 150), 150));
  lay(
    out,
    shaped(dark, (sample) => Math.sqrt(near(sample))),
    0,
    gainOf(DARK),
  );
  lay(
    out,
    shaped(lit, (sample) => near(sample) ** 1.3),
    0,
    gainOf(LIT),
  );
}

/** One blow from all the recordings of it, with overtones. */
function blowOf(recorded: readonly Stereo[]): Stereo {
  const all = recorded.map((one) => topped(part(one, count(lead(one)), one[0].length)));
  const out = silence(Math.max(0, ...all.map(([left]) => left.length)));
  for (const [index, one] of all.entries()) {
    lay(out, one, 0, index === 0 ? 1 : 0.7);
  }
  const deep = topped(out);
  const both = eachEar(deep, (one) => one.slice());
  lay(both, high(high(warm(deep, 5), 180), 180), 0, 0.55);
  return faded(topped(both), 0.003, 0.05);
}

/** The drone, the drum and the rises of a film, against takes of the strength 1. */
export function tensed({ tension, seconds }: SoundtrackPlan, sounds: Sounds): Stereo {
  const out = silence(count(seconds));
  if (tension === undefined) {
    return out;
  }
  const { danger, drum = [], chases = [], rises = [] } = tension;
  const nearAt = (at: Second): number => clamp(along(danger, at), 0, 1);
  if (tension.drone !== undefined) {
    drone(out, sounds(tension.drone), (sample) => nearAt(sample / RATE));
  }
  if (drum.length > 0) {
    const blow = blowOf(drum.map(sounds));
    for (const at of chases.flatMap((chase) => beatsOf(danger, chase))) {
      const loud = BEAT + NEARER * nearAt(at);
      lay(out, blow, count(at), gainOf(loud));
      lay(out, blow, count(at + AGAIN), gainOf(loud + SOFTER));
    }
  }
  if (tension.riser !== undefined) {
    const recorded = topped(sounds(tension.riser));
    const top = middle(recorded).reduce(
      (best, value, index) => (Math.abs(value) > best.value ? { index, value: Math.abs(value) } : best),
      { index: 0, value: 0 },
    ).index;
    for (const [from, until] of rises) {
      const long = Math.min(count(until - from), top);
      lay(out, faded(part(recorded, top - long, top), (until - from) / 2, 0.02), count(until) - long, gainOf(RISE));
    }
  }
  return out;
}
