export type Vec3 = readonly [number, number, number];
export type Point = readonly [number, number];
export type ColumnMajorMat3 = readonly [number, number, number, number, number, number, number, number, number];

export const clamp = (value: number, low = 0, high = 1): number => Math.min(high, Math.max(low, value));
export const mix = (from: number, to: number, factor: number): number => from + (to - from) * factor;
export const smooth = (value: number): number => clamp(value) ** 2 * (3 - 2 * clamp(value));

export const deterministicRandom = (seed: number): number => {
  const hashed = Math.sin(seed * 127.1 + 311.7) * 43758.5453;
  return hashed - Math.floor(hashed);
};

export const readNumber = (list: ArrayLike<number>, index: number): number => list[index] ?? 0;

export const addAt = (list: Float32Array, index: number, delta: number): void => {
  list[index] = readNumber(list, index) + delta;
};

export function columnMajorRotationMat3(xRadians: number, yRadians: number, zRadians: number): ColumnMajorMat3 {
  const [cx, cy, cz, sx, sy, sz] = [
    Math.cos(xRadians),
    Math.cos(yRadians),
    Math.cos(zRadians),
    Math.sin(xRadians),
    Math.sin(yRadians),
    Math.sin(zRadians),
  ];
  return [
    cy * cz,
    cx * sz + sx * sy * cz,
    sx * sz - cx * sy * cz,
    -cy * sz,
    cx * cz - sx * sy * sz,
    sx * cz + cx * sy * sz,
    sy,
    -sx * cy,
    cx * cy,
  ];
}
