export type Point = readonly [number, number];
export type Color = readonly [number, number, number];

export const clamp = (value: number, low = 0, high = 1): number => Math.min(high, Math.max(low, value));
export const mix = (from: number, to: number, factor: number): number => from + (to - from) * factor;
export const smooth = (value: number): number => clamp(value) ** 2 * (3 - 2 * clamp(value));
export const easeOutCubic = (value: number): number => 1 - (1 - clamp(value)) ** 3;
export const deterministicRandom = (seed: number): number => {
  const hashed = Math.sin(seed * 127.1 + 311.7) * 43758.5453;
  return hashed - Math.floor(hashed);
};

export const hexToRgbColor = (hex: string): Color => {
  const channel = (offset: number): number => Number.parseInt(hex.slice(offset, offset + 2), 16) / 255;
  return [channel(1), channel(3), channel(5)];
};
