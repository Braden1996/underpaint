import type { Mono } from "./tone.ts";

/** Turns samples into waves, or back. The number of samples is a power of two. */
export function waves(real: Float64Array, other: Float64Array, isBack: boolean): void {
  const size = real.length;
  for (let index = 1, mirror = 0; index < size; index += 1) {
    let bit = size >> 1;
    for (; (mirror & bit) !== 0; bit >>= 1) {
      mirror ^= bit;
    }
    mirror ^= bit;
    if (index < mirror) {
      [real[index], real[mirror]] = [real[mirror] ?? 0, real[index] ?? 0];
      [other[index], other[mirror]] = [other[mirror] ?? 0, other[index] ?? 0];
    }
  }
  for (let wide = 2; wide <= size; wide *= 2) {
    const angle = ((isBack ? 2 : -2) * Math.PI) / wide;
    const half = wide / 2;
    const turns = Float64Array.from({ length: wide }, (_, index) =>
      index < half ? Math.cos(angle * index) : Math.sin(angle * (index - half)),
    );
    for (let start = 0; start < size; start += wide) {
      for (let step = 0; step < half; step += 1) {
        const [one, two] = [start + step, start + step + half];
        const [cos, sin] = [turns[step] ?? 0, turns[step + half] ?? 0];
        const [a, b] = [real[two] ?? 0, other[two] ?? 0];
        const [x, y] = [a * cos - b * sin, a * sin + b * cos];
        const [u, v] = [real[one] ?? 0, other[one] ?? 0];
        real[one] = u + x;
        other[one] = v + y;
        real[two] = u - x;
        other[two] = v - y;
      }
    }
  }
}

/** A sound as a room gives it back. It is as long as both together. */
export function inRoom(one: Mono, echo: Mono): Mono {
  const long = one.length + echo.length;
  const size = 2 ** Math.ceil(Math.log2(Math.max(2, long)));
  // Two sounds without a second half of their own fit into one turn.
  const real = new Float64Array(size);
  const other = new Float64Array(size);
  real.set(one);
  other.set(echo);
  waves(real, other, false);
  const outReal = new Float64Array(size);
  const outOther = new Float64Array(size);
  for (let index = 0; index < size; index += 1) {
    const mirror = (size - index) % size;
    const [a, b, c, d] = [real[index] ?? 0, other[index] ?? 0, real[mirror] ?? 0, other[mirror] ?? 0];
    const [xr, xi, hr, hi] = [(a + c) / 2, (b - d) / 2, (b + d) / 2, (c - a) / 2];
    outReal[index] = xr * hr - xi * hi;
    outOther[index] = xr * hi + xi * hr;
  }
  waves(outReal, outOther, true);
  return Float32Array.from({ length: long }, (_, index) => (outReal[index] ?? 0) / size);
}
