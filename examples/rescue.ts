/* The change: he came out with the prize and nearly died for it, and she thinks only of the pasties. The moment: 19.5 s, on her feet, she heaves him over the edge. */
import type { Performer, Prop, Scene, Size } from "../packages/libraries/rust/pure/block-in-script/src/ts/schema.ts";
import {
  cause,
  cut,
  prop,
  scene,
  shows,
  soft,
  type Take,
  way,
} from "../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

type Three = [number, number, number];
const TOP = 12; // The bridge and the ledge are twelve metres above the bottom of the shaft. The ledge begins at 0.
const STONE = { material: "stone", colour: "#8a8377" } satisfies Pick<Prop, "material" | "colour">;
const DARK = { material: "stone", colour: "#57534c" } satisfies Pick<Prop, "material" | "colour">;

// ---- What happens. Every other second in this file is taken from here.
const SLABS = 16;
/** The last slab goes under his feet. */
const LAST = 4.95;
const breaks = Array.from({ length: SLABS }, (_, i) =>
  cause(`break-${i}`, {
    at: i === SLABS - 1 ? LAST : Math.max(0.02, (2 * i - 1.2) / 5.6 + 0.12),
    of: `slab-${i}`,
    does: i === SLABS - 1 ? "The last slab drops" : "Slabs crumble behind him",
    answers: [],
  }),
);

const box = (id: string, x: number, y: number, size: Three, more: Partial<Prop> = {}) =>
  prop(id, { at: [x, y], size, ...more });
const shaft = [
  ...[-1, 1].map((s) => box(`side-${s}`, s * 7, -13, [0.6, 50, 30], { ...DARK, look: "Wet black rock" })),
  ...[-1, 1].map((s) =>
    box(`far-${s}`, s * 4.2, -32.6, [5.6, 0.8, 30], { ...DARK, look: "Black rock with a thin waterfall" }),
  ),
  box("far-over", 0, -32.6, [2.8, 0.8, 14.4], { lift: TOP + 3.6, ...DARK }),
  box("far-under", 0, -32.6, [2.8, 0.8, TOP - 0.45], { ...DARK }),
  ...[-1, 1].map((s) => box(`mouth-${s}`, s * 1.7, -36, [0.6, 6, 3.6], { lift: TOP, ...DARK })),
  box("mouth-end", 0, -39, [4, 0.4, 3.6], { lift: TOP, ...DARK }),
  box("mouth-top", 0, -36, [4, 6, 0.4], { lift: TOP + 3.6, ...DARK }),
  box("cavern", 0, -35.6, [2.8, 5.2, 0.45], { lift: TOP - 0.45, ...DARK, look: "The dark mouth of a cavern" }),
  box("ledge", 0, 5, [13.4, 10, 1.2], { lift: TOP - 1.2, ...STONE, look: "A ledge of worn flagstones" }),
  box("cliff", 0, 5, [13.4, 10, TOP - 1.2], { ...DARK, look: "The sheer rock face under the ledge" }),
  ...[-1, 1].map((s) => box(`gate-${s}`, s * 4.05, 10.4, [5.3, 0.8, 9], { lift: TOP, ...STONE, look: "A stone wall" })),
  box("gate-over", 0, 10.4, [2.8, 0.8, 5.6], { lift: TOP + 3.4, ...STONE }),
  box("daylight", 0, 11.2, [2.8, 0.1, 3.4], {
    lift: TOP,
    guide: [],
    colour: "#fff0d2",
    glow: { colour: "#ffe2b0", reach: 4 },
  }),
  ...[-1, 1].map((s) => box(`post-${s}`, s * 4.7, 0.9, [0.5, 0.5, 1.3], { lift: TOP, ...STONE })),
];
const slabs = breaks.map((one, i) =>
  box(`slab-${i}`, 0, 1 - (SLABS - i) * 2, [1.9, 1.96, 0.45], {
    lift: TOP - 0.45,
    ...STONE,
    body: { until: one.id, weight: 2500 },
  }),
);

const floor = box("datum", 0, 0, [0.02, 0.02, 0.01], { lift: TOP, guide: [] });
const FALL = LAST;
const RUN = (time: number) => -28.8 + 5.6 * time;
const man: Performer = {
  id: "traveller",
  at: [0.3, RUN(0)],
  height: 1.82,
  on: "datum",
  facing: 0,
  look: "A heavy man with stubble, horned navy hat, striped black jacket over high black dungarees and boots",
  actions: [
    { kind: "walk", pace: "sprint", to: [0.3, RUN(FALL)], start: 0, end: FALL, how: "boots pounding, bird pinned" },
    { kind: "pose", pose: "hang", on: "ledge", start: FALL, end: 18.6, how: "forearms hooked over stone" },
    { kind: "look", at: "alien", start: 5.6 },
    { kind: "act", does: "looks up at her", start: 7.41, end: 8.3 },
    {
      kind: "say",
      to: "alien",
      line: "I was just trying to get Lindsay the biggest black cockerel in the world.",
      start: 7.55,
      end: 12.35,
      how: "breathless",
    },
    { kind: "walk", pace: "walk", to: [0.3, 2], start: 18.8, end: 21.55 },
    { kind: "pose", pose: "prone", start: 19.8, end: 27 },
    { kind: "act", does: "scrapes his boots on rock and slides clear", start: 19.1, end: 22.3 },
    { kind: "look", at: "cockerel", start: 24.3 },
    { kind: "act", does: "lifts his face, dead serious", start: 24.5, end: 26.8 },
  ],
};
const alien: Performer = {
  id: "alien",
  at: [-0.45, 6.15],
  height: 2.2,
  on: "datum",
  facing: 180,
  look: "Very tall slender grey alien, long neck, large dark eyes, green satin dress and scarves, barefoot",
  actions: [
    { kind: "walk", pace: "run", to: [-0.08, 0.75], start: 4, end: 5.6, how: "sprints to the lip" },
    { kind: "pose", pose: "prone", on: "ledge", start: 5.6, end: 17.6, how: "slides and catches him" },
    { kind: "look", at: "traveller", start: 5.6 },
    { kind: "reach", at: "traveller", hand: "left", spot: "wrist", start: 6.15, end: 19.4 },
    { kind: "act", does: "looks down at him", start: 7.5, end: 12.4 },
    { kind: "act", does: "looks straight at him", start: 12.62, end: 13.5 },
    {
      kind: "say",
      to: "traveller",
      line: "Two hundred thousand pasties are ready, with a million more well on the way.",
      start: 12.75,
      end: 17.5,
      how: "after one blink",
    },
    { kind: "pose", pose: "crouch", start: 17.7, end: 19.4 },
    { kind: "act", does: "plants both feet wide and leans back, arms straight, thighs shaking", start: 18, end: 21 },
    { kind: "walk", pace: "walk", to: [-0.81, 2.64], start: 19.5, end: 21.4, how: "backwards under his weight" },
    { kind: "pose", pose: "kneel", start: 22.8, end: 27 },
    { kind: "look", at: "cockerel", start: 24.9 },
  ],
};
type Key = [number, number, number, number];
const keys = (list: Key[]) =>
  list.map(([time, x, y, up]) => ({ time, at: [x, y] satisfies [number, number], lift: TOP + up }));
/** One size from the first second to the last. */
const bird = prop("cockerel", {
  at: [-0.4, RUN(0) + 0.2],
  lift: TOP + 0.65,
  size: [0.55, 0.9, 1.2],
  shape: "ball",
  colour: "#111114",
  look: "An enormous glossy black cockerel with a red comb",
  guide: [{ size: [0.55, 0.9, 1.2], shape: "ball", colour: "#111114" }],
  movedBy: "his arms, then its wings",
  moves: keys([
    ...Array.from({ length: 19 }, (_, i): Key => {
      const t = i * 0.25;
      return [t, -0.4 + 0.07 * Math.sin(i * 2.4), RUN(t) + 0.2, 0.65 + 0.07 * Math.sin(i * 1.7 + 1)];
    }),
    [FALL - 0.1, -0.45, RUN(FALL) + 0.1, 0.9],
    [FALL + 0.3, 0.7, 0.7, 1.84],
    [FALL + 0.8, 1.5, 3.0, 0.7],
    [FALL + 1.05, 1.6, 3.6, 0],
    [22.9, 1.6, 3.6, 0],
    [23.7, 1.5, 4.3, 0],
    [24.9, 1.13, 3.85, 0],
  ]),
});

type Shot = [string, number, number, Size, number, Three, Three, Three, Three, string, string];
const z = TOP;
const shots: Shot[] = [
  [
    "run",
    0,
    2.4,
    "full",
    24,
    [1.2, RUN(0) + 4.0, z + 0.95],
    [0.05, RUN(0), z + 1.0],
    [1.2, RUN(2.4) + 3.6, z + 0.95],
    [0.05, RUN(2.4), z + 1.0],
    "Track backwards. The bird kicks and pecks at his hat, wings pinned",
    "traveller",
  ],
  [
    "depth",
    2.4,
    4.2,
    "wide",
    20,
    [6.1, -5.2, z + 4.2],
    [0, -14.5, z - 1.6],
    [6.1, -3.4, z + 3.4],
    [0, -6.6, z - 0.6],
    "High over the drop",
    "traveller",
  ],
  [
    "edge",
    4.2,
    7.4,
    "full",
    22,
    [-5.0, -2.9, z + 1.3],
    [0.3, -1.4, z + 0.7],
    [-2.9, -1.8, z + 0.6],
    [0.25, 0.3, z + 0.1],
    "Side view",
    "traveller",
  ],
  [
    "line",
    7.4,
    12.6,
    "medium",
    25,
    [-1.28, -0.7, z + 0.15],
    [0.21, -0.22, z - 0.2],
    [-1.15, -0.6, z + 0.1],
    [0.21, -0.22, z - 0.2],
    "Eye level",
    "traveller",
  ],
  [
    "pasties",
    12.6,
    17.6,
    "close",
    32,
    [-0.89, -1.48, z + 0.43],
    [0.1, -0.29, z + 0.12],
    [-0.73, -1.4, z + 0.38],
    [0.1, -0.29, z + 0.12],
    "Past his shoulder, on her face",
    "alien",
  ],
  [
    "haul",
    17.6,
    23,
    "full",
    24,
    [-4.3, -1.7, z + 1.0],
    [0.1, 0.5, z + 0.55],
    [-4.0, 0.2, z + 1.1],
    [0.1, 1.9, z + 0.7],
    "The same side of them",
    "alien",
  ],
  [
    "look",
    23,
    27,
    "medium",
    22,
    [2.9, 1.1, z + 1.74],
    [0.04, 2.8, z + 0.85],
    [2.65, 1.22, z + 1.6],
    [0.04, 2.86, z + 0.85],
    "The bird struts up and stares. Silence",
    "traveller",
  ],
];

const film: Scene = scene({
  id: "rescue-pasties",
  ground: { material: "stone", colour: "#201e1b" },
  light: { sky: "dusk", sun: [10, 14], haze: 0.3 },
  look: "Wet black shaft, narrow stone bridge, hard golden sun through the doorway behind the ledge, dust, wind",
  causes: breaks,
  props: [...shaft, ...slabs, floor, bird],
  cast: [man, alien],
  guide: [
    shows("all", { shape: "box", blur: 0 }),
    ...["line", "pasties", "look"].map((shot) => shows("all", { shot, shape: "blob", blur: 0 })),
    shows("cockerel", { blur: 0 }),
  ],
  direction: [
    { kind: "cast", who: "traveller", height: 1.82 },
    { kind: "cast", who: "alien", height: 2.2 },
    { kind: "fixed", what: "cockerel", speed: 16 },
    { kind: "carry", who: "traveller", what: "cockerel", start: 0, end: 4.8, distance: 1.1 },
    { kind: "runThrough", who: "traveller", cause: "break-15" },
    { kind: "support", who: "alien", on: "ledge", start: 6.2, end: 17.5 },
    { kind: "assist", who: "traveller", by: "alien", edge: "ledge" },
    { kind: "onCamera", who: "traveller" },
    { kind: "onCamera", who: "alien" },
  ],
  shots: cut(
    ...shots.map<Take>(([id, from, until, size, lens, e0, a0, e1, a1, story, of]) => ({
      id,
      until,
      of,
      size,
      lens,
      story,
      events: id === "edge" ? [{ time: 5.28, what: "The bird beats its wings and lands safely" }] : [],
      operator: "handheld",
      path: way(
        from,
        until,
        (t) => {
          const k = id === "run" ? (t - from) / (until - from) : soft(t, from - 0.3, until + 0.3),
            m = (a: Three, b: Three): Three =>
              [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k] satisfies Three;
          return { eye: m(e0, e1), at: m(a0, a1) };
        },
        1 / 6,
      ),
    })),
  ),
});
export default film;
