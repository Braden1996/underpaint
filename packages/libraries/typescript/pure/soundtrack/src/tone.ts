/** Samples in a second. */
export const RATE = 48_000;

/** A sound for one ear. */
export type Mono = Float32Array;

/** A sound for two ears. Both are equally long. */
export type Stereo = readonly [left: Mono, right: Mono];

export const count = (seconds: number): number => Math.max(0, Math.round(seconds * RATE));

export const gainOf = (decibels: number): number => 10 ** (decibels / 20);

export const decibelsOf = (gain: number): number => 20 * Math.log10(Math.max(gain, 1e-9));

export const clamp = (value: number, least: number, most: number): number => Math.min(most, Math.max(least, value));

export const silence = (samples: number): Stereo => [new Float32Array(samples), new Float32Array(samples)];

export const eachEar = (sound: Stereo, change: (one: Mono) => Mono): Stereo => [change(sound[0]), change(sound[1])];

export const part = (sound: Stereo, from: number, until: number): Stereo =>
  eachEar(sound, (one) => one.slice(Math.max(0, from), Math.max(0, until)));

/** Both ears as one. */
export const middle = ([left, right]: Stereo): Mono => left.map((value, index) => (value + (right[index] ?? 0)) / 2);

export const loudest = (sound: Stereo): number => {
  let top = 0;
  for (const one of sound) {
    for (const value of one) {
      top = Math.max(top, Math.abs(value));
    }
  }
  return top;
};

/** How strong a sound is, over all its samples. */
export const strength = ([left, right]: Stereo): number => {
  let power = 0;
  for (const [index, value] of left.entries()) {
    power += value * value + (right[index] ?? 0) ** 2;
  }
  return Math.sqrt(power / Math.max(1, 2 * left.length));
};

/** The same sound with a gain for each of its samples. */
export const shaped = (sound: Stereo, gain: (sample: number) => number): Stereo =>
  eachEar(sound, (one) => one.map((value, index) => value * gain(index)));

/** Adds a sound to another one, from a sample on. What does not fit is left out. */
export function lay(under: Stereo, over: Stereo, from: number, gain = 1): void {
  for (const [ear, one] of over.entries()) {
    const out = under[ear === 0 ? 0 : 1];
    const last = Math.min(one.length, out.length - from);
    for (let index = Math.max(0, -from); index < last; index += 1) {
      out[from + index] = (out[from + index] ?? 0) + (one[index] ?? 0) * gain;
    }
  }
}

/** Fades in and out, in seconds, so that no edge clicks. */
export function faded(sound: Stereo, starts: number, ends: number): Stereo {
  const [first, last, whole] = [Math.max(1, count(starts)), Math.max(1, count(ends)), sound[0].length];
  return shaped(sound, (index) => Math.min(1, (index + 1) / first) * Math.min(1, (whole - index) / last));
}

/** The same sound faster and higher, or slower and lower, as when a tape runs at another speed. */
export function run(sound: Stereo, speed: number): Stereo {
  const long = Math.floor(sound[0].length / speed);
  return eachEar(sound, (one) =>
    Float32Array.from({ length: long }, (_, index) => {
      const at = index * speed;
      const before = Math.floor(at);
      const [here, next] = [one[before] ?? 0, one[before + 1] ?? 0];
      return here + (next - here) * (at - before);
    }),
  );
}

/** Lets through what is lower or higher than a frequency. Twelve decibels for each octave beyond it. */
export function passed(one: Mono, kind: "low" | "high", hertz: number): Mono {
  const turn = (2 * Math.PI * clamp(hertz, 10, RATE * 0.45)) / RATE;
  const [cos, wide] = [Math.cos(turn), Math.sin(turn) / Math.SQRT2];
  const edge = kind === "low" ? 1 - cos : 1 + cos;
  const whole = 1 + wide;
  const [b0, b1] = [edge / 2 / whole, (kind === "low" ? edge : -edge) / whole];
  const [a1, a2] = [(-2 * cos) / whole, (1 - wide) / whole];
  let [x1, x2, y1, y2] = [0, 0, 0, 0];
  return one.map((x) => {
    const y = b0 * x + b1 * x1 + b0 * x2 - a1 * y1 - a2 * y2;
    [x2, x1, y2, y1] = [x1, x, y1, y];
    return y;
  });
}

export const low = (sound: Stereo, hertz: number): Stereo => eachEar(sound, (one) => passed(one, "low", hertz));

export const high = (sound: Stereo, hertz: number): Stereo => eachEar(sound, (one) => passed(one, "high", hertz));

/** Chance that is the same on every machine, from 0 to 1. */
export function chance(seed: number): () => number {
  let state = Math.trunc(seed) + 0x6d_2b_79_f5;
  return () => {
    state = Math.trunc(state + 0x6d_2b_79_f5);
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 4_294_967_296;
  };
}

/** The value of a curve at one point. Before its first point and after its last one it stays level. */
export function along(curve: readonly (readonly [at: number, value: number])[], at: number): number {
  const next = curve.findIndex(([when]) => when > at);
  const after = curve[next];
  const before = curve[next - 1];
  if (after === undefined) {
    return curve.at(-1)?.[1] ?? 0;
  }
  if (before === undefined) {
    return after[1];
  }
  return before[1] + ((after[1] - before[1]) * (at - before[0])) / (after[0] - before[0]);
}

/** Seconds of quiet at the start of a recording. */
export function lead(sound: Stereo): number {
  const top = loudest(sound);
  return (
    Math.max(
      0,
      middle(sound).findIndex((value) => Math.abs(value) > top * 0.06),
    ) / RATE
  );
}
