import type { Scene } from "./schema.ts";
import { actor, cut, keys, part, prop, scene, sound } from "./underpaint.ts";

// The change: a house front comes down on somebody, and where they stood is the only thing that saved them.
const END = 8;
const wrong = Boolean((globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env.WRONG);
// VIEW=1 to 4 watches the same fall from somewhere else.
const view = Number((globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env.VIEW ?? 0);
const FROM = 2.3;
const FALL = 1.55;
// TRY=1 to 4 is another morning: another front, another hole in it, and another place that is not the right one.
const attempt = Number((globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env.TRY ?? 0);
type Hole = { x: number; from: number; to: number; wide: number; shape: "square" | "round" | "arch" | "diamond" };
type Try = { red: [number, number]; blue: [number, number]; wide: number; tall: number; peak: number; holes: Hole[]; eye: [number, number, number]; at: [number, number, number]; lens: number };
const TRIES: Try[] = [
  // Beside the door, and not in it.
  { red: [1.75, -1.5], blue: [4.9, -4.6], wide: 7, tall: 5.4, peak: 0, holes: [{ x: 0, from: 0.3, to: 2.75, wide: 1.5, shape: "arch" }, { x: -2.1, from: 3.4, to: 4.6, wide: 1, shape: "square" }, { x: 2.1, from: 3.4, to: 4.6, wide: 1, shape: "square" }], eye: [7.4, -11.4, 1.6], at: [0.5, -1.6, 2.2], lens: 27 },
  // Two windows, and exactly between them.
  { red: [0, -4.1], blue: [-5.2, -2.6], wide: 8, tall: 6.2, peak: 1.6, holes: [{ x: -1.5, from: 3.2, to: 5, wide: 1.4, shape: "square" }, { x: 1.5, from: 3.2, to: 5, wide: 1.4, shape: "square" }], eye: [0, -11.4, 0.45], at: [0, -2.5, 2.4], lens: 26 },
  // A round window, and one step too close.
  { red: [-0.6, -2.5], blue: [5.4, -3.2], wide: 6.4, tall: 6, peak: 2.6, holes: [{ x: -0.6, from: 3.6, to: 5.4, wide: 1.8, shape: "round" }], eye: [-9, -8.4, 3.2], at: [0.1, -1.8, 2.3], lens: 27 },
  // A barn with a small hatch at the very top, and nearly far enough.
  { red: [0.9, -5.7], blue: [-6, -6.4], wide: 9, tall: 6.4, peak: 2.4, holes: [{ x: 0, from: 6.0, to: 7.6, wide: 1.6, shape: "diamond" }, { x: -2.6, from: 0.3, to: 3, wide: 2, shape: "square" }], eye: [4.4, -14.6, 6.4], at: [0.2, -3.2, 1.9], lens: 27 },
];
const now = TRIES[attempt - 1];
const D = now ? -now.red[1] : 3.9;
const lean = (time: number) => {
  const u = Math.max(0, (time - FROM) / FALL);
  if (u < 1) return 90 * (0.06 * u + 0.94 * u ** 3.2);
  const s = time - FROM - FALL;
  return 90 - 2.6 * Math.abs(Math.sin(s * 13)) * Math.exp(-s * 7);
};
const hinge = prop("front", {
  at: [0, 0], size: [now ? now.wide : 9, 0.24, 0.3], facing: 180, colour: "#8e9698", material: "wood", look: "The tall wooden front of an old house",
  moves: keys(FROM - 0.05, END - 0.5, (time) => ({ tilt: [lean(time), 0] as [number, number] })),
});
const bit = (id: string, x: number, lift: number, w: number, h: number, more = {}) => part(hinge, id, { at: [x, 0], lift, size: [w, 0.24, h], colour: "#8e9698", material: "wood", ...more });
const HOLE: [number, number] = [2.85, 5.15];
const front = [
  bit("low-left", -2.65, 0.3, 3.7, HOLE[0] - 0.3), bit("low-right", 2.65, 0.3, 3.7, HOLE[0] - 0.3), bit("low-mid", 0, 2.3, 1.6, HOLE[0] - 2.3),
  bit("mid-left", -4.05, HOLE[0], 0.9, HOLE[1] - HOLE[0]), bit("mid-a", -1.55, HOLE[0], 1.7, HOLE[1] - HOLE[0]), bit("mid-b", 1.55, HOLE[0], 1.7, HOLE[1] - HOLE[0]), bit("mid-right", 4.05, HOLE[0], 0.9, HOLE[1] - HOLE[0]),
  bit("glass-left", -3.0, HOLE[0], 1.2, HOLE[1] - HOLE[0], { colour: "#23272c" }), bit("glass-right", 3.0, HOLE[0], 1.2, HOLE[1] - HOLE[0], { colour: "#23272c" }),
  bit("top", 0, HOLE[1], 9, 1.0), bit("gable", 0, HOLE[1] + 1, 5.6, 0.8), bit("peak", 0, HOLE[1] + 1.8, 2.6, 0.7),
  bit("sill", 0, HOLE[0] - 0.12, 1.7, 0.1, { size: [1.7, 0.42, 0.1], colour: "#c9cdc9" }),
];
const house = [
  prop("side-left", { at: [-4.4, 3.2], size: [0.2, 6, 6], colour: "#5a5f60", material: "wood" }), prop("side-right", { at: [4.4, 3.2], size: [0.2, 6, 6], colour: "#5a5f60", material: "wood" }),
  prop("back", { at: [0, 6.2], size: [9, 0.2, 6], colour: "#23272c" }), prop("upstairs", { at: [0, 4.6], lift: 2.7, size: [8.6, 3.2, 0.16], colour: "#6d5138", material: "wood" }),
  prop("stairs-a", { at: [2.4, 3.2], size: [1.4, 0.8, 0.9], colour: "#6d5138", material: "wood" }), prop("stairs-b", { at: [2.4, 4], size: [1.4, 0.8, 1.8], colour: "#6d5138", material: "wood" }),
  prop("bed", { at: [-2.2, 4.6], lift: 2.86, size: [1.6, 2, 0.6], colour: "#b7a68c" }),
];
// The front of a try is made of boards, and each board leaves out what the holes take.
const BOARD = 0.3;
const boards = !now ? [] : Array.from({ length: Math.ceil((now.tall + now.peak - 0.3) / BOARD) }, (_, i) => {
  const [low, mid] = [0.3 + i * BOARD, 0.3 + (i + 0.5) * BOARD];
  const half = now.wide / 2 * (mid > now.tall ? Math.max(0.1, 1 - (mid - now.tall) / Math.max(0.1, now.peak)) : 1);
  const gaps = now.holes.filter((h) => mid > h.from && mid < h.to).map((h) => {
    const u = (mid - h.from) / (h.to - h.from);
    const share = h.shape === "square" ? 1 : h.shape === "round" ? 2 * Math.sqrt(u * (1 - u)) : h.shape === "diamond" ? 1 - Math.abs(2 * u - 1) : u < 0.65 ? 1 : Math.sqrt(Math.max(0, 1 - ((u - 0.65) / 0.35) ** 2));
    return [h.x - (h.wide / 2) * share, h.x + (h.wide / 2) * share] as const;
  }).sort((a, b) => a[0] - b[0]);
  let from = -half;
  const ends = [...gaps.map(([a, b]) => { const one = [from, a] as const; from = b; return one; }), [from, half] as const];
  return ends.filter(([a, b]) => b - a > 0.05).map(([a, b], k) => bit(`board-${i}-${k}`, -(a + b) / 2, low, b - a, BOARD + 0.01, { size: [b - a, i % 2 ? 0.24 : 0.2, BOARD + 0.01] }));
}).flat();
const fence = [-7.2, -6.2, -5.2, 5.2, 6.2, 7.2].map((x, i) => prop(`fence-${i}`, { at: [x, -0.2], size: [0.12, 0.12, 1.1], colour: "#6b6862", material: "wood" }));
// MOVED=0 to 1 is her on the way from the wrong place to the right one.
const moved = Number((globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env.MOVED ?? 0);
const x = now ? now.red[0] : wrong ? 1.45 * (1 - moved) : 0;
const tape = (id: string, at: [number, number], colour: string) => [45, 135].map((f) => prop(`${id}-${f}`, { at, size: [0.5, 0.07, 0.007], facing: f, colour }));
const spot = prop("spot", {
  guide: [], at: [x, -D], size: [0.02, 0.02, 0.01],
  ...(wrong || now ? { moves: keys(FROM, END, (time) => {
    const room = D * Math.tan(((90 - lean(time)) * Math.PI) / 180);
    return { lift: lean(time) > 45 ? Math.min(0, room - 1.75) : 0 };
  }) } : {}),
});
const red = actor("red", { height: 1.7, at: [0, 0], facing: 180, on: "spot", look: "A widow in a black Victorian dress", wears: { cut: "robe", head: "long", top: "#1a171c", hair: "#2a1a14" } });
const blue = actor("blue", { height: 1.84, at: now ? now.blue : [5.6, -3.1], facing: 265, look: "A detective in a dark blue coat", wears: { cut: "coat", top: "#1d2f55", legs: "#17171b", hair: "#4a3a2c" } });
const lens = prop("asks", { guide: [], at: [0, -30], lift: 1.5, size: [0.05, 0.05, 0.05] });
red.look(lens).act("waits, bored, hands folded", 2.2);
blue.look(red).at(2.6).look(hinge).at(4.3).look(red);
if (!wrong) red.at(5.0).look(blue).at(6.4).look(lens);

const glow = [prop("hearth", { guide: [], at: [0.4, 5.6], lift: 0.6, size: [0.7, 0.3, 0.6], colour: "#ffb060", glow: { colour: "#ff9a44", reach: 2.6 } }), prop("lamp-up", { guide: [], at: [-1.2, 5], lift: 4.1, size: [0.2, 0.2, 0.3], colour: "#ffc27a", glow: { colour: "#ffae58", reach: 2.2 } }),
  prop("lantern", { guide: [], at: [-2.4, -5.0], size: [0.16, 0.16, 0.3], colour: "#ffc27a", glow: { colour: "#ffa650", reach: 1.2 } })];

const story: Scene = scene({
  id: wrong ? "the-wrong-mark" : "the-right-mark",
  look: "The front garden of a tall wooden house in a storm at night",
  light: { sky: "dusk", haze: 0.24, sun: [205, 24] },
  picture: [1920, 804],
  ground: { material: "earth", colour: "#3d3a34" },
  props: [...glow, hinge, ...(now ? boards : front), ...(now ? [] : house), ...fence, spot, lens, ...(now ? [] : tape("mark", [0, -D], "#d8302a"))],
  cast: [red, blue],
  shots: cut({
    id: "falls", of: red, until: END, size: "wide", lens: 32, operator: "locked",
    path: now ? [{ time: 0, eye: now.eye, at: now.at, lens: now.lens }, { time: 8, eye: now.eye, at: now.at, lens: now.lens }] : ([
      [ { time: 0, eye: [0, -14.6, 1.7], at: [0, 0, 2.45], lens: 30 }, { time: 4.6, eye: [0, -14.4, 1.7], at: [0, 0, 2.45], lens: 30 }, { time: 8, eye: [0, -11.4, 1.6], at: [0, 0, 1.5], lens: 34 } ],
      [{ time: 0, eye: [-9.5, -4.2, 1.4], at: [0, -2.6, 2.2], lens: 28 }, { time: 8, eye: [-8.4, -4.2, 1.4], at: [0, -2.6, 1.6], lens: 28 }],
      [{ time: 0, eye: [1.2, -9.5, 9.5], at: [0.4, -3, 0], lens: 34 }, { time: 8, eye: [1.2, -8.6, 9.0], at: [0.4, -3, 0], lens: 34 }],
      [{ time: 0, eye: [3.4, -8.2, 0.35], at: [0.9, -2, 2.6], lens: 24 }, { time: 8, eye: [3.2, -7.8, 0.35], at: [1.0, -2.6, 1.4], lens: 24 }],
      [{ time: 0, eye: [7.5, -9.5, 2.6], at: [0.6, -2.4, 1.8], lens: 40 }, { time: 8, eye: [6.8, -8.8, 2.4], at: [0.9, -3.0, 1.2], lens: 40 }],
    ] as { time: number; eye: [number, number, number]; at: [number, number, number]; lens: number }[][])[view]!,
  }),
  sounds: [sound("wind", { start: 0, level: "bed", like: ["wind"] })],
});
export default story;
