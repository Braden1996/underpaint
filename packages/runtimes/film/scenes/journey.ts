import type { Scene } from "./schema.ts";
import { actor, beast, cut, keys, part, prop, scene, soft, sound, way } from "./underpaint.ts";

// The opening: two people outrun three worlds in one shot. A space station becomes a hotel, and a werewolf chases them
// out of the hotel into a crypt.
const WOLF = 7.4;
const DIVE = 13.6;
const SHUT = 15.1;
const END = 16.4;
const FALL_BACK = 0.8;
// How far they have come. They run faster from the moment that the wolf is there.
const gone = (time: number) => {
  const s = Math.max(0, time - WOLF);
  return 6 * time + 1.8 * (s < FALL_BACK ? (s * s) / (2 * FALL_BACK) : s - FALL_BACK / 2);
};
const start = 1.1 + gone(DIVE);
const passes = (y: number) => {
  let [a, b] = [0, DIVE];
  for (let i = 0; i < 40; i += 1) {
    const middle = (a + b) / 2;
    if (start - gone(middle) > y) a = middle;
    else b = middle;
  }
  return a;
};
const HOTEL = 69;
const CRYPT = 40;
const BURST = 51;

// The station: ribs and panels, which the vacuum pulls out behind them.
const ribs = Array.from({ length: 14 }, (_, i) => HOTEL + 0.4 + i * 2.4);
const station = ribs.flatMap((y, i) => {
  const torn = passes(y) + 0.5;
  const fly = (side: number) => ({
    moves: keys(Math.max(0, torn - 0.1), Math.max(0.2, torn + 1.3), (time) => {
      const s = Math.max(0, time - torn);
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
const doorway = (id: string, y: number, side: number, top: number, colour: string) => [
  prop(`${id}-l`, { at: [-(side + 1), y], size: [2, 0.3, 3.6], colour }),
  prop(`${id}-r`, { at: [side + 1, y], size: [2, 0.3, 3.6], colour }),
  prop(`${id}-t`, { at: [0, y], lift: top, size: [side * 2, 0.3, 3.6 - top], colour }),
];

// The hotel: tall doors, a cornice, and chandeliers that fall just behind them. One door on the right does not hold.
const bays = Array.from({ length: 7 }, (_, i) => CRYPT + 3 + i * 4).filter((y) => y !== BURST);
const wall = (id: string, s: number, a: number, b: number) => prop(id, { at: [s * 2.2, (a + b) / 2], size: [0.1, b - a, 3.3], colour: "#6f7a5f" });
const middle = (HOTEL + CRYPT) / 2;
const hotel = [
  wall("hotel-wall-left", -1, CRYPT, HOTEL), wall("hotel-wall-near", 1, CRYPT, BURST - 0.65), wall("hotel-wall-far", 1, BURST + 0.65, HOTEL),
  ...[-1, 1].map((s) => prop(`cornice-${s}`, { at: [s * 2.05, middle], lift: 3.05, size: [0.22, HOTEL - CRYPT, 0.2], colour: "#b9ab84" })),
  prop("hotel-roof", { at: [0, middle], lift: 3.3, size: [4.5, HOTEL - CRYPT, 0.08], colour: "#c9c1a8" }),
  prop("carpet", { at: [0, middle], size: [1.9, HOTEL - CRYPT, 0.012], colour: "#7c2b2b", material: "cloth" }),
  ...bays.flatMap((y, i) => [-1, 1].map((s) => prop(`hotel-door-${s}-${i}`, { at: [s * 2.1, y], size: [0.12, 1.15, 2.4], colour: "#5b3a22" }))),
];
// The door comes off in pieces, and one of them crosses the corridor.
const splinters = [[0, 0.3, 1.2, 0.55], [0.05, -0.3, 1.2, 0.55], [1.2, 0.3, 1.2, 0.55], [1.25, -0.28, 1.1, 0.5]].map(([lift, y, tall, wide], i) =>
  prop(`splinter-${i}`, {
    at: [2.15, BURST + y!], lift: lift!, size: [0.1, wide!, tall!], colour: "#5b3a22", material: "wood", look: "A piece of a broken hotel door",
    moves: keys(WOLF - 0.15, WOLF + 1.4, (time) => {
      const s = Math.max(0, time - WOLF);
      const out = 1 - Math.exp(-s * (3.2 + i * 0.5));
      return { at: [2.15 - (2.6 + 0.45 * i) * out, BURST + y! - 1.5 * out * (i % 2 ? 1 : 0.4)] as [number, number], lift: Math.max(0.04, lift! + 1.6 * s - 4.9 * s * s), tilt: [out * (i % 2 ? 210 : -160), out * 80] as [number, number] };
    }),
  }));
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
const lamp = (id: string, x: number, y: number, lift: number, colour: string, reach: number) => prop(id, { guide: [], at: [x, y], lift, size: [0.12, 0.2, 0.3], colour: "#fff0d0", glow: { colour, reach } });
const sconces = [CRYPT + 1, CRYPT + 9, CRYPT + 17, CRYPT + 25].map((y, i) => lamp(`sconce-${i}`, i % 2 ? 1.98 : -1.98, y, 1.9, "#ffb566", 3.2));
const alarms = [HOTEL + 3, HOTEL + 13, HOTEL + 23].map((y, i) => lamp(`alarm-${i}`, i % 2 ? 1.75 : -1.75, y, 2.2, i % 2 ? "#ff5a3c" : "#bfe0ff", 3.4));
const lights = [HOTEL - 5, HOTEL - 11].map((y, i) => chandelier(`chandelier-${i}`, y));

// The crypt: thick round arches, stone coffins along both sides, and candles.
const STONE = { material: "stone", colour: "#6d6a63" } as const;
const arches = Array.from({ length: 13 }, (_, i) => 2.4 + i * 3);
const crypt = [
  ...arches.flatMap((y, i) => [
    prop(`arch-l-${i}`, { at: [-2.15, y], size: [0.5, 0.55, 2.2], ...STONE }), prop(`arch-r-${i}`, { at: [2.15, y], size: [0.5, 0.55, 2.2], ...STONE }),
    ...[-1, 1].map((s) => prop(`arch-s-${s}-${i}`, { at: [s * 1.62, y], lift: 2.05, size: [1.0, 0.5, 0.42], tilt: [0, s * 38], ...STONE })),
    prop(`arch-t-${i}`, { at: [0, y], lift: 2.62, size: [2.7, 0.55, 0.4], ...STONE }),
  ]),
  ...arches.slice(1).flatMap((y, i) => [-1, 1].map((s) => prop(`coffin-${s}-${i}`, { at: [s * 2.1, y - 1.5], size: [0.75, 1.9, 0.72], material: "stone", colour: "#85827a", look: "A stone coffin with a carved lid" }))),
  ...arches.filter((_, i) => i % 2 === 1).map((y, i) => prop(`candle-${i}`, { guide: [], at: [i % 2 ? 1.95 : -1.95, y - 1.1], lift: 0.72, size: [0.09, 0.09, 0.2], shape: "cylinder", colour: "#ffd9a0", glow: { colour: "#ff9f4a", reach: 2.4 } })),
  ...[-1, 1].map((s) => prop(`crypt-wall-${s}`, { at: [s * 2.55, CRYPT / 2 - 3.8], size: [0.12, CRYPT + 7.2, 3], material: "stone", colour: "#55534d" })),
  prop("crypt-roof", { at: [0, CRYPT / 2 - 3.8], lift: 3.02, size: [5.2, CRYPT + 7.2, 0.1], material: "stone", colour: "#4b4944" }),
];
// A slab of stone comes down at the end of it.
const slab = [
  prop("slab-l", { at: [-2, 0.3], size: [1.0, 0.5, 3], ...STONE }), prop("slab-r", { at: [2, 0.3], size: [1.0, 0.5, 3], ...STONE }),
  prop("slab", {
    at: [0, 0.3], lift: 2.1, size: [2.96, 0.34, 2.7], material: "stone", colour: "#9a958a", look: "A slab of stone that closes the way",
    moves: keys(12.6, SHUT + 0.1, (time) => ({ lift: 2.1 * (1 - Math.min(1, Math.max(0, (time - 12.7) / (SHUT - 12.7))) ** 2.1) })),
  }),
];

// Each of them runs on a belt that nobody sees, so that the way is as fast as the story needs.
// In the crypt both hit a wall once, and push off it.
const knock = (time: number, when: number, far: number) => far * soft(time, when - 0.4, when) * (1 - soft(time, when + 0.12, when + 0.9));
const RUN = 3.4;
const blueBelt = prop("blue-belt", {
  guide: [], at: [0, start - 2.2], size: [0.02, 0.02, 0.01],
  moves: keys(0, END, (time) => {
    const t = Math.min(time, DIVE + 0.2);
    return { at: [knock(time, 11.3, -0.38), start - 2.2 - gone(t) + RUN * t - (time > t ? 0.9 * (1 - Math.exp(-(time - t) * 4)) : 0)] as [number, number], lift: 0 };
  }),
});
const redBelt = prop("red-belt", {
  guide: [], at: [0, start], size: [0.02, 0.02, 0.01],
  moves: keys(0, END, (time) => {
    const t = Math.min(time, DIVE);
    const s = Math.max(0, time - DIVE);
    return { at: [knock(time, 9.7, 0.98) - 0.3 * soft(time, 12.4, 13.3), start - gone(t) + RUN * t - 4.0 * (1 - Math.exp(-s * 2.3))] as [number, number], lift: s > 0 && s < 0.4 ? 0.3 * Math.sin((s / 0.4) * Math.PI) : 0 };
  }),
});

// The wolf comes through the door, meets the other wall, and then it gains on them.
const redAt = (time: number) => start - gone(Math.min(time, DIVE));
const wolf = beast("wolf", {
  way: (time) => {
    const s = Math.max(0, time - WOLF);
    const cross = 1 - Math.exp(-s * 3.4);
    const behind = 4.6 - 1.2 * soft(time, 9, 13.2) + 0.25 * Math.sin(time * 5);
    const y = Math.max(1.75, BURST + (redAt(time) + behind - BURST) * soft(s, 0.1, 0.95));
    return { at: [3.4 - 4.3 * cross + 0.9 * soft(s, 0.7, 1.6) + 0.25 * Math.sin(s * 3) * soft(s, 1.2, 2), y], facing: 270 - 90 * soft(s, 0.12, 0.75), lift: 0.35 * Math.sin(Math.min(1, s / 0.5) * Math.PI) };
  },
  from: WOLF - 0.2, to: END, tall: 1.9, steps: 3.4, neck: 0.04, muzzle: 1.35, colour: "#3a3836", mane: "#1d1c1b", look: "A huge werewolf, all muscle and wet black fur, running on four legs with its jaws open",
});
const red = actor("red", { height: 1.72, at: [0.35, 0], facing: 180, on: "red-belt", look: "An engineer in a worn white pressure suit, helmet off", wears: { top: "#d8d2c4", legs: "#c9c2b3", hair: "#7a3b1e" } });
const blue = actor("blue", { height: 1.84, at: [-0.95, 0], facing: 180, on: "blue-belt", look: "An officer in a dark blue flight suit", wears: { top: "#1c3a74", legs: "#1b2c52", hair: "#14100e" } });
red.at(0).go("run", [0.35, -RUN * (DIVE - 0.15)]).how("runs flat out, looks back at the wolf, hits a stone pillar with one shoulder, runs faster, then slides under the falling slab");
red.at(DIVE - 0.15).pose("lie", 3.0);
blue.at(0).go("run", [-0.95, -RUN * (DIVE + 0.2)]).how("runs flat out, half a length ahead, bounces off a coffin with both hands and does not stop");
blue.at(DIVE + 0.95).look(red);

const story: Scene = scene({
  id: "the-journey",
  look: "One unbroken run: a space station, then a grand hotel, then a crypt with a werewolf behind them",
  light: { sky: "night", haze: 0.3 },
  picture: [1920, 804],
  ground: { material: "metal", colour: "#3b4046" },
  props: [...station, ...doorway("to-hotel", HOTEL, 1.5, 2.6, "#8a8f96"), ...hotel, ...splinters, ...lights, ...sconces, ...alarms, ...doorway("to-crypt", CRYPT, 1.45, 2.5, "#6d6a63"), ...crypt, ...slab, ...wolf.props, blueBelt, redBelt],
  cast: [red, blue],
  shots: cut({
    id: "outruns", of: red, until: END, size: "full", lens: 24,
    path: way(0, END, (time) => {
      const y = Math.max(-4.8 + 0.7 * soft(time, SHUT, END), start - 7.3 - gone(time) + 0.5 * soft(time, 0, 2.2));
      const scared = soft(time, WOLF, WOLF + 0.5);
      const hit = Math.exp(-Math.max(0, time - WOLF) * 5) * (time > WOLF ? 1 : 0) + Math.exp(-Math.max(0, time - SHUT) * 6) * (time > SHUT ? 1 : 0);
      const shake = (0.03 + 0.03 * scared) * (1 - soft(time, 13.8, 14.6)) + 0.09 * hit;
      const x = -0.2 + 0.4 * Math.sin(time * 0.9) + shake * Math.sin(time * 23);
      const low = 1.2 - 0.25 * scared - 0.5 * soft(time, 12.8, 13.9);
      return { eye: [x, y, low + shake * Math.sin(time * 31)], at: [0.05, y + 4, 1.2 - 0.1 * scared - 0.5 * soft(time, 13.2, 14.2)], lens: 24 + 6 * soft(time, 14.2, END), roll: (2 + 2 * scared) * Math.sin(time * 1.9) * (1 - soft(time, 13.6, 14.6)) } as never;
    }),
  }),
  sounds: [sound("the hull tears", { start: 0, level: "bed", like: ["rumble"] })],
});
export default story;
