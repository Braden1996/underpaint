import { natureOf } from "./contact.ts";
import type { Place } from "./plan.ts";
import { chance, count, type Mono, passed, RATE, type Stereo } from "./tone.ts";

/** Metres that sound goes in a second. */
const SPEED = 343;

/** A wall of the air itself takes high sounds away in large rooms. */
const AIR = 0.02;

/** Seconds until an echo is a thousandth as strong, by Eyring's rule: from the size of the room and from what its walls give back. */
export function lasting({ size, walls, floor }: Place): readonly [low: number, high: number] {
  const [wide, tall, long] = size;
  const [ground, side] = [2 * wide * long, 2 * tall * (wide + long)];
  const around = natureOf(walls).back;
  const under = natureOf(floor ?? walls).back;
  const seconds = (band: 0 | 1): number => {
    const back = (around[band] * (side + ground / 2) + under[band] * (ground / 2)) / (side + ground);
    const lost = -(side + ground) * Math.log(Math.min(0.995, back)) + (band === 1 ? AIR * wide * tall * long : 0);
    return Math.min(6, Math.max(0.12, (0.161 * wide * tall * long) / lost));
  };
  return [seconds(0), seconds(1)];
}

/** What comes back from the walls: a few single echoes at first, whose times are the size of the room, and then the tail. */
export function echoOf(place: Place): Stereo {
  const [deep, bright] = lasting(place);
  const length = count(Math.max(deep, bright) * 1.1);
  const near = Math.min(...place.size);
  const starts = near / SPEED;
  const back = natureOf(place.walls).back[1];
  const ear = (seed: number): Mono => {
    const random = chance(seed);
    const noise = Float32Array.from({ length }, () => random() * 2 - 1);
    const [dull, sharp] = [passed(noise, "low", 900), passed(noise, "high", 900)];
    const out = dull.map((value, index) => {
      const at = index / RATE;
      const grown = 1 - Math.exp(-Math.max(0, at - starts) / 0.012);
      return (
        grown * (value * Math.exp((-6.9 * at) / deep) + (sharp[index] ?? 0) * back * Math.exp((-6.9 * at) / bright))
      );
    });
    for (const metres of place.size) {
      for (const times of [1, 2]) {
        const at = count((metres * times) / SPEED + random() * 0.001);
        if (at < length) {
          out[at] = (out[at] ?? 0) + 2.5 * back ** times * (times === 1 ? 1 : -1);
        }
      }
    }
    // The deepest part only makes a mix muddy.
    const clean = passed(out, "high", 160);
    const power = Math.sqrt(clean.reduce((sum, value) => sum + value * value, 0));
    return clean.map((value) => value / Math.max(power, 1e-9));
  };
  return [ear(11), ear(23)];
}
