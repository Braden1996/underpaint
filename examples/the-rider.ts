/* The change: a road that belonged to nobody has a rider on it. Things that move and carry, and a camera on a path. */
import type { Scene } from "../packages/libraries/rust/pure/block-in-script/src/ts/schema.ts";
import {
  actor,
  beast,
  cut,
  keys,
  part,
  prop,
  scene,
  soft,
  way,
} from "../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

const PASSES = 2.4;
const END = 6;

const post = prop("post", { at: [2.3, 3.4], size: [0.16, 0.16, 2.6], material: "wood", look: "A leaning signpost" });
// The lamp hangs from an arm on the post. The rider's wind swings it, a little late.
const arm = part(post, "arm", { at: [0, 0], lift: 2.4, size: [0.08, 0.08, 0.8], tilt: [0, -90], material: "wood" });
const lamp = part(post, "lamp", {
  at: [-0.7, 0],
  lift: 2.36,
  size: [0.18, 0.18, 0.32],
  tilt: [180, 0],
  shape: "cylinder",
  material: "metal",
  glow: { colour: "#ffb45a", reach: 1.6 },
  look: "A small iron lantern",
  moves: keys(0, END, (time) => {
    const since = Math.max(0, time - PASSES - 0.15);
    return { tilt: [180 + 34 * Math.exp(-since * 0.8) * Math.sin(since * 5) * soft(since, 0, 0.3), 0] };
  }),
});

const wolf = beast("wolf", {
  way: (time) => ({ at: [0, 9.5 * (PASSES - time)], facing: 180 }),
  from: 0,
  to: END,
  tall: 1.25,
  steps: 2.6,
  colour: "#4a4640",
  mane: "#2c2a28",
  look: "A grey wolf as large as a horse",
});
const rider = actor("rider", {
  height: 1.9,
  at: [0, 0],
  facing: 0,
  on: "wolf",
  build: { head: 1, wide: 1.35 },
  look: "An orc in a red coat",
});
rider.already("ride", END, wolf.saddle).act("leans low over the neck and lets the wolf choose its own way", 3);

const film: Scene = scene({
  id: "the-rider",
  light: { sky: "dusk", sun: [250, 6], haze: 0.35 },
  ground: { material: "earth" },
  look: "A muddy road over a moor at dusk: deep wheel ruts full of rain water, heather and wet stones on both sides, a low broken wall, mist in the hollows, the last grey light behind the hills",
  props: [post, arm, lamp, ...wolf.props],
  cast: [rider],
  shots: cut({
    id: "passes",
    until: END,
    of: wolf.trunk,
    size: "wide",
    lens: 28,
    path: way(0, END, (time) => {
      // It waits beside the post, turns with the wolf, and stays looking after it.
      const past = soft(time, PASSES - 0.7, PASSES + 0.7);
      return { eye: [3.4, -1.6 - past * 0.6, 1.15], at: [1.2 - past * 1.2, 6 - past * 15, 1.3] };
    }),
  }),
  expect: [{ kind: "sees", shot: "passes", what: "wolf", least: 0.7 }],
});

export default film;
