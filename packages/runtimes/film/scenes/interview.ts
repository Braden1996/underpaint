import type { Scene } from "./schema.ts";
import { actor, cut, prop, scene, sound } from "./underpaint.ts";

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
  tube("tube-red", 2.15, 1.5, 2.9, "#ff2a1c", 0.7), tube("tube-blue", -2.15, 1.5, 2.9, "#2456ff", 0.95),
  tube("tube-red-2", 4.1, 5.2, 3.4, "#ff2a1c", 0.75), tube("tube-blue-2", -4.1, 5.2, 3.4, "#2456ff", 1.0),
  prop("moon", { at: [0.3, 11.5], lift: 0.6, size: [5.6, 0.3, 5.6], shape: "block", guide: [], colour: "#1b1b1d" }),
];
// The house front that falls, still on its props.
const house = [
  prop("flat-l", { at: [2.05, 7.2], size: [1.5, 0.12, 4.6], colour: "#6a6a69" }), prop("flat-r", { at: [5.25, 7.2], size: [1.7, 0.12, 4.6], colour: "#6a6a69" }),
  prop("flat-t", { at: [3.6, 7.2], lift: 3.5, size: [1.62, 0.12, 1.1], colour: "#6a6a69" }), prop("flat-m", { at: [3.6, 7.2], size: [1.62, 0.12, 2.1], colour: "#6a6a69" }),
  prop("window-light", { at: [3.6, 8.1], lift: 2.2, size: [0.3, 0.2, 0.9], colour: "#ffb060", ...g("#ffa24a", 0.8) }),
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
const stand = prop("lamp-stand", { at: [2.6, 0.7], size: [0.05, 0.05, 2.1], shape: "cylinder", material: "metal", look: "A light stand" });
const lamp = prop("lamp", { at: [2.6, 0.65], lift: 2.05, size: [0.62, 0.3, 0.5], facing: 215, material: "metal", look: "A studio lamp" });
const chairs = [-1, 1].flatMap((s) => [prop(`seat${s}`, { at: [s * 1.75, 0.7], lift: 0.62, size: [0.52, 0.42, 0.05], facing: s * 20, material: "cloth", colour: s > 0 ? "#7d1a14" : "#1a3180" }), prop(`rest${s}`, { at: [s * 1.82, 0.93], lift: 0.95, size: [0.52, 0.05, 0.22], facing: s * 20, material: "cloth", colour: s > 0 ? "#7d1a14" : "#1a3180" }),
  ...[[-0.22, -0.18], [0.22, -0.18], [-0.22, 0.2], [0.22, 0.2]].map(([x, y], i) => prop(`leg${s}${i}`, { at: [s * 1.75 + x!, 0.7 + y!], size: [0.04, 0.04, i > 1 ? 1.15 : 0.62], material: "wood", colour: "#8a6a48" }))]);
const stool = prop("stool", { at: [0, 0.12], size: [0.3, 0.3, 0.9], shape: "cylinder", colour: "#c4c4c1", look: "A tall stool" });
const saucer = prop("saucer", { at: [0, 0.12], lift: 0.9, size: [0.17, 0.17, 0.014], shape: "cylinder", colour: "#f2f2ef" });
const cup = prop("cup", { at: [0, 0.12], lift: 0.914, size: [0.085, 0.085, 0.075], shape: "cylinder", colour: "#f7f7f4", look: "A cup of tea nobody has touched" });
const handle = prop("handle", { at: [0.055, 0.12], lift: 0.93, size: [0.04, 0.014, 0.045], colour: "#f7f7f4" });
const asks = prop("asks", { guide: [], at: [0.25, -4.2], lift: 1.55, size: [0.05, 0.05, 0.05] });
const floor = prop("floor", { guide: [], at: [0.95, -0.8], size: [0.04, 0.04, 0.01] });
const sky = prop("sky", { guide: [], at: [1.4, -2.2], lift: 2.7, size: [0.04, 0.04, 0.04] });

const blue = actor("blue", { height: 1.84, at: [-0.56, 0], facing: 176, look: "A stand-in, one plain blue shape" });
const red = actor("red", { height: 1.7, at: [0.56, 0], facing: 184, look: "A stand-in, one plain red shape" });
// "I do all my own stunts." / "You haven't got any arms." / "Which makes it harder."
red.look(asks); blue.look(asks);
blue.at(1.5).look(red); red.at(3.5).look(blue).at(4.1).look(asks); blue.at(5.4).look(asks);
// "The horse was an egg." / "He was a professional." / "They did give us arms, once." / "Oh, don't."
red.at(6).look(sky).at(7.7).look(blue).at(9.0).look(asks);
blue.at(6.2).look(asks).at(8.0).look(red).at(9.9).look(asks).at(12.2).look(red);
red.at(11.4).look(blue).at(12.7).look(floor).at(13.8).look(blue);
// "Like a deckchair!"
blue.at(14.3).look(red); red.at(15.5).look(asks); blue.at(15.9).look(asks);
// "That's my mark she's on." / "Ooh, she's good, though." / "She's fine."
red.at(16.6).look(lamp).at(17.4).look(asks); blue.at(17.0).look(lamp).at(19.9).look(asks);
red.at(19.2).look(blue).at(21.0).look(floor).at(22.4).look(asks); blue.at(21.2).look(red);
// "Cup of tea?" / "With what?"
blue.at(23.3).look(red).at(24.0).look(cup); red.at(23.8).look(blue).at(24.5).look(cup).at(25.7).look(asks); blue.at(26.3).look(asks);

type V = [number, number, number];
const at = (time: number, eye: V, look: V, lens: number) => ({ time, eye, at: look, lens });
const two = { of: red, toward: blue } as const;
const pair = (a: number, b: number) => [at(a, [0, -4.4, 1.5], [0, 0, 1.4], 50), at(b, [0, -4.25, 1.5], [0, 0, 1.4], 50)];
const redOne = (a: number, b: number, near = 0) => [at(a, [0.02, -2.75 + near, 1.55], [0.4, 0, 1.5], 58), at(b, [0.05, -2.6 + near, 1.55], [0.4, 0, 1.5], 58)];
const blueOne = (a: number, b: number, near = 0) => [at(a, [0.08, -2.75 + near, 1.6], [-0.4, 0, 1.63], 58), at(b, [0.05, -2.6 + near, 1.6], [-0.4, 0, 1.63], 58)];

const story: Scene = scene({
  id: "the-interview",
  look: "An empty grey film studio",
  light: { sky: "night", haze: 0.2 },
  picture: [1920, 804],
  ground: { material: "plaster", colour: "#2a2a2c" },
  props: [wall, ...key, ...back, ...house, ...hoops, hatch, ...egg, ...rig, ...cans, ...chairs, stand, lamp, stool, saucer, cup, handle, asks, floor, sky, ...tape("mark-red", 0.56, "#d8302a"), ...tape("mark-blue", -0.56, "#2a5fd8")],
  cast: [red, blue],
  shots: cut(
    { ...two, id: "stunts", until: 2.3, size: "full", lens: 34, path: [at(0, [-0.5, -6.6, 0.95], [0, 0, 1.55], 34), at(2.3, [0.1, -5.5, 1.1], [0, 0, 1.5], 38)] },
    { of: blue, id: "no-arms", until: 4.2, size: "medium close", lens: 58, path: blueOne(2.3, 4.2) },
    { of: red, id: "harder", until: 6, size: "medium close", lens: 58, path: redOne(4.2, 6, 0.2) },
    { of: blue, id: "egg", until: 8.1, size: "medium close", lens: 58, path: blueOne(6, 8.1) },
    { of: red, id: "professional", until: 10.2, size: "close", lens: 58, path: redOne(8.1, 10.2, 0.45) },
    { ...two, id: "arms-once", until: 12.7, size: "medium", lens: 50, path: pair(10.2, 12.7) },
    { of: red, id: "dont", until: 14.2, size: "medium close", lens: 58, path: redOne(12.7, 14.2) },
    { ...two, id: "deckchair", until: 16.6, size: "medium", lens: 50, path: pair(14.2, 16.6) },
    { of: red, id: "my-mark", until: 18.8, size: "medium close", lens: 58, path: redOne(16.6, 18.8) },
    { of: blue, id: "good", until: 21, size: "medium close", lens: 58, path: blueOne(18.8, 21) },
    { of: red, id: "fine", until: 23.2, size: "close", lens: 58, path: redOne(21, 23.2, 0.5) },
    { ...two, id: "tea", until: 28, size: "full", lens: 40, path: [at(23.2, [0, -4.6, 1.35], [0, 0, 1.16], 40), at(28, [0, -4.3, 1.35], [0, 0, 1.16], 40)] },
  ),
  sounds: [sound("an empty studio hums", { start: 0, level: "bed", like: ["hum"] })],
});
export default story;
