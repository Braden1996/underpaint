import { clamp, decibelsOf, eachEar, gainOf, middle, type Mono, RATE, type Stereo } from "./tone.ts";
import { inRoom, waves } from "./waves.ts";

/** Samples that are measured at once. */
const FRAME = 8192;
const HALF = FRAME / 2;
/** Samples that are bent at once. With the length of the way they fill a power of two. */
const PIECE = 3 * FRAME;
/** The middles of the bands, in hertz: about a third of an octave each. */
const BANDS = Array.from({ length: 28 }, (_, index) => 30 * (16_000 / 30) ** (index / 27));
/** How far a band reaches to both sides, as a factor. */
const WIDE = 1.19;

const hertzOf = (line: number): number => (line * RATE) / FRAME;
const bell = (index: number): number => 0.5 - 0.5 * Math.cos((2 * Math.PI * index) / (FRAME - 1));

const sum = (all: readonly number[]): number => all.reduce((total, value) => total + value, 0);

/** How strong each band is against the whole sound, in decibels. */
function balance(sound: Stereo): readonly number[] {
  const one = middle(sound);
  const power = new Float64Array(HALF);
  for (let start = 0; start + FRAME <= one.length; start += HALF) {
    const real = Float64Array.from({ length: FRAME }, (_, index) => (one[start + index] ?? 0) * bell(index));
    const other = new Float64Array(FRAME);
    waves(real, other, false);
    for (const [line, before] of power.entries()) {
      power[line] = before + (real[line] ?? 0) ** 2 + (other[line] ?? 0) ** 2;
    }
  }
  const between = (from: number, until: number): readonly number[] =>
    Array.from(power.filter((_, line) => hertzOf(line) >= from && hertzOf(line) < until));
  const whole = Math.max(sum(between(30, 16_000)), 1e-30);
  return BANDS.map((middleOf) => {
    const lines = between(middleOf / WIDE, middleOf * WIDE);
    return decibelsOf(Math.sqrt(sum(lines) / Math.max(1, lines.length) / whole));
  });
}

/** The way a sound has to be bent, as an echo that `bent` lays on it. No band moves by more than `most` decibels. */
export function towards(sound: Stereo, like: Stereo, most: number): Mono {
  const [has, wants] = [balance(sound), balance(like)];
  const off = has.map((value, band) => (wants[band] ?? value) - value);
  const smooth = off.map((_, band) => {
    const near = [-2, -1, 0, 1, 2].map((step) => off[clamp(band + step, 0, off.length - 1)] ?? 0);
    return clamp(sum(near) / near.length, -most, most);
  });
  const step = Math.log(16_000 / 30) / 27;
  const decibels = (hertz: number): number => {
    const at = clamp(Math.log(Math.max(hertz, 1) / 30) / step, 0, smooth.length - 1);
    const [first, second] = [smooth[Math.floor(at)] ?? 0, smooth[Math.ceil(at)] ?? 0];
    return first + (second - first) * (at - Math.floor(at));
  };
  const real = Float64Array.from({ length: FRAME }, (_, line) =>
    gainOf(decibels(hertzOf(Math.min(line, FRAME - line)))),
  );
  waves(real, new Float64Array(FRAME), true);
  return Float32Array.from(
    { length: FRAME },
    (_, index) => ((real[(index + HALF) % FRAME] ?? 0) / FRAME) * bell(index),
  );
}

/** The same sound with its bands moved. It stays as long as it was, and in its place. In pieces, because one long turn takes five times as long. */
export const bent = (sound: Stereo, way: Mono): Stereo =>
  eachEar(sound, (one) => {
    const out = new Float32Array(one.length + FRAME);
    for (let start = 0; start < one.length; start += PIECE) {
      for (const [index, value] of inRoom(one.slice(start, start + PIECE), way).entries()) {
        out[start + index] = (out[start + index] ?? 0) + value;
      }
    }
    return out.slice(HALF, HALF + one.length);
  });
