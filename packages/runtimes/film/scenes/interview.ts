import type { Scene } from "./schema.ts";
import { actor, cut, keys, part, prop, scene, sound } from "./underpaint.ts";

// The change: two stand-ins who are very pleased with themselves find out who got the part.
const tape = (id: string, x: number, colour: string) => [45, 135].map((f) => prop(`${id}-${f}`, { at: [x, 0], size: [0.46, 0.06, 0.006], facing: f, colour }));
type P = Parameters<typeof prop>[1];
const g = (colour: string, reach: number) => ({ glow: { colour, reach } });
// A stage at night. Behind them stands everything that they have worked on.
const tube = (id: string, x: number, y: number, tall: number, colour: string, reach: number) => prop(id, { at: [x, y], lift: 0.06, size: [0.055, 0.055, tall], shape: "cylinder", colour, ...g(colour, reach) });
const key = [
  prop("key", { at: [-2.0, -3.3], lift: 3.3, size: [0.9, 0.12, 0.7], facing: 30, colour: "#fff3e2", ...g("#fff0dc", 1.25) }),
  prop("fill", { at: [2.9, -3.4], lift: 2.9, size: [0.3, 0.1, 0.3], facing: 330, colour: "#dfe8ff", ...g("#cdd9ff", 0.35) }),
];
const back = [
  tube("tube-red", 2.75, 1.9, 2.9, "#ff2a1c", 0.7), tube("tube-blue", -2.15, 1.5, 2.9, "#2456ff", 0.95),
  tube("tube-red-2", 4.1, 5.2, 3.4, "#ff2a1c", 0.75), tube("tube-blue-2", -4.1, 5.2, 3.4, "#2456ff", 1.0),
  prop("moon", { at: [0.3, 11.5], lift: 0.6, size: [5.6, 0.3, 5.6], shape: "block", guide: [], colour: "#1b1b1d" }),
];
// The house front that falls. It stands behind Red the whole time.
const FALLS = 26.4;
const FALL = 1.25;
const RX = 1.35; // where Red stands, and where one step takes them
const STEP = 0.3;
const lean = (time: number) => {
  const u = Math.max(0, (time - FALLS) / FALL);
  if (u < 1) return 90 * (0.05 * u + 0.95 * u ** 3.2);
  const s = time - FALLS - FALL;
  return 90 - 2.2 * Math.abs(Math.sin(s * 13)) * Math.exp(-s * 7);
};
const hinge = prop("front", { at: [STEP, 2.85], size: [2.6, 0.12, 0.2], facing: 180, colour: "#6a6a69", moves: keys(FALLS - 0.05, 31, (time) => ({ tilt: [lean(time), 0] as [number, number] })) });
const flat = (id: string, x: number, lift: number, w: number, h: number) => part(hinge, id, { at: [-x, 0], lift, size: [w, 0.12, h], colour: "#6a6a69" });
const house = [hinge,
  flat("flat-l", -1.05, 0.2, 0.5, 4.6), flat("flat-r", 1.35, 0.2, 1.1, 4.6), flat("flat-m", 0, 0.2, 1.6, 1.65), flat("flat-t", 0, 3.95, 1.6, 0.85), flat("flat-g", 0.2, 4.8, 2.0, 0.7),
  prop("window-light", { at: [STEP + 0.5, 4.4], lift: 2.3, size: [0.3, 0.2, 0.9], colour: "#ffb060", ...g("#ffa24a", 0.9) }),
];
// The corridor's hoops.
const hoops = [0, 1, 2].flatMap((i) => [-1, 1].map((s) => prop(`hoop-${i}${s}`, { at: [-3.9 + s * 1.15, 6.1 + i * 1.5], size: [0.22, 0.3, 2.9], colour: "#63636a" })).concat(prop(`lintel-${i}`, { at: [-3.9, 6.1 + i * 1.5], lift: 2.9, size: [2.55, 0.3, 0.25], colour: "#63636a" })));
const hatch = prop("hatch-light", { at: [-3.9, 10.2], lift: 1.5, size: [1.5, 0.1, 0.12], colour: "#7fa4ff", ...g("#5c86ff", 1.0) });
// The horse: an egg on four legs.
const egg = [prop("egg", { at: [-0.35, 5.6], lift: 0.95, size: [1.75, 0.8, 0.85], shape: "ball", facing: 12, colour: "#7d7d7b" }), prop("egg-head", { at: [0.72, 5.4], lift: 1.6, size: [0.62, 0.34, 0.42], shape: "ball", facing: 12, colour: "#7d7d7b" }),
  prop("egg-neck", { at: [0.42, 5.46], lift: 1.35, size: [0.3, 0.3, 0.55], shape: "cylinder", colour: "#7d7d7b" }), ...[[-0.9, 5.4], [-0.9, 5.95], [0.2, 5.2], [0.2, 5.75]].map(([x, y], i) => prop(`egg-leg-${i}`, { at: [x!, y!], size: [0.13, 0.13, 1.15], shape: "cylinder", colour: "#8d8d8a" }))];
const rig = [-1, 0, 1].map((i) => prop(`truss-${i}`, { at: [0, 4 + i * 2.6], lift: 4.7, size: [13, 0.18, 0.18], material: "metal", colour: "#6a6a6c" }));
const cans = [-3, -1.2, 1.2, 3].map((x, i) => prop(`can-${i}`, { at: [x, 4], lift: 4.25, size: [0.3, 0.3, 0.42], shape: "cylinder", material: "metal", colour: "#4b4b4d" }));
const wall = prop("wall", { at: [0, 13], size: [24, 0.2, 7], colour: "#2c2c2f" });
const sides = [-1, 1].flatMap((s) => [prop(`side${s}`, { at: [s * 7.4, 2], size: [0.2, 24, 7], colour: "#26262a" }),
  ...[-3, 0.2, 3.4, 6.6].map((y, i) => prop(`frame${s}${i}`, { at: [s * 7.2, y], size: [0.25, 0.3, 6.5], colour: "#3a3a40" })),
  prop(`far-lamp${s}`, { at: [s * 6.9, s > 0 ? 2.2 : 1.9], lift: 2.1, size: [0.08, 1.1, 0.08], colour: s > 0 ? "#ff5a3a" : "#5c86ff", ...g(s > 0 ? "#ff3b1e" : "#4a78ff", 1.0) })]);
const stand = prop("lamp-stand", { at: [3.5, 0.9], size: [0.05, 0.05, 2.1], shape: "cylinder", material: "metal", look: "A light stand" });
const lamp = prop("lamp", { at: [3.5, 0.85], lift: 2.05, size: [0.62, 0.3, 0.5], facing: 215, material: "metal", look: "A studio lamp" });
const chairs = [-1, 1].flatMap((s) => [prop(`seat${s}`, { at: [s > 0 ? 2.75 : -2.1, 0.9], lift: 0.62, size: [0.52, 0.42, 0.05], facing: s * 20, material: "cloth", colour: s > 0 ? "#7d1a14" : "#1a3180" }), prop(`rest${s}`, { at: [s > 0 ? 2.82 : -2.17, 1.13], lift: 0.95, size: [0.52, 0.05, 0.22], facing: s * 20, material: "cloth", colour: s > 0 ? "#7d1a14" : "#1a3180" }),
  ...[[-0.22, -0.18], [0.22, -0.18], [-0.22, 0.2], [0.22, 0.2]].map(([x, y], i) => prop(`leg${s}${i}`, { at: [(s > 0 ? 2.75 : -2.1) + x!, 0.9 + y!], size: [0.04, 0.04, i > 1 ? 1.15 : 0.62], material: "wood", colour: "#8a6a48" }))]);
const stool = prop("stool", { at: [-0.42, 0.12], size: [0.3, 0.3, 0.9], shape: "cylinder", colour: "#c4c4c1", look: "A tall stool" });
const saucer = prop("saucer", { at: [-0.42, 0.12], lift: 0.9, size: [0.17, 0.17, 0.014], shape: "cylinder", colour: "#f2f2ef" });
const cup = prop("cup", { at: [-0.42, 0.12], lift: 0.914, size: [0.085, 0.085, 0.075], shape: "cylinder", colour: "#f7f7f4", look: "A cup of tea nobody has touched" });
const handle = prop("handle", { at: [-0.365, 0.12], lift: 0.93, size: [0.04, 0.014, 0.045], colour: "#f7f7f4" });
const asks = prop("asks", { guide: [], at: [0.25, -4.2], lift: 1.55, size: [0.05, 0.05, 0.05] });
const floor = prop("floor", { guide: [], at: [0.95, -0.8], size: [0.04, 0.04, 0.01] });
const sky = prop("sky", { guide: [], at: [1.4, -2.2], lift: 2.7, size: [0.04, 0.04, 0.04] });

const spot = prop("red-spot", { guide: [], at: [RX, 0], size: [0.02, 0.02, 0.01], moves: keys(25.6, 26.5, (time) => {
  const u = Math.min(1, Math.max(0, (time - 25.65) / 0.75)); const e = u * u * (3 - 2 * u);
  return { at: [RX + (STEP - RX) * e, 0] as [number, number], lift: 0.05 * Math.sin(Math.PI * u), tilt: [0, 0] as [number, number] };
}) });
const blue = actor("blue", { height: 1.84, at: [-1.3, 0], facing: 95, look: "A stand-in, one plain blue shape" });
const red = actor("red", { height: 1.7, at: [0, 0], facing: 265, on: "red-spot", look: "A stand-in, one plain red shape" });
const up = prop("up", { guide: [], at: [1.2, 2.2], lift: 3.4, size: [0.04, 0.04, 0.04] });
red.look(blue); blue.look(red);
blue.at(0.8).look(cup).at(1.9).look(red);
red.at(4.9).look(asks).at(6.6).look(blue);
red.at(13.4).look(floor).at(14.4).look(up).at(15.9).look(blue);
red.at(21.0).look(floor).at(22.0).look(blue);
blue.at(23.6).look(up).at(24.6).look(red).at(28.0).look(hinge).at(29.5).look(red);
// The last look is for whoever is watching.
red.at(29.4).look(blue).at(32.2).look(asks);

type V = [number, number, number];
const at = (time: number, eye: V, look: V, lens: number) => ({ time, eye, at: look, lens });
const two = { of: red, toward: blue } as const;
// Over one shoulder, onto the face of the other.
const onBlue = (a: number, b: number, near = 0) => [at(a, [1.05 - near, -1.55 + near * 0.6, 1.58], [-1.3, 0.05, 1.6], 52), at(b, [0.93 - near, -1.48 + near * 0.6, 1.58], [-1.3, 0.05, 1.6], 52)];
const onRed = (a: number, b: number, near = 0) => [at(a, [-0.95 + near, -1.6 + near * 0.6, 1.5], [1.35, 0.05, 1.47], 52), at(b, [-0.8 + near, -1.5 + near * 0.6, 1.5], [1.35, 0.05, 1.47], 52)];

const story: Scene = scene({
  id: "the-interview",
  look: "An empty grey film studio",
  light: { sky: "night", haze: 0.2 },
  picture: [1920, 804],
  ground: { material: "plaster", colour: "#2a2a2c" },
  props: [wall, ...sides, ...key, ...back, ...house, ...hoops, hatch, ...egg, ...rig, ...cans, ...chairs, stand, lamp, stool, saucer, cup, handle, asks, floor, sky, spot, up, ...tape("mark-red", RX, "#d8302a"), ...tape("mark-blue", -1.3, "#2a5fd8")],
  cast: [red, blue],
  shots: cut(
    { ...two, id: "opens", until: 2.4, size: "full", lens: 32, path: [at(0, [-0.5, -7.2, 0.8], [0, 0, 1.55], 32), at(2.4, [0, -6.2, 1.0], [0, 0, 1.5], 34)] },
    { of: blue, id: "remembers", until: 4.8, size: "medium close", lens: 52, path: onBlue(2.4, 4.8) },
    { of: red, id: "nobody-asks", until: 8.3, size: "medium close", lens: 52, path: onRed(4.8, 8.3) },
    { of: blue, id: "corridor", until: 9.7, size: "medium close", lens: 52, path: onBlue(8.3, 9.7, 0.2) },
    { of: red, id: "a-ship", until: 11.9, size: "medium close", lens: 52, path: onRed(9.7, 11.9, 0.15) },
    { of: red, id: "the-house", until: 15.1, size: "medium close", lens: 44, path: [at(11.9, [-0.6, -2.3, 1.35], [1.3, 0.3, 1.62], 44), at(15.1, [-0.25, -1.5, 1.42], [1.33, 0.2, 1.54], 50)] },
    { of: red, id: "how-many", until: 18.0, size: "close", lens: 52, path: onRed(15.1, 18, 0.35) },
    { of: blue, id: "all-morning", until: 19.4, size: "close", lens: 52, path: onBlue(18, 19.4, 0.35) },
    { of: red, id: "died-for-them", until: 23.1, size: "close", lens: 52, path: onRed(19.4, 23.1, 0.45) },
    { ...two, id: "last", until: 28.9, size: "full", lens: 34, path: [at(23.1, [0.1, -8.4, 1.5], [0.1, 0, 1.55], 33), at(27.4, [0.1, -7.8, 1.6], [0.1, 0, 1.4], 33), at(28.9, [0.15, -7.1, 1.7], [0.15, 0, 1.25], 33)] },
    { of: blue, id: "next", until: 31.4, size: "medium close", lens: 52, path: [at(28.9, [0.6, -1.95, 1.58], [-1.3, 0.05, 1.58], 48), at(31.4, [0.45, -1.8, 1.58], [-1.3, 0.05, 1.58], 48)] },
    { of: red, id: "you", until: 35.4, size: "medium close", lens: 48, path: [at(31.4, [0.22, -3.1, 1.5], [STEP, 0, 1.38], 44), at(35.4, [0.25, -1.9, 1.52], [STEP, 0, 1.45], 48)] },
  ),
  sounds: [sound("an empty studio hums", { start: 0, level: "bed", like: ["hum"] })],
});
export default story;
