/* The change: the wall is the floor now. Two people hurry down a corridor of a hotel, a wolf breaks through a door behind them,
   and then gravity turns. Everything that falls has a weight and a cause, and everybody reacts after the cause and not before. */
import type { Prop, Scene } from "../packages/libraries/rust/pure/block-in-script/src/ts/schema.ts";
import {
  actor,
  asOne,
  beast,
  blur,
  cause,
  cut,
  prop,
  scene,
  soft,
  sound,
  tipping,
  way,
} from "../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

const END = 8;
const [HALF, TALL] = [2.3, 3.8];
const [SOUTH, NORTH] = [-7, 74];
const WOOD = { material: "wood", colour: "#54301c" } as const;
const GILT = { material: "metal", colour: "#b8924a" } as const;
const GLASS = { material: "plaster", colour: "#27466d" } as const;

// ---- What happens, and what follows from what. Every other second in this file is taken from here.
/** Where the wolf comes through the wall on the left. */
const DOOR = 1.6;
const burst = cause("burst", {
  at: 1.4,
  of: "wolf",
  does: "A wolf as large as a horse breaks through a closed door behind them, shoulder first",
  answers: ["mara", "tom"],
});
const halves = [-1, 1].map((side) =>
  cause(`door-goes-${side < 0 ? "south" : "north"}`, {
    later: 0,
    after: burst,
    of: side < 0 ? "door-south" : "door-north",
    does: "The door tears in two, and its halves are thrown across the corridor",
    push: [5.5, side * 1.6, 1.8],
  }),
);
const tips = cause("tips", {
  at: 4.4,
  does: "Gravity turns: the whole corridor rolls over like a barrel, and its right-hand wall becomes the floor",
  gravity: { down: [1, 0, 0], over: 1.1 },
  answers: ["mara", "tom"],
});
const turn = tipping([tips], { half: HALF, tall: TALL, to: END });

// ---- The corridor.
const long = (id: string, x: number, size: [number, number], lift: number, more: Partial<Prop>): Prop =>
  prop(id, { at: [x, (SOUTH + NORTH) / 2], size: [size[0], NORTH - SOUTH, size[1]], lift, ...more });
const pieces = (id: string, x: number, wide: number, high: number, more: Partial<Prop>): Prop[] =>
  [
    [SOUTH, DOOR - 0.65],
    [DOOR + 0.65, NORTH],
  ].map(([from = 0, to = 0], index) =>
    prop(`${id}-${index}`, { at: [x, (from + to) / 2], size: [wide, to - from, high], ...more }),
  );
const paper = { colour: "#66785f", look: "Sage green damask wallpaper with a gold pattern, a little worn" };
const panel = { ...WOOD, look: "Mahogany panelling, polished and scuffed" };
const shell = [
  long("floor", 0, [HALF * 2, 0.01], 0, { ...WOOD, colour: "#3a2517", look: "Dark parquet" }),
  long("carpet", 0, [2.1, 0.016], 0, { material: "cloth", colour: "#7c2b2b", look: "A deep red carpet runner" }),
  long("ceiling", 0, [HALF * 2, 0.1], TALL, {
    material: "plaster",
    colour: "#cfc7ae",
    look: "A plaster ceiling with coffers",
  }),
  long("right-wall", HALF + 0.05, [0.1, TALL], 0, { material: "plaster", ...paper }),
  long("right-panel", HALF - 0.02, [0.06, 0.95], 0, panel),
  ...pieces("left-wall", -HALF - 0.05, 0.1, TALL, { material: "plaster", ...paper }),
  ...pieces("left-panel", -HALF + 0.02, 0.06, 0.95, panel),
  prop("over-the-door", { at: [-HALF - 0.05, DOOR], size: [0.1, 1.3, TALL - 2.4], lift: 2.4, material: "plaster" }),
  ...[SOUTH, NORTH].map((north, index) =>
    prop(`end-${index}`, { at: [0, north], size: [HALF * 2 + 0.2, 0.1, TALL], material: "plaster", ...paper }),
  ),
  prop("dark-room", { at: [-HALF - 4, DOOR], size: [0.1, 6, 3], colour: "#8fa3b8", material: "plaster" }),
];

// ---- What is in it. A thing has a weight or it is part of the house.
/** Free from the moment that gravity turns, so nothing moves before it. */
const loose = { until: tips.id } as const;
const bay = (index: number): Prop[] => {
  const north = index * 3.4 - 5.4;
  const id = `${index}`;
  const wide = HALF - 0.34;
  const west = index % 2 === 0;
  const console = asOne(
    prop(`console-${id}`, {
      at: [-wide, north],
      size: [0.42, 1.3, 0.07],
      lift: 0.8,
      material: "stone",
      colour: "#cfc8ba",
      look: "A console table with a marble top and gilt legs",
    }),
    [-0.55, 0.55].map((off) =>
      prop(`console-${id}-leg-${off < 0 ? "a" : "b"}`, { at: [-wide, north + off], size: [0.36, 0.08, 0.8], ...GILT }),
    ),
    { ...loose, weight: 48 },
  );
  const vase = prop(`vase-${id}`, {
    at: [-wide, north - 0.35],
    size: [0.2, 0.2, 0.34],
    lift: 0.87,
    shape: "cylinder",
    ...GLASS,
    look: "A blue and white china vase",
    body: { ...loose, weight: 2, breaks: 2.5 },
  });
  const lamp = prop(`lamp-${id}`, {
    at: [-wide, north + 0.35],
    size: [0.3, 0.3, 0.5],
    lift: 0.87,
    shape: "cone",
    material: "cloth",
    colour: "#ffd9a0",
    glow: { colour: "#ffb566", reach: 1.4 },
    look: "A table lamp with a fringed shade",
    body: { ...loose, weight: 3, breaks: 5 },
  });
  const painting = (side: -1 | 1, off: number): Prop =>
    prop(`painting-${id}-${side < 0 ? "left" : "right"}`, {
      at: [side * (HALF - 0.05), north + off],
      size: [0.08, 1.2, 0.95],
      lift: 1.6,
      ...GILT,
      look: "An oil painting in a heavy gilt frame",
      ...(side < 0 && { body: { ...loose, weight: 14 } }),
    });
  const door = prop(`room-${id}`, {
    at: [HALF - 0.05, north],
    size: [0.12, 1.1, 2.3],
    ...WOOD,
    look: "A panelled mahogany door with a brass number",
  });
  const chandelier = asOne(
    prop(`chandelier-${id}`, {
      at: [0, north + 1.7],
      size: [0.95, 0.95, 0.42],
      lift: TALL - 1.1,
      shape: "ball",
      material: "metal",
      colour: "#f3e4b8",
      glow: { colour: "#ffd89a", reach: 1.8 },
      look: "A crystal chandelier with candle bulbs",
    }),
    [
      prop(`chain-${id}`, {
        at: [0, north + 1.7],
        size: [0.03, 0.03, 0.66],
        lift: TALL - 0.68,
        shape: "cylinder",
        ...GILT,
      }),
    ],
    { weight: 45, joint: { kind: "hang", long: 0.66 } },
  );
  const clear = Math.abs(north - DOOR) > 1.4;
  return [
    ...(clear && west ? [...console, vase, lamp] : []),
    ...(clear && !west ? [painting(-1, 0)] : []),
    ...(west ? [door] : [painting(1, 0.3)]),
    ...(west ? chandelier : []),
  ];
};
const furniture = Array.from({ length: 22 }, (_, index) => bay(index)).flat();

const doorHalf = (name: string, off: number): Prop =>
  prop(`door-${name}`, {
    at: [-HALF - 0.05, DOOR + off],
    size: [0.09, 0.62, 2.36],
    lift: 0.02,
    ...WOOD,
    look: "Half of a broken mahogany door",
    body: { until: burst.id, weight: 24, bounce: 0.02 },
  });
const splinters = [doorHalf("south", -0.32), doorHalf("north", 0.32)];

// The clock is what they nearly do not get past.
const clock = prop("clock", {
  at: [-HALF + 0.3, 33.9],
  size: [0.5, 0.62, 2.3],
  ...WOOD,
  colour: "#6d4227",
  look: "A long-case clock with a brass face",
  body: { ...loose, weight: 85, bounce: 0.02 },
});

// ---- The wolf. It gains on them until the furniture comes down on it.
const wolf = beast("wolf", {
  way: (time) => {
    const since = Math.max(0, time - burst.at + 0.35);
    const through = soft(since, 0, 0.75);
    const run = Math.max(0, time - burst.at - 0.15);
    const north = DOOR + 8.7 * run - 2.2 * soft(run, 0, 0.8) - 5.2 * soft(time, tips.at + 0.5, tips.at + 2);
    return {
      at: [-5.6 + 5.6 * through - 1.3 * soft(time, tips.at + 0.4, tips.at + 1.4), north],
      facing: 90 * (1 - soft(run, 0, 0.55)),
      lift: 0.35 * Math.sin(Math.PI * through),
    };
  },
  from: 0,
  to: END,
  tall: 1.35,
  steps: (time) => (time < burst.at - 0.4 ? 0 : 2.9),
  colour: "#3a3836",
  mane: "#1d1c1b",
  look: "A black wolf as large as a horse",
  does: "comes on at full gallop with its whole weight, claws tearing the carpet",
});
// Nobody rides it, so it has no saddle.
const beastly = wolf.props
  .filter((one) => one.id !== wolf.saddle.id)
  .map((one) => (one.id === wolf.trunk.id ? { ...one, on: turn.floor } : one));

// ---- The two of them. They hurry, and then they run for their lives.
const mara = actor("mara", {
  height: 1.7,
  at: [0.7, 3.6],
  facing: 0,
  on: turn.floor,
  look: "A woman of 35 in a long red gown, dark chin-length hair",
});
const tom = actor("tom", {
  height: 1.84,
  at: [-0.75, 4.4],
  facing: 0,
  on: turn.floor,
  look: "A lean man of 38 in a blue bellboy uniform",
});
mara.go("run", [0.7, 8.6]).how("the gown held up in one fist");
tom.go("run", [-0.75, 9.4]).how("half a step ahead of her");
mara.at(0.3).glance(tom, 0.9);
mara
  .reacts(burst)
  .go("sprint", [0.75, 27.4])
  .how("a dead sprint out of nowhere, knees to the waist, fists driving, body thrown forward");
tom.reacts(burst, 0.25).go("sprint", [-0.75, 28.4]).how("head down, elbows tearing back");
mara.at(burst.at + 0.3).lookBack(wolf.trunk, 0.8);
tom.at(burst.at + 1.2).lookBack(wolf.trunk, 0.8);
tom.at(3.6).glance(mara, 0.7).how("shouts at her to keep going");
mara
  .reacts(tips)
  .stumble([0.4, 33.2], 1.1)
  .how("her feet slide out to the right and she lands on the wall on one hand")
  .go("sprint", [0.4, 60])
  .how("on the wall itself, over doors and picture frames");
tom
  .reacts(tips, 0.25)
  .stumble([-0.7, 34.2], 1)
  .how("takes the panelling in three hammering steps, arms wide")
  .go("sprint", [-0.7, 61])
  .how("hurdles a table");
mara.at(6.3).lookBack(wolf.trunk, 0.7);

// ---- The cameras. The first runs ahead of them and sees what is behind. The second runs behind them and sees what is ahead.
/** How far north both of them are, from their own script, so that the camera goes along when a cause moves. */
const people = (time: number): number => {
  const ways = [mara, tom].map((one) => {
    const { at, actions = [] } = one.script();
    let north = at[1];
    for (const action of actions) {
      if (action.kind !== "walk" && action.kind !== "stunt") continue;
      const share = Math.min(1, Math.max(0, (time - action.start) / (action.end - action.start)));
      north += (action.to[1] - north) * share;
    }
    return north;
  });
  return ways.reduce((sum, one) => sum + one, 0) / ways.length;
};
/** The same, as somebody follows it who has a weight of their own. */
const followed = (time: number): number =>
  [-0.5, -0.3, -0.1, 0.1, 0.3, 0.5].reduce((sum, off) => sum + people(time + off), 0) / 6;
/** The operator runs too, and leans with the floor a moment after them. */
const lag = (time: number): number => turn.lean(time - 0.15);
/** East and up of a place beside the middle line, as the floor of that moment has it. */
const turned = (right: number, up: number, time: number): [number, number] => {
  const angle = (lag(time) * Math.PI) / 180;
  const high = up - TALL / 2;
  return [
    right * Math.cos(angle) + high * Math.sin(angle),
    TALL / 2 + high * Math.cos(angle) - right * Math.sin(angle),
  ];
};

const film: Scene = scene({
  id: "the-turn",
  ground: { material: "wood" },
  look: "A corridor of a grand old hotel at night, warm lamps and deep shadow, photoreal, 35 mm film",
  causes: [burst, ...halves, tips],
  props: [...shell, ...furniture, ...splinters, clock, ...beastly, ...turn.props],
  cast: [mara, tom],
  shots: cut(
    {
      id: "ahead-of-them",
      of: mara,
      until: 4,
      size: "full",
      lens: 24,
      operator: "handheld",
      path: way(0, 4, (time) => ({
        eye: [-0.2, followed(time) + 4.8, 1.15],
        at: [0, followed(time) - 3, 1.2],
      })),
    },
    {
      id: "behind-them",
      of: tom,
      until: END,
      size: "full",
      lens: 21,
      operator: "handheld",
      allow: {
        "crosses-line": "The cut goes from in front of them to behind them, along the corridor",
        "hidden-subject": "The wolf is in the way, between the camera and them, and that is the threat",
      },
      path: way(4, END, (time) => {
        const [east, up] = turned(0.1 + 0.6 * soft(time, tips.at + 0.6, tips.at + 1.6), 1.7, time);
        const [ahead, high] = turned(0, 1.1, time);
        return { eye: [east, followed(time) - 4.6, up], at: [ahead, followed(time) + 5, high], roll: lag(time) };
      }),
    },
  ),
  blurs: [
    blur(
      [mara, tom],
      tips.at + 0.2,
      tips.at + 1.9,
      "the floor goes out from under them, and they come down running on the wall",
      {
        amount: 0.6,
      },
    ),
    blur(
      wolf.trunk,
      burst.at - 0.3,
      burst.at + 0.9,
      "the wolf comes through the door with its shoulder and skids round after them",
      {
        amount: 0.6,
      },
    ),
    blur(
      wolf.trunk,
      tips.at,
      tips.at + 1.8,
      "the wolf loses its feet, slides across the carpet and scrambles up on the wall",
      {
        amount: 0.6,
      },
    ),
    blur("all", tips.at + 0.2, tips.at + 1.6, "the corridor rolls over, lamps, frames and tables in the air", {
      amount: 0.4,
    }),
  ],
  expect: [{ kind: "misses", what: "clock", who: "tom", least: 0.03, most: 1.2 }],
  sounds: [sound("a hotel corridor at night, a lift far away", { start: 0, level: "bed", like: ["rumble"] })],
});
export default film;
