/* The change: she gets under the door, and what chased her does not. A run that turns corners, a glance back, a stumble and a
   slide on one hip, with a camera that runs ahead of them the whole way. */
import type { Scene } from "../packages/libraries/rust/pure/block-in-script/src/ts/schema.ts";
import {
  actor,
  beast,
  cut,
  keys,
  prop,
  scene,
  soft,
  sound,
  wall,
} from "../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

const END = 12;
const RUN = 3.4;
const CORNERS = [
  [0, -8],
  [0, 12],
  [9, 12],
  [9, 40],
] as const;

/** The place this many metres along the passage, and the bearing there. */
function along(metres: number): { at: [number, number]; facing: number } {
  const [first, second] = [20, 29];
  if (metres < first) return { at: [0, metres - 8], facing: 0 };
  if (metres < second) return { at: [metres - first, 12], facing: 90 };
  return { at: [9, 12 + metres - second], facing: 0 };
}

const stone = { material: "stone", height: 3, look: "Rough wet stone blocks with torches in iron rings" } as const;
const [start, one, two, end] = CORNERS;
const passage = [
  ...wall("west", [start[0] - 1.8, start[1]], [one[0] - 1.8, one[1] + 1.8], stone),
  ...wall("north", [one[0] - 1.8, one[1] + 1.8], [two[0] - 1.8, two[1] + 1.8], stone),
  ...wall("far-west", [two[0] - 1.8, two[1] + 1.8], [end[0] - 1.8, end[1]], stone),
  ...wall("east", [start[0] + 1.8, start[1]], [one[0] + 1.8, one[1] - 1.8], stone),
  ...wall("south", [one[0] + 1.8, one[1] - 1.8], [two[0] + 1.8, two[1] - 1.8], stone),
  ...wall("far-east", [two[0] + 1.8, two[1] - 1.8], [end[0] + 1.8, end[1]], stone),
];

const wolf = beast("wolf", {
  way: (time) => {
    const { at, facing } = along(
      Math.min(36.2, 1.8 + RUN * time - 0.9 * soft(time, 3.6, 4.3) + 1.2 * soft(time, 4.6, 7)),
    );
    return { at, facing };
  },
  from: 0,
  to: END,
  tall: 1.2,
  steps: 2.8,
  colour: "#3a3836",
  mane: "#1d1c1b",
  look: "A black wolf as large as a horse",
});

const mara = actor("mara", {
  height: 1.7,
  at: [0.5, 0.2],
  facing: 0,
  look: "A courier of about thirty, torn grey coat",
});
const tom = actor("tom", { height: 1.82, at: [-0.7, 0.4], facing: 0, look: "A guard of about forty, leather jerkin" });

mara.go("run", [0.4, 12]).how("arms high, the coat dragging behind");
const corner = mara.now;
mara.at(1.6).glance(wolf.trunk).how("because of the breath behind them; it costs half a step");
mara.at(corner).go("run", [4.6, 12.3]).stumble([6.4, 12.2]).how("on a loose stone, one hand along the wall");
mara
  .go("run", [9.2, 12.2])
  .go("run", [9.3, 19.2])
  .slide([9.1, 23])
  .how("under the falling door, still at full speed, grit and water spraying off the boots, the coat dragging behind");
const under = mara.now;
mara.pose("crouch", END - under + 1).how("on one knee, turned back to the door, breath in gulps");

tom.go("run", [-0.6, 11.6]).how("half a length ahead, one palm off the wall to push himself round the corner");
tom.go("run", [8.4, 11.6]).go("run", [8.2, 17]);
tom.glance(mara).how("over the shoulder, shouts for her to get down");
tom.go("run", [7.9, 23.8]).look(mara);

const door = prop("door", {
  at: [9, 21],
  lift: 2.6,
  size: [3.5, 0.3, 2.9],
  material: "stone",
  look: "A slab of stone in the ceiling that closes the passage",
  moves: keys(6, END, (time) => ({ lift: 2.6 * (1 - Math.min(1, Math.max(0, (time - 6.6) / 3.6)) ** 2.2) })),
});

const film: Scene = scene({
  id: "under-the-door",
  light: { sky: "dusk", sun: [200, 30], haze: 0.2 },
  ground: { material: "stone" },
  look: "A torchlit stone passage under a fortress, photoreal, 35 mm, film grain",
  props: [...passage, door, ...wolf.props],
  cast: [mara, tom],
  shots: cut({
    id: "runs",
    of: mara,
    until: END,
    size: "full",
    lens: 26,
    move: ["lead"],
    operator: "handheld",
    events: [
      {
        time: 4.4,
        what: "The wolf comes round the first corner too fast, takes the far wall with its shoulder and claws for grip",
      },
      { time: 10.2, what: "The door hits the floor in front of the wolf, and dust bursts out from under it" },
    ],
  }),
  sounds: [
    sound("a stone passage, dripping", { start: 0, level: "bed", like: ["drip", "rumble"] }),
    sound("the door slams shut", { start: 10.2, level: "peak", of: door, like: ["blast"] }),
  ],
});
export default film;
