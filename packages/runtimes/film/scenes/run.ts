import type { Scene } from "./schema.ts";
import { actor, cut, keys, part, prop, scene, soft, sound, way } from "./underpaint.ts";

// The change: two people outrun a corridor that is coming apart, and one of them only just.
const END = 8;
const SHUT = 5.6;
const ribs = Array.from({ length: 17 }, (_, i) => i * 2.4 + 0.6);
const lost = (y: number) => Math.max(0.05, (31.2 - y) / 6 + 0.35);

const bays = ribs.flatMap((y, i) => {
  const gone = lost(y);
  const flies = gone < SHUT + 0.6 && y > 3.2;
  const fly = (side: number, up: number) =>
    flies
      ? {
          moves: keys(Math.max(0, gone - 0.1), Math.min(END, gone + 1.3), (time) => {
            const s = Math.max(0, time - gone);
            return { at: [side * (Math.abs(side) < 1 ? 0 : 2.05 + s * 1.2 + s * s * 3.4), y + s * s * 6] as [number, number], lift: up + (up > 0 ? s * s * 9 : s * s * 2.2), tilt: [s * 170 * (i % 2 ? 1 : -1), side * s * 120] as [number, number] };
          }),
        }
      : {};
  return [
    prop(`rib-l-${i}`, { at: [-1.88, y], size: [0.2, 0.22, 2.7], colour: "#7d8790", material: "metal" }),
    prop(`rib-r-${i}`, { at: [1.88, y], size: [0.2, 0.22, 2.7], colour: "#7d8790", material: "metal" }),
    prop(`rib-t-${i}`, { at: [0, y], lift: 2.62, size: [3.9, 0.22, 0.2], colour: "#7d8790", material: "metal" }),
    prop(`wall-l-${i}`, { at: [-2.05, y + 1.2], size: [0.08, 2.1, 2.5], colour: "#4d565e", material: "metal", ...fly(-1, 0) }),
    prop(`wall-r-${i}`, { at: [2.05, y + 1.2], size: [0.08, 2.1, 2.5], colour: "#4d565e", material: "metal", ...fly(1, 0) }),
    prop(`roof-${i}`, { at: [0, y + 1.2], lift: 2.8, size: [3.9, 2.1, 0.08], colour: "#454d55", material: "metal", ...drop(y, i) }),
  ];
});
function drop(y: number, i: number) {
  const gone = lost(y);
  if (gone > SHUT - 0.3 || y < 3.2) return {};
  const side = [-0.5, 0.7, 0.1, -0.8][i % 4] ?? 0;
  const down = Math.sqrt((2 * 2.5) / 9.8);
  return { moves: keys(gone - 0.1, Math.min(END, gone + 1.4), (time) => {
    const s = Math.max(0, time - gone);
    const lift = s < down ? 2.8 - 4.9 * s * s : 0.3 + (0.25 + 0.3 * (i % 3)) * Math.abs(Math.sin((s - down) * 7)) * Math.exp(-(s - down) * 4);
    const k = Math.min(1, s / down);
    return { at: [side * k, y + 1.2 - 1.6 * k] as [number, number], lift, tilt: [(-55 - 20 * (i % 3)) * k, side * 40 * k] as [number, number] };
  }) };
}
const near = [-2, -4.4, -6.8].flatMap((y, i) => [
  prop(`safe-l-${i}`, { at: [-2.05, y + 1.2], size: [0.08, 2.4, 2.7], colour: "#4d565e", material: "metal" }),
  prop(`safe-r-${i}`, { at: [2.05, y + 1.2], size: [0.08, 2.4, 2.7], colour: "#4d565e", material: "metal" }),
  prop(`safe-t-${i}`, { at: [0, y + 1.2], lift: 2.7, size: [4.1, 2.4, 0.08], colour: "#454d55", material: "metal" }),
]);
const door = (side: number) =>
  prop(side < 0 ? "hatch-left" : "hatch-right", {
    at: [side * 2.9, 0.3],
    size: [1.95, 0.24, 2.75],
    colour: "#c98a1e",
    material: "metal",
    look: "A thick sliding pressure door",
    moves: keys(3.4, SHUT + 0.1, (time) => ({ at: [side * (2.9 - 1.93 * Math.min(1, Math.max(0, (time - 3.5) / (SHUT - 3.5)) ** 1.25)), 0.3] as [number, number] })),
  });

// Each of them runs on a belt that nobody sees, so that the way is as fast as the story needs.
const belt = (id: string, y0: number, stop: number) =>
  prop(id, {
    guide: [], at: [0, y0], size: [0.02, 0.02, 0.01],
    moves: keys(0, END, (time) => ({ at: [0, y0 - 6 * Math.min(time, stop) + (time > stop ? -0.9 * (1 - Math.exp(-(time - stop) * 4)) : 0)] as [number, number], lift: time < stop ? 0.07 * Math.abs(Math.sin(time * 9.4)) : 0 })),
  });
const blueBelt = belt("blue-belt", 27.4, 4.95);
const redDive = 4.75;
const redBelt = prop("red-belt", {
  guide: [], at: [0, 29.6], size: [0.02, 0.02, 0.01],
  moves: keys(0, END, (time) => {
    const s = Math.max(0, time - redDive);
    const hop = s > 0 && s < 0.5 ? 0.55 * Math.sin((s / 0.5) * Math.PI) : 0;
    return { at: [0, 29.6 - 6 * Math.min(time, redDive) - 3.7 * (1 - Math.exp(-s * 1.9))] as [number, number], lift: s > 0 ? hop : 0.07 * Math.abs(Math.sin(time * 9.4 + 1)) };
  }),
});
const red = actor("red", { height: 1.72, at: [0.35, 0], facing: 180, on: "red-belt", look: "An engineer in a worn white pressure suit, helmet off", wears: { top: "#d8d2c4", legs: "#c9c2b3", hair: "#7a3b1e" } });
const blue = actor("blue", { height: 1.84, at: [-0.95, 0], facing: 180, on: "blue-belt", look: "An officer in a dark blue flight suit", wears: { top: "#1c3a74", legs: "#1b2c52", hair: "#14100e" } });
red.act("runs flat out, arms pumping, glances back once and wishes they had not", 3);
red.at(redDive - 0.15).pose("lie", 3.0);
blue.act("runs flat out, half a length ahead, yells back over a shoulder", 3);
blue.at(5.7).look(red);

// Lamps for the people who watch the plan. The guide leaves them out.
const strips = ribs.flatMap((y, i) => [
  prop(`strip-l-${i}`, { guide: [], at: [-1.74, y], lift: 0.25, size: [0.03, 0.06, 2.1], colour: "#cfe6ff", glow: { colour: "#9cc4ff", reach: i % 3 === 0 ? 0.75 : 0 } }),
  prop(`strip-r-${i}`, { guide: [], at: [1.74, y], lift: 0.25, size: [0.03, 0.06, 2.1], colour: i % 2 ? "#cfe6ff" : "#ff5a3a", glow: { colour: i % 2 ? "#9cc4ff" : "#ff3b1e", reach: i % 2 === 0 && i % 4 === 0 ? 0.9 : 0 } }),
]);
const fire = [0, 1, 2].map((i) => prop(`fire-${i}`, { guide: [], at: [i - 1, 34], lift: 1.2, size: [0.5, 0.3, 0.5], shape: "ball", colour: "#ff7a2a", glow: { colour: "#ff6a22", reach: 3.4 },
  moves: keys(0, END, (time) => ({ at: [(i - 1) * 1.3, Math.max(2.4 + i, 35 - 5.4 * time + i * 1.7)] as [number, number], lift: 1.2 + 0.5 * Math.sin(time * 9 + i), shine: 0.75 + 0.25 * Math.sin(time * 21 + i * 2) })) }));
const pipes = [-1, 1].flatMap((s) => [0.5, 2.35].map((z, i) => prop(`pipe-${s}-${i}`, { guide: [], at: [s * 1.93, 17], lift: z, size: [0.09, 46, 0.09], material: "metal", colour: i ? "#a85a2a" : "#6f7a84" })));

const story: Scene = scene({
  id: "the-run",
  look: "The spine of an old working spaceship, coming apart",
  light: { sky: "night", haze: 0.3 },
  picture: [1920, 804],
  ground: { material: "metal", colour: "#3b4046" },
  props: [...strips, ...fire, ...pipes, ...bays, ...near, door(-1), door(1), blueBelt, redBelt],
  cast: [red, blue],
  shots: cut({
    id: "outruns", of: red, until: END, size: "full", lens: 24,
    path: way(0, END, (time) => {
      const y = Math.max(-4.6 + 0.9 * soft(time, 6, 8), 22.6 - 6 * time + 0.5 * soft(time, 0, 2.2));
      const shake = 0.035 * (1 - soft(time, 5.5, 6.4));
      const x = 0.25 + 0.4 * Math.sin(time * 0.9) + shake * Math.sin(time * 23);
      const low = 1.15 - 0.72 * soft(time, 4.4, 5.8);
      return { eye: [x, y, low + shake * Math.sin(time * 31)], at: [-0.1, y + 4, 1.15 - 0.62 * soft(time, 4.9, 6.1)], lens: 24 + 8 * soft(time, 5.8, 7.8), roll: 2.2 * Math.sin(time * 1.7) * (1 - soft(time, 5.4, 6.2)) } as never;
    }),
  }),
  sounds: [sound("the hull tears", { start: 0, level: "bed", like: ["rumble"] })],
});
export default story;
