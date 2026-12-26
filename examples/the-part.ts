import type { Scene } from "../packages/libraries/rust/pure/block-in-script/src/ts/schema.ts";
import {
  actor,
  cut,
  prop,
  room,
  scene,
  sound,
  table,
} from "../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

// The change: somebody comes in from outside, sees who is waiting, and will not be the first to speak.
// One move for every world: the stage only has what each of them has, a fire on the left, a table with a lamp, a way in on the right.

const fire = prop("fire", {
  at: [-2.3, 2.45],
  size: [1.3, 0.7, 0.7],
  facing: 160,
  material: "stone",
  look: "The low fire",
});
const desk = table("table", { at: [-0.55, 2.45], size: [1.5, 0.75, 0.76], look: "The table" });
const lamp = prop("lamp", {
  at: [-0.3, 2.45],
  lift: 0.76,
  size: [0.14, 0.14, 0.32],
  shape: "cylinder",
  glow: { colour: "#ffb45e", reach: 0.9 },
  look: "One small lamp",
});
const lens = prop("lens", { guide: [], at: [0.1, -4], lift: 1.55, size: [0.04, 0.04, 0.04] });

const red = actor("red", {
  height: 1.76,
  at: [2.5, 2.7],
  facing: 215,
  look: "The one who comes in",
  wears: { head: "long", top: "#a02a20", legs: "#2b2523", hair: "#3b2016" },
});
const blue = actor("blue", {
  height: 1.8,
  at: [-1.0, 1.15],
  facing: 330,
  look: "The one who waits",
  wears: { top: "#2a4aa8", legs: "#1d2026", hair: "#17130f" },
});
red.look(blue).at(0).go("walk", [0.55, 0.1]);
const there = red.now;
red
  .at(there + 0.2)
  .look(fire)
  .at(4.3)
  .look(lens);
blue.look(fire).at(1.3).look(red);

const story: Scene = scene({
  id: "the-part",
  look: "Set by the world",
  light: { sky: "dusk", haze: 0.1 },
  props: [room("room", [0, 0], [7.4, 6.4], { height: 3 }), fire, desk, lamp, lens],
  cast: [red, blue],
  shots: cut({
    id: "comes-in",
    of: red,
    until: 8,
    size: "medium",
    lens: 38,
    without: ["room-south"],
    path: [
      { time: 0, eye: [0.1, -2.95, 1.5], at: [0.35, 1.5, 1.2], lens: 34 },
      { time: 3, eye: [0.1, -2.75, 1.5], at: [0.2, 0.6, 1.33], lens: 36 },
      { time: 8, eye: [0.15, -2.05, 1.52], at: [0.3, 0.1, 1.42], lens: 40 },
    ],
  }),
  sounds: [sound("fire", { start: 0, level: "bed", like: ["fire"] })],
});
export default story;
