import type { Feeling } from "@underpaint/overpaint";

import type { Vec3 } from "./math.ts";

interface StrokeGlowProfile {
  readonly coldRgb: Vec3;
  readonly warmRgb: Vec3;
  readonly hotRgb: Vec3;
  readonly paperScorchStrength: number;
}

const GOLD_STROKE_GLOW: StrokeGlowProfile = {
  coldRgb: [0.34, 0.1, 0.004],
  warmRgb: [1.05, 0.4, 0.02],
  hotRgb: [1.8, 0.82, 0.1],
  paperScorchStrength: 0.6,
};

const STROKE_GLOW_BY_FEELING: Record<Feeling, StrokeGlowProfile> = {
  danger: {
    coldRgb: [0.4, 0.016, 0],
    warmRgb: [1.25, 0.13, 0.006],
    hotRgb: [1.9, 0.33, 0.014],
    paperScorchStrength: 1,
  },
  anger: {
    coldRgb: [0.28, 0.002, 0.004],
    warmRgb: [0.92, 0.012, 0.012],
    hotRgb: [1.7, 0.05, 0.03],
    paperScorchStrength: 0.8,
  },
  love: {
    coldRgb: [0.32, 0.01, 0.085],
    warmRgb: [1.02, 0.065, 0.3],
    hotRgb: [1.7, 0.24, 0.62],
    paperScorchStrength: 0.25,
  },
  sorrow: {
    coldRgb: [0.01, 0.035, 0.15],
    warmRgb: [0.03, 0.16, 0.7],
    hotRgb: [0.12, 0.46, 1.5],
    paperScorchStrength: 0.2,
  },
  gain: GOLD_STROKE_GLOW,
  name: GOLD_STROKE_GLOW,
};

const ORDERED_FEELINGS = Object.keys(STROKE_GLOW_BY_FEELING);

export const INK_RED_CHANNEL_FEELING_STRIDE = 16;
export const FEELING_COUNT: number = ORDERED_FEELINGS.length;

export const encodeFeelingInInkRedChannel = (feeling: Feeling): number =>
  (ORDERED_FEELINGS.indexOf(feeling) + 1) * INK_RED_CHANNEL_FEELING_STRIDE;

const ORDERED_GLOW_PROFILES = Object.values(STROKE_GLOW_BY_FEELING);

export const FEELING_SHADER_PALETTE_UNIFORMS: Readonly<Record<string, readonly number[]>> = {
  uCold: ORDERED_GLOW_PROFILES.flatMap((profile) => profile.coldRgb),
  uWarm: ORDERED_GLOW_PROFILES.flatMap((profile) => profile.warmRgb),
  uHot: ORDERED_GLOW_PROFILES.flatMap((profile) => profile.hotRgb),
  uScorch: ORDERED_GLOW_PROFILES.map((profile) => profile.paperScorchStrength),
};
