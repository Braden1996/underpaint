import type { Scene } from "./schema.ts";
import { actor, beast, cut, keys, part, prop, scene, soft, sound, way } from "./underpaint.ts";

// The change: somebody who was chasing a train is on it, face to face with who they were after.
const END = 8;
const V = 11;
// FAIL=1 draws the first try, in which the water tower stands where the horse goes.
const fail = Boolean((globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env.FAIL);
const TOWER = 38.6;
const HIT = 3.38;
// PLAN=1 is the plan before anybody checked it: the tower is in the way, and nobody stops for it.
const env = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env ?? {};
// MOVED=0 to 1 is the tower on its way from one place to the other.
const BESIDE = env.MOVED ? -2.55 - 4.95 * Number(env.MOVED) : fail || env.PLAN ? -2.55 : -7.5;
const train = prop("deck", {
  at: [0, 0], lift: 0.95, size: [11, 2.7, 0.3], material: "wood", look: "An open flat car, bare boards", colour: "#8a6a4a",
  moves: keys(0, END, (time) => ({ at: [V * time, 0] as [number, number], lift: 0.95 + 0.012 * Math.sin(time * 17) })),
});
const bit = (id: string, at: [number, number], lift: number, size: [number, number, number], more = {}) => part(train, id, { at, lift, size, colour: "#7a5a3c", material: "wood", ...more });
const car = (id: string, x: number, long: number, tall: number) => [
  bit(`${id}-box`, [x, 0], 0, [long, 2.6, tall], { colour: "#7e2f20", material: "wood" }),
  bit(`${id}-roof`, [x, 0], tall, [long + 0.3, 2.9, 0.12], { colour: "#33292a", material: "metal" }),
  ...[-0.42, -0.14, 0.14, 0.42].map((u, i) => bit(`${id}-post-${i}`, [x + u * long, -1.33], 0, [0.14, 0.08, tall], { guide: [], colour: "#5a1f16" })),
  bit(`${id}-door`, [x, -1.34], 0.15, [2.2, 0.07, tall - 0.4], { guide: [], colour: "#5e2418" }), bit(`${id}-bar`, [x, -1.38], tall - 0.3, [4.6, 0.06, 0.09], { guide: [], colour: "#1f1b1b", material: "metal" }),
  ...[-0.42, -0.3, 0.3, 0.42].map((u, i) => bit(`${id}-wheel-${i}`, [x + u * long, -1.02], -0.85, [0.82, 0.12, 0.82], { guide: [], shape: "ball", colour: "#3a3436", material: "metal" })),
  bit(`${id}-lamp`, [x + long * 0.47, -1.4], 1.6, [0.16, 0.16, 0.24], { guide: [], shape: "cylinder", colour: "#ffb35c", glow: { colour: "#ff9a3c", reach: 0.8 } }),
  ...[-0.36, 0.36].map((u, i) => bit(`${id}-bogie-${i}`, [x + u * long, 0], -0.85, [1.9, 2.0, 0.85], { colour: "#2a2324" })),
];
const cars = [...car("front", 12.2, 12, 2.5), ...car("back", -11.7, 11.4, 2.5), ...car("last", -24.2, 12, 2.5), ...car("lead", 25.2, 12, 2.5),
  ...[-0.33, 0.33].map((u, i) => bit(`deck-bogie-${i}`, [u * 11, 0], -0.85, [1.9, 2.0, 0.85], { colour: "#2a2324" })),
  bit("crate-a", [-3.9, 0.55], 0.3, [1.1, 1.1, 1.0]), bit("crate-b", [-4.2, -0.6], 0.3, [0.9, 0.9, 0.7])];
const poles = Array.from({ length: 13 }, (_, i) => [
  prop(`pole-${i}`, { at: [i * 13 - 14, 4.8], size: [0.2, 0.2, 6.5], shape: "cylinder", colour: "#3c2a1e", material: "wood" }),
  prop(`arm-${i}`, { at: [i * 13 - 14, 4.8], lift: 5.7, size: [0.12, 1.6, 0.12], colour: "#3c2a1e", material: "wood" }),
]).flat();
const rails = [-0.75, 0.75].map((y, i) => prop(`rail-${i}`, { at: [60, y], size: [230, 0.09, 0.1], material: "metal", colour: "#d0d0cd" }));
const rocks = Array.from({ length: 16 }, (_, i) => prop(`rock-${i}`, { at: [i * 9 - 18, 15 + ((i * 7) % 5) * 5], size: [3 + (i % 3) * 2.5, 4, 1.5 + ((i * 5) % 4) * 1.8], facing: i * 37, colour: "#8c3f26", material: "stone" }));
// The hill takes the whole picture at the end.
const hill = [prop("hill", { at: [104.6, -9.6], size: [30, 14.6, 16], colour: "#5a2a1c", material: "stone", look: "A red rock cliff with a tunnel cut through it" }), prop("hill-far", { at: [104.6, 12], size: [30, 19, 16], colour: "#5a2a1c", material: "stone" }), prop("hill-top", { at: [104.6, 0], lift: 5.6, size: [30, 6, 10], colour: "#5a2a1c", material: "stone" })];

const LEAP = 3.75;
const LAND = 4.55;
const gain = (time: number) => -7.5 + 6.8 * soft(time, 0, 3.2);
const horse = beast("horse", {
  way: (time) => ({ at: [V * time + gain(Math.min(time, LEAP)) - 9 * soft(time, LEAP + 0.3, 8), -2.75 - 1.1 * soft(time, LEAP, 6)], facing: 90 + 8 * soft(time, LEAP, 6) }),
  from: 0, to: END, tall: 1.6, steps: 2.5, muzzle: 0.65, colour: "#6b3a22", mane: "#1d1412", look: "A sweating bay horse at full gallop",
});
const seat = prop("seat", {
  guide: [], at: [-7.5, -2.75], size: [0.02, 0.02, 0.01],
  moves: keys(0, END, (time) => {
    if (fail && time >= HIT) {
      const s = time - HIT;
      const drop = Math.max(0, s - 0.75);
      return { at: [V * HIT + gain(HIT), -2.75] as [number, number], lift: Math.max(0.02, 1.62 - 4.9 * drop * drop), tilt: [0, -4 * Math.exp(-s * 6) * Math.cos(s * 40)] as [number, number] };
    }
    const u = Math.min(1, Math.max(0, (time - LEAP) / (LAND - LEAP)));
    const slide = 0.9 * (1 - Math.exp(-Math.max(0, time - LAND) * 5));
    const bob = u === 0 ? (time < 2 ? 0.11 : 0.05) * Math.abs(Math.sin(time * 7.8)) : 0;
    return { at: [V * time + gain(Math.min(time, LEAP)) + 0.9 * u + slide, -2.75 + 2.35 * u] as [number, number], lift: 1.52 + bob + 0.05 * soft(time, 1.8, 2.2) * (1 - soft(time, 2.8, 3.3)) + (1.25 - 1.52) * u + 0.8 * 4 * u * (1 - u) };
  }),
});
const BLUE = 4.6;
const roof = prop("roof-spot", {
  guide: [], at: [13, 0], size: [0.02, 0.02, 0.01],
  moves: keys(0, END, (time) => {
    const run = 13.5 - 6.4 * Math.min(1, Math.max(0, (time - 2.6) / (BLUE - 2.6)));
    const u = Math.min(1, Math.max(0, (time - BLUE) / 0.75));
    return { at: [V * time + run - 3.0 * u, 0] as [number, number], lift: 3.57 + (1.25 - 3.57) * u * u + 0.5 * 4 * u * (1 - u) };
  }),
});
const red = actor("red", { height: 1.74, at: [0, 0], facing: 90, on: "seat", look: "A rider in a dusty cobalt blue coat", wears: { cut: "coat", top: "#2f57b8", legs: "#3a2c24", hair: "#5a3520" } });
const blue = actor("blue", { height: 1.84, at: [0, 0], facing: 270, on: "roof-spot", look: "An outlaw in a dark red jacket", wears: { cut: "coat", top: "#7a2a22", legs: "#17171c", hair: "#121014" } });
red.already("ride", 2.05);
if (!fail) red.act("rides flat out, low over the neck, looks across at the train, gets both feet up on the saddle, waits for the tower to go by, and jumps", 3.7);
if (!fail) red.at(LAND - 0.05).pose("crouch", 1.2);
if (!fail) red.at(6.0).look(blue);
blue.look(red);
blue.at(5.3).pose("crouch", 0.6);

const timber = { colour: "#5b4330", material: "wood" as const };
const tower = [
  prop("water-tower", { at: [TOWER, BESIDE], lift: 2.35, size: [2.6, 1.9, 2.3], shape: "cylinder", look: "A wooden water tower beside the track", ...timber, colour: "#7a5a3c" }),
  prop("tower-lid", { at: [TOWER, BESIDE], lift: 4.65, size: [2.9, 2.2, 0.5], shape: "cone", ...timber }),
  ...[[-1, -0.95], [1, -0.95], [-1, 0.93], [1, 0.93]].map(([x, y], i) => prop(`tower-leg-${i}`, { at: [TOWER + x!, BESIDE + y!], size: [0.18, 0.18, 2.4], ...timber })),
];
const hats = [["red", "#c9a077"], ["blue", "#15151a"]].flatMap(([on, colour]) => [
  prop(`${on}-brim`, { guide: [], on: on!, spot: "head", at: [0, 0], lift: 0.075, size: [0.42, 0.46, 0.025], shape: "cylinder", colour: colour! }),
  prop(`${on}-hat`, { guide: [], on: on!, spot: "head", at: [0, 0], lift: 0.085, size: [0.2, 0.24, 0.15], shape: "cylinder", colour: colour! })]);
const scrub = Array.from({ length: 90 }, (_, i) => prop(`scrub-${i}`, { guide: [], at: [((i * 37) % 120) - 14, i % 3 ? 7 + ((i * 13) % 30) : -9.5 - ((i * 7) % 4) * 0.9], size: [0.5 + (i % 4) * 0.2, 0.5 + (i % 3) * 0.2, 0.25 + (i % 5) * 0.1], shape: "ball", material: "leaves", colour: i % 2 ? "#6b6a34" : "#7d5a2c" }));
const mesas = Array.from({ length: 7 }, (_, i) => prop(`mesa-${i}`, { guide: [], at: [i * 34 - 40, 95 + (i % 3) * 22], size: [16 + (i % 3) * 9, 12, 10 + ((i * 5) % 4) * 4.5], colour: "#8c4a34", material: "stone" }));

// The camera goes with the train, so its places are measured from the middle of the flat car. It starts low in front of the
// hooves, swings out past the rider, runs up behind the shoulder as the tower goes by, and lands on the car behind the jump.
type Three = [number, number, number];
const stands: { time: number; eye: Three; at: Three; lens: number }[] = [
  { time: 0, eye: [-3.7, -4.9, 0.45], at: [-7.0, -2.5, 1.75], lens: 22 },
  { time: 1.2, eye: [-1.5, -5.3, 0.6], at: [-4.8, -2.5, 1.8], lens: 22 },
  { time: 2.1, eye: [-1.6, -6.6, 1.5], at: [-2.2, -2.3, 1.95], lens: 23 },
  { time: 2.8, eye: [-4.9, -5.7, 2.3], at: [-0.4, -2.5, 2.35], lens: 22 },
  { time: 3.4, eye: [-5.6, -3.7, 2.9], at: [1.5, -2.5, 2.1], lens: 22 },
  { time: 3.9, eye: [-5.1, -3.5, 3.4], at: [1.5, -1.8, 2.5], lens: 22 },
  { time: 4.6, eye: [-3.9, -2.8, 2.9], at: [2.0, -0.5, 1.95], lens: 23 },
  { time: 5.6, eye: [-1.6, -1.5, 2.3], at: [3.4, 0, 1.95], lens: 27 },
  { time: END, eye: [-1.1, -1.25, 2.5], at: [3.6, 0.05, 2.1], lens: 31 },
];
const through = (time: number) => {
  const last = time >= END ? stands.length - 2 : Math.max(0, stands.findIndex((s) => s.time > time) - 1);
  const [p, a, b, n] = [stands[Math.max(0, last - 1)]!, stands[last]!, stands[last + 1]!, stands[Math.min(stands.length - 1, last + 2)]!];
  const h = b.time - a.time;
  const u = Math.min(1, Math.max(0, (time - a.time) / h));
  const one = (pick: (s: typeof a) => number) => {
    const [ma, mb] = [((pick(b) - pick(p)) / Math.max(1e-6, b.time - p.time)) * h, ((pick(n) - pick(a)) / Math.max(1e-6, n.time - a.time)) * h];
    return (2 * u ** 3 - 3 * u ** 2 + 1) * pick(a) + (u ** 3 - 2 * u ** 2 + u) * ma + (3 * u ** 2 - 2 * u ** 3) * pick(b) + (u ** 3 - u ** 2) * mb;
  };
  return { eye: [0, 1, 2].map((k) => one((s) => s.eye[k]!)) as Three, at: [0, 1, 2].map((k) => one((s) => s.at[k]!)) as Three, lens: one((s) => s.lens) };
};

const story: Scene = scene({
  id: "the-train",
  look: "A desert railway in low evening sun",
  light: { sky: "golden", haze: 0.2, sun: [318, 9] },
  picture: [1920, 804],
  ground: { material: "sand", colour: "#a8683c" },
  props: [...tower, ...hats, ...scrub, ...mesas, train, ...cars, ...poles, ...rails, ...rocks, ...hill, ...horse.props, seat, roof],
  cast: [red, blue],
  shots: cut({
    id: "jumps", of: red, until: END, size: "wide", lens: 35,
    path: way(0, END, (time) => {
      const late = Math.max(0, time - HIT);
      if (fail && late > 0) time = HIT + 0.25 * (1 - Math.exp(-late / 0.25));
      const { eye, at, lens } = through(time);
      const rough = 0.022 * (1 - soft(time, LEAP, LAND));
      return { eye: [V * time + eye[0], eye[1], eye[2] + rough * Math.sin(time * 15.6)] as Three, at: [V * time + at[0], at[1], at[2]] as Three, lens, roll: 3 * soft(time, 0.4, 2.2) * (1 - soft(time, 2.6, 3.4)) };
    }, 1 / 16),
  }),
  sounds: [sound("a train at full speed", { start: 0, level: "bed", like: ["rumble"] })],
});
export default story;
