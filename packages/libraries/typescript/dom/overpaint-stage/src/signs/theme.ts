import { hexToRgbColor } from "./math.ts";
import type { Feeling } from "@underpaint/overpaint";

import type { InkPalette } from "./press.ts";
import type { Typeface } from "./word.ts";

export const FRAMES_PER_SECOND = 24;

export const NARRATOR_VOICE_FACE: Typeface = { font: "Texturina", size: 102, bold: 2.5, track: -1 };

export const REEL_CAPTION_STYLE = {
  middleY: 1400,
  lineLead: 112,
  maxLineWidth: 870,
  centerX: 522,
  markedWordScale: 1.18,
  outlineWidth: 6.5,
};

const createInkPalette = (rest: string, lit: string, hot: string, glow: string, edge: string): InkPalette => ({
  rest: hexToRgbColor(rest),
  lit: hexToRgbColor(lit),
  hot: hexToRgbColor(hot),
  glow: hexToRgbColor(glow),
  edge: hexToRgbColor(edge),
});

const createSpokenVoiceInk = (lit: string, hot: string, glow: string): InkPalette =>
  createInkPalette("#a9a49a", lit, hot, glow, "#0a1016");

export const NARRATOR_VOICE_INKS: Record<Feeling | "plain", InkPalette> = {
  plain: createSpokenVoiceInk("#fff1cf", "#ffffff", "#43d2ff"),
  danger: createSpokenVoiceInk("#ff6b3d", "#fff0b8", "#ff3d12"),
  anger: createSpokenVoiceInk("#ff3b3b", "#ffe0d8", "#e00d14"),
  love: createSpokenVoiceInk("#ff8fc4", "#fff0f7", "#ff3d94"),
  sorrow: createSpokenVoiceInk("#8fb4ff", "#f0f6ff", "#3a6bff"),
  gain: createSpokenVoiceInk("#ffd23e", "#fff8d8", "#ff9d12"),
  name: createSpokenVoiceInk("#8df06a", "#f2ffe0", "#3ecf2a"),
};

export const createPrintedInk = (lit: string, glow: string): InkPalette =>
  createInkPalette("#a9a49a", lit, "#ffffff", glow, "#0a0806");
