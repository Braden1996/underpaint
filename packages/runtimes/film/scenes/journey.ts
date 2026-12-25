import type { Scene } from "./schema.ts";
import { actor, cut, keys, part, prop, scene, soft, sound, way } from "./underpaint.ts";

// The opening: two people outrun three worlds in one shot. A space station becomes a hotel, and the hotel a submarine.
const DIVE = 12.3;
const SHUT = 13.6;
const END = 15;
const PACE = 6;
const start = 1.1 + PACE * DIVE;
const passes = (y: number) => (start - y) / PACE;
const HOTEL = 50;
const SUB = 26;

// The station: ribs and panels, which the vacuum pulls out behind them.
const ribs = Array.from({ length: 13 }, (_, i) => HOTEL + 0.4 + i * 2.4);
const station = ribs.flatMap((y, i) => {
  const gone = passes(y) + 0.5;
  const fly = (side: number) => ({
    moves: keys(Math.max(0, gone - 0.1), Math.max(0.2, gone + 1.3), (time) => {
      const s = Math.max(0, time - gone);
      return { at: [side * (2.05 + s * 1.2 + s * s * 3.4), y + 1.2 + s * s * 6] as [number, number], lift: s * s * 2.2, tilt: [s * 170 * (i % 2 ? 1 : -1), side * s * 120] as [number, number] };
    }),
  });
  const metal = { material: "metal", colour: "#4d565e" } as const;
  const rib = { material: "metal", colour: "#7d8790" } as const;
  return [
    prop(`rib-l-${i}`, { at: [-1.88, y], size: [0.2, 0.22, 2.7], ...rib }),
    prop(`rib-r-${i}`, { at: [1.88, y], size: [0.2, 0.22, 2.7], ...rib }),
    prop(`rib-t-${i}`, { at: [0, y], lift: 2.62, size: [3.9, 0.22, 0.2], ...rib }),
    prop(`wall-l-${i}`, { at: [-2.05, y + 1.2], size: [0.08, 2.1, 2.5], ...metal, ...fly(-1) }),
    prop(`wall-r-${i}`, { at: [2.05, y + 1.2], size: [0.08, 2.1, 2.5], ...metal, ...fly(1) }),
    prop(`roof-${i}`, { at: [0, y + 1.2], lift: 2.8, size: [3.9, 2.1, 0.08], colour: "#454d55", material: "metal" }),
  ];
});

// A doorway stands between one world and the next.
const doorway = (id: string, y: number, side: number, top: number) => [
  prop(`${id}-l`, { at: [-(side + 1), y], size: [2, 0.3, 3.4], colour: "#8a8f96" }),
  prop(`${id}-r`, { at: [side + 1, y], size: [2, 0.3, 3.4], colour: "#8a8f96" }),
  prop(`${id}-t`, { at: [0, y], lift: top, size: [side * 2, 0.3, 3.4 - top], colour: "#8a8f96" }),
];

// The hotel: tall doors, a cornice, and chandeliers that fall just behind them.
const bays = Array.from({ length: 6 }, (_, i) => SUB + 2.2 + i * 4);
const hotel = [
  ...[-1, 1].map((s) => prop(`hotel-wall-${s}`, { at: [s * 2.2, (HOTEL + SUB) / 2], size: [0.1, HOTEL - SUB, 3.3], colour: "#6f7a5f" })),
  ...[-1, 1].map((s) => prop(`cornice-${s}`, { at: [s * 2.05, (HOTEL + SUB) / 2], lift: 3.05, size: [0.22, HOTEL - SUB, 0.2], colour: "#b9ab84" })),
  prop("hotel-roof", { at: [0, (HOTEL + SUB) / 2], lift: 3.3, size: [4.5, HOTEL - SUB, 0.08], colour: "#c9c1a8" }),
  ...bays.flatMap((y, i) => [-1, 1].map((s) => prop(`hotel-door-${s}-${i}`, { at: [s * 2.1, y], size: [0.12, 1.15, 2.4], colour: "#5b3a22" }))),
];
const chandelier = (id: string, y: number) => {
  const falls = passes(y) + 0.12;
  const rest = Math.sqrt((2 * 1.95) / 9.8);
  return prop(id, {
    at: [0.05, y], lift: 2.2, size: [1.25, 1.25, 0.75], shape: "ball", colour: "#d9c48a", look: "A crystal chandelier",
    moves: keys(Math.max(0, falls - 0.1), falls + 1.2, (time) => {
      const s = Math.max(0, time - falls);
      return { at: [0.05, y] as [number, number], lift: s < rest ? 2.2 - 4.9 * s * s : 0.25, tilt: [Math.min(1, s / rest) * 24, 0] as [number, number] };
    }),
  });
};
const lights = [HOTEL - 6, HOTEL - 13, HOTEL - 20].map((y, i) => chandelier(`chandelier-${i}`, y));

// The submarine: round frames, pipes, and the sea coming in behind.
const frames = Array.from({ length: 11 }, (_, i) => 1.6 + i * 2.4);
const submarine = [
  ...frames.flatMap((y, i) => [
    prop(`frame-l-${i}`, { at: [-1.78, y], size: [0.26, 0.2, 2.5], colour: "#4f6068", material: "metal" }),
    prop(`frame-r-${i}`, { at: [1.78, y], size: [0.26, 0.2, 2.5], colour: "#4f6068", material: "metal" }),
    prop(`frame-t-${i}`, { at: [0, y], lift: 2.35, size: [3.6, 0.2, 0.26], colour: "#4f6068", material: "metal" }),
  ]),
  ...[-1, 1].map((s) => prop(`hull-${s}`, { at: [s * 1.95, SUB / 2 + 0.2], size: [0.08, SUB - 0.4, 2.6], colour: "#33434a", material: "metal" })),
  prop("hull-top", { at: [0, SUB / 2 + 0.2], lift: 2.62, size: [4, SUB - 0.4, 0.08], colour: "#33434a", material: "metal" }),
];
const sea = prop("sea", {
  at: [0, SUB - 0.6], size: [3.4, 3, 0.1], colour: "#8fb4c0", look: "A wall of black sea water",
  moves: keys(passes(SUB) + 0.4, END, (time) => {
    const s = Math.max(0, time - passes(SUB) - 0.4);
    return { at: [0, Math.max(2.1, SUB - 0.6 - 5.6 * s)] as [number, number], lift: Math.min(1.1, s * 1.6) + 0.12 * Math.sin(time * 11) };
  }),
});
const near = [-2, -4.4, -6.8].flatMap((y, i) => [
  prop(`safe-l-${i}`, { at: [-2.05, y + 1.2], size: [0.08, 2.4, 2.7], colour: "#33434a", material: "metal" }),
  prop(`safe-r-${i}`, { at: [2.05, y + 1.2], size: [0.08, 2.4, 2.7], colour: "#33434a", material: "metal" }),
  prop(`safe-t-${i}`, { at: [0, y + 1.2], lift: 2.7, size: [4.1, 2.4, 0.08], colour: "#33434a", material: "metal" }),
]);
const door = (side: number) =>
  prop(side < 0 ? "hatch-left" : "hatch-right", {
    at: [side * 2.9, 0.3],
    size: [1.95, 0.24, 2.75],
    colour: "#c98a1e",
    material: "metal",
    look: "A thick sliding pressure door",
    moves: keys(11, SHUT + 0.1, (time) => ({ at: [side * (2.9 - 1.93 * Math.min(1, Math.max(0, (time - 11.1) / (SHUT - 11.1)) ** 1.25)), 0.3] as [number, number] })),
  });

// Each of them runs on a belt that nobody sees, so that the way is as fast as the story needs.
const belt = (id: string, y0: number, stop: number) =>
  prop(id, {
    guide: [], at: [0, y0], size: [0.02, 0.02, 0.01],
    moves: keys(0, END, (time) => ({ at: [0, y0 - 2.6 * Math.min(time, stop) + (time > stop ? -0.9 * (1 - Math.exp(-(time - stop) * 4)) : 0)] as [number, number], lift: 0 })),
  });
const blueBelt = belt("blue-belt", start - 2.2, DIVE + 0.2);
const redDive = DIVE;
const redBelt = prop("red-belt", {
  guide: [], at: [0, start], size: [0.02, 0.02, 0.01],
  moves: keys(0, END, (time) => {
    const s = Math.max(0, time - redDive);
    const hop = s > 0 && s < 0.5 ? 0.55 * Math.sin((s / 0.5) * Math.PI) : 0;
    return { at: [0, start - 2.6 * Math.min(time, redDive) - 3.7 * (1 - Math.exp(-s * 1.9))] as [number, number], lift: s > 0 ? hop : 0 };
  }),
});
const red = actor("red", { height: 1.72, at: [0.35, 0], facing: 180, on: "red-belt", look: "An engineer in a worn white pressure suit, helmet off", wears: { top: "#d8d2c4", legs: "#c9c2b3", hair: "#7a3b1e" } });
const blue = actor("blue", { height: 1.84, at: [-0.95, 0], facing: 180, on: "blue-belt", look: "An officer in a dark blue flight suit", wears: { top: "#1c3a74", legs: "#1b2c52", hair: "#14100e" } });
red.at(0).go("run", [0.35, -3.4 * (redDive - 0.15)]).how("runs flat out, arms pumping, glances back once, then slides feet first under the closing door");
red.at(redDive - 0.15).pose("lie", 3.0);
blue.at(0).go("run", [-0.95, -3.4 * (DIVE + 0.2)]).how("runs flat out, half a length ahead, yells back over a shoulder");
blue.at(DIVE + 0.95).look(red);

const story: Scene = scene({
  id: "the-journey",
  look: "One unbroken run: a space station, then a grand hotel, then a submarine",
  light: { sky: "night", haze: 0.3 },
  picture: [1920, 804],
  ground: { material: "metal", colour: "#3b4046" },
  props: [...station, ...doorway("to-hotel", HOTEL, 1.5, 2.6), ...hotel, ...lights, ...doorway("to-sub", SUB, 1.25, 2.3), ...submarine, sea, ...near, door(-1), door(1), blueBelt, redBelt],
  cast: [red, blue],
  shots: cut({
    id: "outruns", of: red, until: END, size: "full", lens: 24,
    path: way(0, END, (time) => {
      const y = Math.max(-4.6 + 0.9 * soft(time, 13.5, 15), start - 7 - PACE * time + 0.5 * soft(time, 0, 2.2));
      const shake = 0.035 * (1 - soft(time, 13, 14));
      const x = 0.25 + 0.4 * Math.sin(time * 0.9) + shake * Math.sin(time * 23);
      const low = 1.15 - 0.72 * soft(time, 11.9, 13.3);
      return { eye: [x, y, low + shake * Math.sin(time * 31)], at: [-0.1, y + 4, 1.15 - 0.62 * soft(time, 12.4, 13.6)], lens: 24 + 8 * soft(time, 13.3, 15), roll: 2.2 * Math.sin(time * 1.7) * (1 - soft(time, 12.9, 13.7)) } as never;
    }),
  }),
  sounds: [sound("the hull tears", { start: 0, level: "bed", like: ["rumble"] })],
});
export default story;
