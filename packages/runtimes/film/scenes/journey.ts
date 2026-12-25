import type { Action, Key, Pace, Prop, Scene } from "./schema.ts";
import { actor, beast, blur, cut, keys, part, prop, scene, soft, sound, way } from "./underpaint.ts";

// The opening: two people run through three worlds in one shot. A space station becomes a hotel, a werewolf chases them
// out of the hotel into a crypt, and a slab of stone ends it. Three corners, and nobody runs like a machine.
type Three = [number, number, number];
type Two = [number, number];
const END = 17;

// The way is four straight legs, each at a right angle to the last. All are measured along the way, and to the right of it.
const HALF = 2.2;
const LEGS = { station: { from: [0, 0], east: false }, hotel: { from: [0, 15], east: true }, crypt: { from: [31, 15], east: false }, end: { from: [31, 36], east: true } } as const;
type Leg = keyof typeof LEGS;
const spot = (leg: Leg, along: number, right = 0): Two => {
  const { from: [x, y], east } = LEGS[leg];
  return east ? [x + along, y - right] : [x + right, y + along];
};
const box = (leg: Leg, id: string, along: number, right: number, size: Three, more: Partial<Prop> = {}) =>
  prop(id, { at: spot(leg, along, right), size, ...more, facing: (LEGS[leg].east ? 90 : 0) + (more.facing ?? 0) });

// When what happens.
const SHOT_DOWN = 1.15;
const WOLF = 7.15;
const DIVE = 13.85;
const SHUT = 15.05;

// How far gravity has turned in the hotel corridor, in degrees.
const TIPPED = (time: number) => 90 * soft(time, 4.75, 5.65) * (1 - soft(time, 6.0, 6.85));

// ---- The station: a frame every 2.4 metres, and between them windows on space.
const METAL = { material: "metal", colour: "#747e87" } as const;
const RIB = { material: "metal", colour: "#a4adb5" } as const;
const bay = (leg: Leg, id: string, along: number, right: number, open: boolean, more: Partial<Prop> = {}) => [
  box(leg, `${id}-low`, along, right, [0.1, 2.2, 0.75], { ...METAL, ...more }),
  box(leg, `${id}-top`, along, right, [0.1, 2.2, 0.6], { lift: 2.3, ...METAL, ...more }),
  ...(open ? [box(leg, `${id}-bar`, along, right, [0.12, 0.07, 1.6], { lift: 0.72, ...RIB })] : [box(leg, `${id}-mid`, along, right, [0.08, 2.2, 1.6], { lift: 0.72, ...METAL, colour: "#59636b" })]),
];
const frame = (leg: Leg, id: string, along: number) => [
  ...[-1, 1].map((s) => box(leg, `${id}-${s}`, along, s * (HALF - 0.08), [0.24, 0.24, 2.9], RIB)),
  box(leg, `${id}-over`, along, 0, [HALF * 2, 0.24, 0.2], { lift: 2.72, ...RIB }),
];
const station = [
  // The hull is whole behind them: more corridor, and a closed pressure door at the end of it. Space is only behind glass.
  ...[-14.2, -11.8, -9.4, -7].flatMap((a, i) => [...frame("station", `frame-z${i}`, a), ...bay("station", `left-z${i}`, a + 1.2, -HALF, i % 2 === 1), ...bay("station", `right-z${i}`, a + 1.2, HALF, i % 2 === 0)]),
  box("station", "bulkhead", -14.4, 0, [HALF * 2, 0.2, 2.92], { ...METAL, colour: "#59636b", look: "A closed bulkhead at the end of the corridor" }), box("station", "hatch", -14.25, 0, [1.5, 0.14, 2.2], { ...RIB, look: "A heavy pressure door, shut" }),
  box("station", "station-roof-z", -10.8, 0, [HALF * 2, 7.4, 0.1], { lift: 2.92, ...METAL, colour: "#59636b" }),
  ...[-4.6, -2.2, 0.2, 2.6, 5, 7.4, 9.8, 12.2].flatMap((a, i) => [...frame("station", `frame-a${i}`, a), ...bay("station", `left-a${i}`, a + 1.2, -HALF, i !== 6), ...(i < 7 ? bay("station", `right-a${i}`, a + 1.2, HALF, i % 3 !== 1) : [])]),
  ...bay("station", "left-corner", 15.8, -HALF, true),
  ...[2.6, 5, 7.4].flatMap((a, i) => [...frame("hotel", `frame-b${i}`, a), ...bay("hotel", `right-b${i}`, a + 1.2, HALF, true)]),
  ...[-1.2, 1.2, 3.6, 6, 8.4].flatMap((a, i) => bay("hotel", `left-b${i}`, a - 0.2, -HALF, i < 4)),
  box("station", "station-roof-a", 5, 0, [HALF * 2, 24.4, 0.1], { lift: 2.92, ...METAL, colour: "#59636b" }), box("hotel", "station-roof-b", 5.5, 0, [HALF * 2, 6.8, 0.1], { lift: 2.92, ...METAL, colour: "#59636b" }),
];
// Outside: a planet, its sun, stars, and the arms of the station.
const outside = [
  prop("planet", { at: [-75, 34], lift: -44, size: [84, 84, 84], shape: "ball", colour: "#3f6f9c", look: "A blue planet that fills half of the windows" }),
  prop("moon", { at: [70, -60], lift: 6, size: [14, 14, 14], shape: "ball", colour: "#b9b4a8" }),
  ...[-14, -22].flatMap((x, i) => [prop(`arm-${i}`, { at: [x, 4 + i * 9], lift: 0.6, size: [1.6, 9, 1.6], shape: "block", ...RIB }), prop(`sail-${i}`, { at: [x, 10 + i * 9], lift: -1.5, size: [0.12, 5, 8], colour: "#2b3f77", material: "metal", look: "A solar panel" })]),
  ...Array.from({ length: 70 }, (_, i) => {
    const turn = i * 2.39996;
    return prop(`star-${i}`, { guide: [], at: [Math.cos(turn) * 118 + 5, Math.sin(turn) * 118 + 10], lift: -4 + ((i * 29) % 62), size: [0.5, 0.5, 0.5], shape: "ball", colour: "#ffffff", glow: { colour: "#dfe8ff", reach: 0 } });
  }),
];
// Something hits the hull behind them. It holds, but the ceiling of the corridor comes down, panel by panel, towards them.
const debris = Array.from({ length: 9 }, (_, i) => {
  const [along, right, falls] = [-11.5 + i * 1.25, (((i * 7) % 5) - 2) * 0.62, SHOT_DOWN + i * 0.09];
  return box("station", `panel-${i}`, along, right, [0.9, 0.6 + (i % 3) * 0.2, 0.05], {
    lift: 2.84, ...METAL, look: "A ceiling panel that comes loose and falls to the floor",
    moves: keys(SHOT_DOWN - 0.1, 2.9, (time) => {
      const s = Math.max(0, time - falls);
      const down = Math.min(1, (4.9 * s * s) / 2.8);
      return { lift: 2.84 - 2.8 * down, tilt: [(i % 2 ? 34 : -28) * Math.sin(down * Math.PI), 22 * Math.sin(down * Math.PI)] as Two };
    }),
  });
});
// One roof beam comes down in front of her, and that is what she trips on.
const TRIP = 3.42;
const beam = box("hotel", "beam", 4.1, 0.75, [0.2, 2.1, 0.2], {
  ...RIB, facing: 80, lift: 2.6, look: "A roof beam that has come down across the floor",
  moves: keys(2.5, 3.3, (time) => ({ lift: Math.max(0.02, 2.6 - 4.9 * Math.max(0, time - 2.55) ** 2), tilt: [0, 14 * (1 - soft(time, 3.1, 3.25)) * soft(time, 2.55, 2.8)] as Two })),
});

const doorway = (leg: Leg, id: string, along: number, side: number, top: number, high: number, more: Partial<Prop>) => [
  ...[-1, 1].map((s) => box(leg, `${id}-${s}`, along, s * (side + (HALF - side) / 2 + 0.05), [HALF - side + 0.1, 0.35, high], more)),
  box(leg, `${id}-over`, along, 0, [side * 2, 0.35, high - top], { lift: top, ...more }),
];

// ---- The hotel: doors with frames, a cornice, small chandeliers on chains, and a trolley that somebody left.
const TALL = 3.7;
const WALL = { colour: "#6f7a5f" };
const wall = (leg: Leg, id: string, a: number, b: number, right: number, high = TALL, more: Partial<Prop> = WALL) => box(leg, id, (a + b) / 2, right, [0.12, b - a, high], more);
const WOLF_AT = 20.3;
const panel = (leg: Leg, id: string, along: number, s: number) => [
  box(leg, `${id}-door`, along, s * (HALF - 0.06), [0.1, 1.0, 2.25], { colour: "#5b3a22", material: "wood" }), box(leg, `${id}-case`, along, s * (HALF - 0.04), [0.1, 1.25, 2.4], { colour: "#8d6a45", material: "wood" }),
];
const DROP = 6.0;
const chandelier = (id: string, along: number, falls: number) => {
  const at = spot("hotel", along);
  // It hangs from the ceiling on a chain, and swings to whichever side is down. Where it falls, the chain breaks.
  const hook = prop(`${id}-hook`, {
    guide: [], at, lift: TALL - 0.02, size: [0.02, 0.02, 0.01],
    moves: keys(4.5, 9, (time) => ({ tilt: [Math.min(76, TIPPED(time - 0.12) * 0.86) + 14 * Math.sin((time - 6.9) * 6) * Math.exp(-(time - 6.9) * 1.2) * soft(time, 6.7, 7), 0] as Two }), 1 / 24),
  });
  const body = part(hook, "body", {
    at: [0, 0], lift: -1, size: [0.62, 0.62, 0.34], shape: "ball", colour: "#e8d49a", look: "A small crystal chandelier on a chain", glow: { colour: "#ffd89a", reach: 1.6 },
    ...(falls < END ? { moves: keys(falls - 0.1, falls + 1, (time) => { const s = Math.max(0, time - falls); return { lift: Math.max(-TALL + 0.06, -1 - 4.9 * s * s) }; }) } : {}),
  });
  return [hook, body, part(body, "rim", { at: [0, 0], lift: 0.12, size: [0.86, 0.86, 0.06], shape: "ring", colour: "#b8924a", material: "metal" }), part(hook, "chain", { at: [0, 0], lift: -0.7, size: [0.03, 0.03, 0.7], shape: "cylinder", colour: "#b8924a", material: "metal" })];
};
const hotel = [
  ...doorway("hotel", "to-hotel", 9.3, 1.2, 2.45, TALL, { colour: "#9aa3aa", material: "metal" }),
  wall("hotel", "hotel-left", 9.3, 28.8, -HALF), wall("hotel", "hotel-right-a", 9.3, WOLF_AT - 0.62, HALF), wall("hotel", "hotel-right-b", WOLF_AT + 0.62, 33.3, HALF), box("hotel", "hotel-over-door", WOLF_AT, HALF, [0.12, 1.24, TALL - 2.4], { lift: 2.4, ...WALL }),
  wall("crypt", "hotel-outer", -HALF, 5, HALF), wall("crypt", "hotel-inner", HALF, 5, -HALF),
  box("hotel", "hotel-roof", 21.3, 0, [HALF * 2, 24, 0.1], { lift: TALL, colour: "#cfc7ae" }), box("crypt", "hotel-roof-b", 3.6, 0, [HALF * 2, 2.8, 0.1], { lift: TALL, colour: "#cfc7ae" }),
  box("hotel", "carpet", 20.6, 0, [2.2, 22.4, 0.014], { colour: "#7c2b2b", material: "cloth" }), box("crypt", "carpet-b", 2.6, 0, [2.2, 5, 0.014], { colour: "#7c2b2b", material: "cloth" }),
  ...[11.6, 15.2, 18.4, 26.4].flatMap((a, i) => [-1, 1].filter((s) => s < 0 || a < 30).flatMap((s) => panel("hotel", `room-${i}${s}`, a, s))),
  ...panel("hotel", "room-9", WOLF_AT + 0.4, -1),
  ...[-1, 1].map((s) => box("hotel", `cornice-${s}`, s < 0 ? 19 : 21.3, s * (HALF - 0.1), [0.2, s < 0 ? 19.4 : 24, 0.18], { lift: TALL - 0.24, colour: "#c5b78f" })),
  // The trolley goes where gravity goes.
  box("hotel", "trolley", 15.4, -0.9, [0.55, 0.95, 0.9], {
    colour: "#b9a06a", material: "metal", look: "A brass room service trolley with silver covers",
    moves: keys(4.6, 7.4, (time) => {
      const k = soft(time, 4.95, 5.6);
      return { at: spot("hotel", 15.4 + 0.5 * k, -0.9 + 2.2 * k), lift: 0.5 * soft(time, 5.45, 5.7) * (1 - soft(time, 6.3, 6.6)), tilt: [0, 88 * soft(time, 5.35, 5.7)] as Two };
    }),
  }),
  ...chandelier("chandelier-a", 12.6, 99), ...chandelier("chandelier-b", 17.6, DROP + 1.05), ...chandelier("chandelier-c", 24.4, 99),
];
const splinters = [[0, 0.28, 1.15, 0.5], [0.05, -0.28, 1.1, 0.5], [1.15, 0.28, 1.15, 0.5], [1.2, -0.26, 1.0, 0.46]].map(([lift, off, tall, wide], i) =>
  box("hotel", `splinter-${i}`, WOLF_AT + off!, HALF - 0.05, [0.09, wide!, tall!], {
    lift: lift!, colour: "#5b3a22", material: "wood", look: "A piece of a broken hotel door",
    moves: keys(WOLF - 0.15, WOLF + 1.6, (time) => {
      const s = Math.max(0, time - WOLF);
      const out = 1 - Math.exp(-s * (3 + i * 0.6));
      return { at: spot("hotel", WOLF_AT + off! - (0.4 + i * 0.35) * out, HALF - 0.05 - (2.2 + 0.4 * i) * out), lift: Math.max(0.04, lift! + 1.8 * s - 4.9 * s * s), tilt: [out * (i % 2 ? 260 : -200), out * 90] as Two };
    }),
  }));
const lamp = (leg: Leg, id: string, along: number, right: number, lift: number, colour: string, reach: number) => box(leg, id, along, right, [0.12, 0.2, 0.3], { guide: [], lift, colour: "#fff0d0", glow: { colour, reach } });
const lamps = [
  lamp("station", "alarm-a", 3.8, 1.9, 2.3, "#ff5a3c", 2.6), lamp("station", "alarm-b", 11, -1.9, 2.3, "#d5e8ff", 3), lamp("hotel", "alarm-c", 6, 1.9, 2.3, "#ff5a3c", 2.4),
  lamp("hotel", "sconce-a", 13.4, -2.0, 1.9, "#ffb566", 2.8), lamp("hotel", "sconce-b", 20, -2.0, 1.9, "#ffb566", 2.8), lamp("hotel", "sconce-c", 28, 2.0, 1.9, "#ffb566", 3), lamp("crypt", "sconce-d", 3.4, 2.0, 1.9, "#ffb566", 2.4),
];

// ---- The crypt: round arches, coffins along the walls, and one great tomb in the middle that they must go round.
const STONE = { material: "stone", colour: "#77736b" } as const;
const DARK = { material: "stone", colour: "#5b5852" } as const;
const arch = (leg: Leg, id: string, along: number) => [
  ...[-1, 1].flatMap((s) => [box(leg, `${id}-p${s}`, along, s * (HALF - 0.1), [0.45, 0.5, 2.2], STONE), box(leg, `${id}-s${s}`, along, s * 1.6, [0.95, 0.46, 0.4], { lift: 2.05, tilt: [0, s * 38], ...STONE })]),
  box(leg, `${id}-t`, along, 0, [2.7, 0.5, 0.4], { lift: 2.62, ...STONE }),
];
const coffin = (leg: Leg, id: string, along: number, s: number) => [box(leg, `${id}-${s}`, along, s * (HALF - 0.42), [0.7, 1.85, 0.62], { ...STONE, colour: "#8d897f", look: "A stone coffin with a carved lid" }), box(leg, `${id}-lid${s}`, along, s * (HALF - 0.42), [0.8, 1.95, 0.12], { lift: 0.62, ...STONE, colour: "#a19c90" })];
const TOMB = 14.2;
const candles = ([["crypt", 6.6, 1.75], ["crypt", 9.2, -1.75], ["crypt", 12.2, 1.75], ["crypt", 17.4, -1.75], ["end", -1.7, -1.7], ["end", 5, 1.75], ["end", 15.4, -2.8], ["end", 10.4, -2.9]] as [Leg, number, number][]).map(([leg, a, r], i) =>
  box(leg, `candle-${i}`, a, r, [0.1, 0.1, 0.24], { guide: [], lift: 0.75, shape: "cylinder", colour: "#ffd9a0", glow: { colour: "#ff9f4a", reach: i > 5 ? 1.8 : 2.5 } }));
const crypt = [
  ...doorway("crypt", "to-crypt", 5.1, 1.15, 2.3, TALL, STONE),
  ...[7.8, 10.8, 13.8, 16.8].flatMap((a, i) => arch("crypt", `arch-${i}`, a)), ...[3.4, 6.4].flatMap((a, i) => arch("end", `arch-e${i}`, a)),
  ...[9.3, 12.3, 15.3].flatMap((a, i) => [-1, 1].flatMap((s) => (i === 1 && s > 0) || (i === 2 && s < 0) ? [] : coffin("crypt", `coffin-${i}`, a, s))), ...coffin("end", "coffin-e", 4.9, 1),
  box("crypt", "tomb", TOMB, 0, [0.95, 2.3, 0.95], { ...STONE, colour: "#a19c90", look: "A great stone tomb with a knight carved on its lid, in the middle of the way" }), box("crypt", "knight", TOMB, 0, [0.5, 1.8, 0.24], { lift: 0.95, shape: "ball", ...STONE, colour: "#b5b0a3" }),
  wall("crypt", "crypt-left", 5.1, 23.3, -HALF, 3.1, DARK), wall("crypt", "crypt-right", 5.1, 18.8, HALF, 3.1, DARK), wall("end", "end-left", -HALF, 9, -HALF, 3.1, DARK), wall("end", "end-right", HALF, 9, HALF, 3.1, DARK),
  box("crypt", "crypt-roof", 14.2, 0, [HALF * 2, 18.4, 0.1], { lift: 3.05, ...DARK }), box("end", "end-roof", 5.6, 0, [HALF * 2, 6.8, 0.1], { lift: 3.05, ...DARK }),
  // The vault behind the slab.
  ...[-1, 1].map((s) => wall("end", `vault-${s}`, 9, 19, s * 3.4, 3.3, DARK)), box("end", "vault-back", 19, 0, [7, 0.2, 3.3], DARK), box("end", "vault-roof", 14, 0, [7, 10, 0.1], { lift: 3.3, ...DARK }),
];
const slab = [
  ...[-1, 1].map((s) => box("end", `slab-side-${s}`, 9, s * 2.4, [2.2, 0.5, 3.3], STONE)), box("end", "slab-over", 9, 0, [2.7, 0.5, 0.9], { lift: 2.4, ...STONE }),
  box("end", "slab", 9, 0, [2.62, 0.3, 2.45], {
    lift: 2.3, material: "stone", colour: "#b0aa9c", look: "A slab of stone that closes the way",
    moves: keys(11.8, SHUT + 0.1, (time) => ({ lift: time < 14.05 ? 2.3 - 1.08 * soft(time, 13.3, 14.05) : 1.22 * (1 - Math.min(1, (time - 14.05) / (SHUT - 14.05)) ** 2.4) })),
  }),
];

// ---- The two of them. Each second and each place is given, so that they speed up, stumble and swing wide by themselves.
type Stop = [time: number, leg: Leg, along: number, right: number];
const run = (stops: Stop[], paces: Record<number, Pace> = {}): Action[] => stops.slice(1).map(([end, leg, along, right], i) => ({ kind: "walk", to: spot(leg, along, right).map((v) => Math.round(v * 100) / 100) as Two, pace: paces[i] ?? "run", start: stops[i]![0], end }));
const blueWay: Stop[] = [
  [0, "station", 1.6, -0.6], [1.2, "station", 8, -0.75], [1.9, "station", 11.6, -0.5], [2.6, "hotel", 0.5, 0.2], [3.3, "hotel", 4.2, -0.7], [3.9, "hotel", 6.5, -0.4], [4.6, "hotel", 10, -0.35], [5.4, "hotel", 14, -0.95], [6.3, "hotel", 18.6, -0.9], [7.1, "hotel", 22.8, -0.75],
  [7.9, "hotel", 27.6, -0.7], [8.55, "crypt", 0.9, -0.45], [9.4, "crypt", 5.5, -0.45], [10.2, "crypt", 10.2, -0.6], [10.95, "crypt", 14.3, -1.2], [11.6, "crypt", 18.3, -0.5], [12.2, "end", 0.1, -0.95], [12.8, "end", 3.8, -0.95], [13.5, "end", 7.7, -0.65], [14.2, "end", 11.4, -1.2],
];
const redWay: Stop[] = [
  [0, "station", 0, 0.7], [1.2, "station", 6, 0.55], [1.95, "station", 9.8, 0.3], [2.68, "station", 14.2, -0.7], [3.3, "hotel", 2.9, 0.55], [3.85, "hotel", 4.8, 0.75], [4.75, "hotel", 9.2, 0.35], [5.55, "hotel", 13.4, 0.25], [6.35, "hotel", 17.6, 0.35], [7.2, "hotel", 21.6, 0.55],
  [7.95, "hotel", 25.7, 0.75], [8.6, "hotel", 29.6, 0.9], [9.2, "crypt", 1.9, 0.9], [9.75, "crypt", 5.4, 0.3], [10.5, "crypt", 9.9, 0.7], [11.25, "crypt", 14.2, 1.25], [11.95, "crypt", 18.4, 0.7], [12.55, "crypt", 21.8, 0.35], [13.2, "end", 3.7, 0.45], [DIVE, "end", 6.9, 0.35],
];
const mark = (id: string, at: Two, lift: number) => prop(id, { guide: [], at, lift, size: [0.04, 0.04, 0.04] });
const marks = [mark("see-hull", spot("station", -13), 1.4), mark("see-hotel", spot("hotel", 12), 1.6), mark("see-corner", spot("hotel", 31, 0), 1.5), mark("see-crypt", spot("crypt", 26), 1.5), mark("see-slab", spot("end", 12), 1.0), mark("see-turn", spot("station", 17), 1.5)];
// Gravity turns in the hotel corridor: for two seconds the right wall is the floor. Both stand on this, and it turns round the
// middle line of the corridor.
const MIDDLE = 2.2;
const gravity = prop("gravity", { guide: [], at: [0, 15], lift: MIDDLE, size: [0.02, 0.02, 0.01], moves: keys(4.6, 7, (time) => ({ tilt: [TIPPED(time), 0] as Two }), 1 / 24) });
const ground = prop("ground-of-both", { guide: [], on: "gravity", at: [0, -15], lift: -MIDDLE, size: [0.02, 0.02, 0.01] });
const wolfWay = (time: number): { at: Two; facing: number; lift: number; tilt: Two } => {
  const s = time - WOLF;
  // It leaps at her, she ducks, and it has nothing to stop on but the other wall.
  if (s < 0.62) {
    const u = Math.min(1, Math.max(0, s / 0.42));
    return { at: spot("hotel", WOLF_AT + 0.5 * u, 3.4 - 4.55 * u + 1.6 * (1 - soft(s, -0.3, 0))), facing: 0, lift: 0.55 * Math.sin(u * Math.PI), tilt: [0, -16 * soft(s, 0.38, 0.5)] };
  }
  const stops: [number, number, number, number][] = [
    [0.62, 20.8, 16.15, 0], [0.95, 21.6, 15.5, 60], [1.3, 25.2, 15.1, 92], [1.75, 28.7, 14.4, 88], [2.15, 31.4, 14.2, 50], [2.55, 32.1, 16.4, 8], [3.1, 31.6, 19.8, 0], [3.9, 31.7, 24.7, 0], [4.65, 32.1, 29, 0], [5.4, 31.5, 33.3, -5], [5.95, 31.3, 36, 40], [6.45, 33.9, 36.4, 88], [7.15, 36.5, 36, 90], [7.75, 37.75, 36, 90], [9.9, 37.6, 36, 90],
  ];
  const i = Math.max(0, stops.findIndex(([at]) => at > s) - 1);
  const [a, b] = s >= 9.9 ? [stops.at(-1)!, stops.at(-1)!] : [stops[i]!, stops[i + 1]!];
  const u = b === a ? 0 : (s - a[0]) / (b[0] - a[0]);
  const mix = (k: 1 | 2 | 3) => a[k] + (b[k] - a[k]) * u;
  return { at: [mix(1), mix(2)], facing: mix(3), lift: 0, tilt: [0, -16 * (1 - soft(s, 0.62, 0.9)) + 13 * soft(s, 1.7, 2.1) * (1 - soft(s, 2.4, 2.8))] };
};
const smoothed = (time: number) => {
  // The corners of its way are rounded by its own weight.
  const near = [-0.12, -0.06, 0, 0.06, 0.12].map((d) => wolfWay(time + d));
  const mean = (pick: (one: (typeof near)[number]) => number) => near.reduce((sum, one) => sum + pick(one), 0) / near.length;
  return { at: [mean((w) => w.at[0]), mean((w) => w.at[1])] as Two, facing: mean((w) => w.facing), lift: mean((w) => w.lift), tilt: [0, mean((w) => w.tilt[1])] as Two };
};
const wolf = beast("wolf", {
  way: smoothed, from: WOLF - 0.4, to: END, tall: 1.6, steps: (time) => (time > 14.8 ? 0.6 : 3.1), neck: 0.02, muzzle: 1.35, colour: "#3a3836", mane: "#1d1c1b",
  look: "A huge werewolf, all muscle and wet black fur, running on four legs with its jaws open", does: "bursts out too fast to turn, takes the far wall with its shoulder, claws for grip, then drives off after them",
});

const red = actor("red", { height: 1.72, at: spot("station", 0, 0.7), facing: 0, on: "ground-of-both", look: "An engineer in a worn white pressure suit, helmet off", wears: { top: "#d8d2c4", legs: "#c9c2b3", hair: "#7a3b1e" } });
const blue = actor("blue", { height: 1.84, at: spot("station", 1.6, -0.6), facing: 0, on: "ground-of-both", look: "An officer in a dark blue flight suit", wears: { top: "#1c3a74", legs: "#1b2c52", hair: "#14100e" } });
red.at(SHOT_DOWN + 0.05).look("see-hull").at(1.95).look("see-turn").at(3.3).look("beam").at(3.9).look("see-hotel").at(6.0).look("trolley").at(6.6).look("see-corner").at(7.35).look("wolf").at(8.2).look("see-corner").at(8.75).look("see-crypt").at(10.0).look("wolf").at(10.6).look("see-crypt").at(12.7).look("see-slab");
red.at(0).meanwhile("runs with a hand on the wall, looks back, sees the ceiling come down and runs harder", 2);
red.at(3.3).meanwhile("trips on the beam, slaps the floor with one hand and is up again, half a step late", 1);
red.at(6.9).meanwhile("ducks as the door bursts, and feels the wolf go over her", 0.8);
blue.at(3.4).meanwhile("sees her fall, half turns, holds out a hand, and runs on when she is up", 0.9);
blue.at(13.3).meanwhile("ducks under the slab, spins round and reaches back for her", 1.3);
red.at(TRIP).pose("crouch", 0.25);
red.at(WOLF - 0.12).pose("crouch", 0.3);
red.at(DIVE).slide(spot("end", 12.6, 0.35), 1.4).how("throws both feet out ahead and shoots along the wet stone boots first, leaning far back, long and low, the cloak dragging behind");
red.at(SHUT + 0.9).pose("kneel", 3);
red.at(SHUT - 0.05).look("slab").at(SHUT + 1.0).look(blue);
blue.at(1.0).look("see-hull").at(1.6).look("see-turn").at(3.45).look(red).at(4.1).look("see-hotel").at(7.2).look("wolf").at(7.75).look("see-corner").at(8.5).look("see-crypt").at(11.9).look("see-slab").at(13.95).look(red);
blue.at(13.35).pose("crouch", 0.3);
blue.at(14.6).pose("kneel", 3);
blue.at(SHUT + 0.1).look("slab").at(SHUT + 0.9).look(red);

// ---- The camera. It leads them, lets them pass at the first corner, runs after them into the hotel, and gets in front again.
const look = (time: number, eye: Three, at: Three, lens = 24): { time: number; eye: Three; at: Three; lens: number } => ({ time, eye, at, lens });
const at3 = (leg: Leg, along: number, right: number, high: number): Three => [...spot(leg, along, right), high];
const stands = [
  look(0, at3("station", 6.4, 0.5, 1.0), at3("station", 1, 0, 1.25)),
  look(0.9, at3("station", 11.4, 0.3, 1.0), at3("station", 5, -0.1, 1.3)),
  look(1.7, at3("station", 15.6, -0.7, 1.1), at3("station", 9, 0, 1.25)),
  look(2.3, at3("station", 16.3, -1.5, 1.25), at3("station", 13, 0, 1.15)),
  look(2.85, at3("station", 16.2, -1.3, 1.3), at3("hotel", 2.4, 0.1, 1.05)),
  look(3.5, at3("hotel", 0.6, -0.9, 1.0), at3("hotel", 5, 0.2, 0.95)),
  look(4.3, at3("hotel", 4.4, -0.9, 1.25), at3("hotel", 10, 0.1, 1.2)),
  look(5.0, at3("hotel", 8.3, -0.35, 1.5), at3("hotel", 14.0, 0.5, 1.7), 21),
  look(5.65, at3("hotel", 12.6, -1.95, 1.7), at3("hotel", 15.4, 1.0, 2.1), 16),
  look(6.25, at3("hotel", 21.6, -1.3, 1.3), at3("hotel", 16, 0.2, 1.2)),
  look(6.9, at3("hotel", 26.2, -0.9, 1.05), at3("hotel", 21, 0.3, 1.25)),
  look(7.6, at3("hotel", 30.4, 0.6, 0.95), at3("hotel", 24.5, 0, 1.2)),
  look(8.1, at3("crypt", 0.2, 1.65, 1.0), at3("hotel", 27, 0.2, 1.2)),
  look(8.7, at3("crypt", 5.0, 0.95, 1.05), at3("crypt", -0.4, 0.4, 1.15)),
  look(9.4, at3("crypt", 9.6, 0.1, 1.15), at3("crypt", 3.6, 0.1, 1.15)),
  look(10.2, at3("crypt", 14.4, 0.0, 2.15), at3("crypt", 8.2, 0.1, 1.0)),
  look(11.0, at3("crypt", 18.8, 0.1, 1.5), at3("crypt", 13, 0.1, 1.0)),
  look(11.6, at3("crypt", 21.9, -0.9, 0.9), at3("crypt", 16.4, 0.2, 1.05)),
  look(12.15, at3("end", 2.4, -1.35, 0.85), at3("crypt", 19.4, 0.1, 1.1)),
  look(12.7, at3("end", 7.2, -0.1, 0.75), at3("end", 1.2, -0.1, 1.1)),
  look(13.3, at3("end", 12.3, 2.3, 0.6), at3("end", 7.4, 0, 1.0)),
  // It stands still for the slide, so that she crosses the picture and her speed can be seen.
  look(13.8, at3("end", 13.2, 3.05, 0.5), at3("end", 10.2, 0, 0.7), 21),
  look(14.3, at3("end", 13.2, 3.05, 0.5), at3("end", 10.5, 0, 0.65), 21),
  look(15.2, at3("end", 13.2, 3.05, 0.5), at3("end", 10.6, 0, 0.65), 21),
  look(16.1, at3("end", 12.5, 3.1, 0.75), at3("end", 11.9, -0.4, 0.8), 23),
  look(END, at3("end", 12.3, 3.1, 0.8), at3("end", 12.0, -0.4, 0.8), 25),
];
// A smooth way through all of them.
const through = (time: number) => {
  const i = Math.min(stands.length - 2, Math.max(0, stands.findIndex((s) => s.time > time) - 1));
  const last = time >= END ? stands.length - 2 : i;
  const [p, a, b, n] = [stands[Math.max(0, last - 1)]!, stands[last]!, stands[last + 1]!, stands[Math.min(stands.length - 1, last + 2)]!];
  const h = b.time - a.time;
  const u = Math.min(1, Math.max(0, (time - a.time) / h));
  const run3 = (pick: (s: typeof a) => number) => {
    const [ma, mb] = [((pick(b) - pick(p)) / Math.max(1e-6, b.time - p.time)) * h, ((pick(n) - pick(a)) / Math.max(1e-6, n.time - a.time)) * h];
    return (2 * u ** 3 - 3 * u ** 2 + 1) * pick(a) + (u ** 3 - 2 * u ** 2 + u) * ma + (3 * u ** 2 - 2 * u ** 3) * pick(b) + (u ** 3 - u ** 2) * mb;
  };
  return { eye: [0, 1, 2].map((k) => run3((s) => s.eye[k]!)) as Three, at: [0, 1, 2].map((k) => run3((s) => s.at[k]!)) as Three, lens: run3((s) => s.lens) };
};

const story: Scene = scene({
  id: "the-journey",
  look: "One unbroken run: a space station with windows on a blue planet, then a grand hotel, then a crypt with a werewolf behind them",
  light: { sky: "night", haze: 0.12 },
  picture: [1920, 804],
  ground: { material: "metal", colour: "#4a5056" },
  props: [...outside, ...station, ...debris, beam, ...hotel, ...splinters, ...lamps, ...crypt, ...candles, ...slab, ...wolf.props, ...marks, gravity, ground] as Prop[],
  cast: [red, blue],
  shots: cut({
    id: "outruns", of: red, until: END, size: "full", lens: 24,
    path: way(0, END, (time) => {
      const hits = [[SHOT_DOWN, 0.05], [WOLF, 0.07], [WOLF + 0.42, 0.06], [SHUT, 0.07]].reduce((sum, [at, much]) => sum + (time > at! ? much! * Math.exp(-(time - at!) * 5) : 0), 0);
      const shake = 0.018 * (1 - soft(time, 14, 15)) + hits;
      const { eye, at, lens } = through(time);
      return { eye: [eye[0] + shake * Math.sin(time * 23), eye[1], eye[2] + shake * Math.sin(time * 31)] as Three, at, lens, roll: 2.2 * Math.sin(time * 1.7) * (1 - soft(time, 13.6, 14.6)) };
    }, 1 / 16),
  }),
  blurs: [
    blur([red, blue], 5.1, 6.5, "the corridor has turned on its side, and they run upright along the wall itself, boots striking the panelling", { amount: 0.9 }),
    blur(["trolley", "chandelier-a-hook", "chandelier-b-hook", "chandelier-c-hook"], 5.0, 6.6, "the trolley and the chandeliers fall to the wall on their right"),
    blur("all", 5.5, 5.7, "gravity turns from the floor to the wall", { amount: 0.7 }),
    blur("all", 6.3, 6.5, "gravity swings back to the floor", { amount: 0.7, ease: 0.3 }),
    blur(debris.map((one) => one.id), 1.5, 2.3, "ceiling panels come loose one after another and crash to the floor behind them", { amount: 0.7 }),
    blur(["beam"], 2.8, 3.1, "a roof beam breaks loose at one end and swings down across the floor", { amount: 0.7, ease: 0.25 }),
    blur([...splinters, ...wolf.props].map((one) => one.id), WOLF, 7.6, "the door bursts into pieces and the werewolf leaps through it, over her, into the far wall", { amount: 0.75, ease: 0.3 }),
  ],
  sounds: [sound("the hull groans", { start: 0, level: "bed", like: ["rumble"] })],
});
for (const [who, way] of [["red", redWay], ["blue", blueWay]] as const) story.cast.find((one) => one.id === who)!.actions.push(...run(way));
for (const one of story.cast) one.actions.sort((a, b) => a.start - b.start);
export type { Key };
export default story;
