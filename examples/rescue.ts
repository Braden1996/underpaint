/* He nearly died for the prize. All she can think about is the pasties. At 19.5 s she backs away from the edge, pulling him clear. */
import {
  between,
  camera,
  cause,
  cut,
  held,
  type Performer,
  type Place,
  prop,
  scene,
  scenery,
  shows,
} from "../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

const TOP = 12; // The stage is level with the bridge. The bottom of the shaft is at -TOP.
const stone = scenery({ material: "stone", colour: "#8a8377" });
const rock = scenery({ material: "stone", colour: "#57534c" });
const lip: Place = [0, 0];
const door: Place = [0, 10];
const bank = { from: lip, to: door, width: 13.4 };
const paving = { width: 2.8, thick: 0.45 };
const tunnel = { width: paving.width, top: 3.6, sill: -paving.thick };
const waterfall = "Black rock with a thin waterfall";
const exit = { width: 2.8, top: 3.4 };
const sun = { guide: [], colour: "#fff0d2", glow: { colour: "#ffe2b0", reach: 4 } };
const shaft = [
  ...rock.pair("side", { at: [0, -13], gap: bank.width, size: [0.6, 50, 30], lift: -TOP, look: "Wet black rock" }),
  ...rock.gate("far", { at: [0, -32.6], size: [14, 0.8, 30], lift: -TOP, opening: tunnel, look: waterfall }),
  ...rock.pair("mouth", { at: [0, -36], gap: tunnel.width, size: [0.6, 6, tunnel.top] }),
  rock.block("mouth-end", { at: [0, -39], size: [4, 0.4, tunnel.top] }),
  rock.block("mouth-top", { at: [0, -36], size: [4, 6, 0.4], lift: tunnel.top }),
  ...rock.floor("cavern", { ...paving, from: [0, -38.2], to: [0, -33], look: "The dark mouth of a cavern" }),
  ...stone.floor("ledge", { ...bank, thick: 1.2, look: "A ledge of worn flagstones" }),
  ...rock.floor("cliff", { ...bank, top: -1.2, thick: TOP - 1.2, look: "The sheer rock face under the ledge" }),
  ...stone.gate("gate", { at: [0, 10.4], size: [bank.width, 0.8, 9], opening: exit, look: "A stone wall" }),
  prop("daylight", { ...sun, at: [0, 11.2], size: [exit.width, 0.1, exit.top] }),
  ...stone.pair("post", { at: [0, 0.9], gap: 8.9, size: [0.5, 0.5, 1.3] }),
];

// Each slab drops as he clears it. The last one goes under his feet.
const FALL = 4.95;
const ESCAPE = 4.8;
const LANDING = FALL + 1.05;
const LIFT = 18.6;
const HAUL = 19.5;
const RELEASE = 21.1;
const CLEAR = 21.6;
const STARE = 24.3;
const SPEED = 5.6;
const RUN = (time: number) => -28.8 + SPEED * time;
const span = 32;
const slabs = stone.floor("slab", { from: [0, -span], to: lip, width: 1.9, thick: paving.thick, count: 16, gap: 0.04 });
const breaks = slabs.map((slab, i) => {
  const last = i === slabs.length - 1;
  const edge = slab.at[1] + span / slabs.length / 2;
  const drop = cause(`break-${i}`, {
    at: last ? FALL : Math.max(0.02, (edge - RUN(0)) / SPEED + 0.12),
    of: slab,
    does: last ? "The last slab drops" : "Slabs crumble behind him",
    answers: [],
  });
  slab.body = { until: drop.id, weight: 2500 };
  return drop;
});

// His hand carries the bird until it escapes. Direct only where it flies and where it walks.
const bird = held("cockerel", {
  size: [0.55, 0.9, 1.2],
  shape: "ball",
  colour: "#111114",
  look: "An enormous glossy black cockerel with a red comb",
  movedBy: "its wings",
  moves: [
    { time: FALL + 0.3, at: [0.7, 0.7], lift: 1.84 },
    { time: FALL + 0.8, at: [1.5, 3], lift: 0.7 },
    { time: LANDING, at: [1.6, 3.6], lift: 0 },
    { time: 22.9, at: [1.6, 3.6] },
    { time: 23.7, at: [1.5, 4.3] },
    { time: 24.9, at: [1.13, 3.85] },
  ],
});

// The traveller lands on his front. Only the helper walks.
const man: Performer = {
  id: "traveller",
  at: [0.3, RUN(0)],
  height: 1.82,
  facing: 0,
  look: "A heavy man with stubble, horned navy hat, striped black jacket over high black dungarees and boots",
  actions: [
    { kind: "hold", prop: bird.id, hand: "left", grip: "tuck", start: 0, end: ESCAPE },
    { kind: "walk", pace: "sprint", to: [0.3, RUN(FALL)], start: 0, end: FALL, how: "boots pounding, bird pinned" },
    { kind: "pose", pose: "hang", on: "ledge", start: FALL, end: LIFT, how: "forearms hooked over stone" },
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
    { kind: "pose", pose: "prone", start: LIFT, end: 27 },
    { kind: "act", does: "his boots scrape the rock as she pulls him clear", start: HAUL, end: CLEAR },
    { kind: "look", at: bird.id, start: STARE },
    { kind: "act", does: "lifts his face, dead serious", start: 24.5, end: 26.8 },
  ],
};
const alien: Performer = {
  id: "alien",
  at: [-0.45, 6.15],
  height: 2.2,
  facing: 180,
  look: "Very tall slender grey alien, long neck, large dark eyes, green satin dress and scarves, barefoot",
  actions: [
    { kind: "walk", pace: "run", to: [-0.08, 0.75], start: 4, end: 5.6, how: "sprints to the lip" },
    { kind: "pose", pose: "prone", on: "ledge", start: 5.6, end: LIFT, how: "slides and catches him" },
    { kind: "look", at: "traveller", start: 5.6 },
    { kind: "reach", at: "traveller", hand: "left", spot: "wrist", start: 6.15, end: RELEASE },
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
    { kind: "pose", pose: "crouch", start: LIFT, end: HAUL },
    { kind: "act", does: "plants both feet and hauls him clear, thighs shaking", start: LIFT, end: RELEASE },
    { kind: "walk", pace: "walk", to: [-0.08, 3.35], start: HAUL, end: CLEAR, how: "backwards under his weight" },
    { kind: "pose", pose: "kneel", start: 22.8, end: 27 },
    { kind: "look", at: bird.id, start: 24.9 },
  ],
};

const talk = between(man, alien, "left");
const push = camera.slowPush({ distanceRatio: 0.94 });
const shots = cut(
  {
    id: "run",
    of: man,
    until: 2.4,
    size: "full",
    lens: 24,
    move: ["lead"],
    story: "The bird pecks his hat",
  },
  { id: "depth", of: man, until: 4.2, size: "wide", lens: 20, side: "front right", angle: "high angle" },
  {
    id: "edge",
    of: man,
    until: 7.4,
    size: "wide",
    lens: 22,
    side: "back right",
    angle: "high angle",
    // Rise as he falls so we can see who catches him.
    rig: camera.rig(camera.subject(), camera.pedestal({ metres: 1, span: [0, 0.5] })),
    events: [{ time: LANDING, what: "The bird flaps and lands safely" }],
  },
  // Look down between his arms from the bird's side of the ledge.
  { id: "line", of: man, toward: bird, until: 12.6, size: "close", lens: 35, angle: "overhead", rig: push },
  talk.single(alien, { id: "pasties", until: 17.6, size: "close", lens: 32, angle: "ground level", rig: push }),
  { id: "haul", of: [alien, man], until: 23, lens: 24, angle: "high angle" },
  { id: "look", of: [alien, bird, man], until: STARE, lens: 22, story: "The bird struts up" },
  { id: "stare", of: man, toward: bird, until: 27, size: "close", lens: 18, story: "They stare. Silence" },
);

for (const shot of shots) shot.operator = "handheld";

export default scene({
  level: TOP,
  id: "rescue-pasties",
  ground: { material: "stone", colour: "#201e1b" },
  light: { sky: "dusk", sun: [10, 14], haze: 0.3 },
  look: "Wet black shaft, narrow stone bridge, hard golden sun through the doorway behind the ledge, dust, wind",
  causes: breaks,
  props: [shaft, slabs, bird],
  cast: [man, alien],
  guide: [
    shows("all", { shape: "box", blur: 0 }),
    ...["line", "pasties", "look", "stare"].map((shot) => shows("all", { shot, shape: "blob", blur: 0 })),
    shows(bird, { blur: 0 }),
  ],
  direction: [
    { kind: "cast", who: man.id, height: man.height },
    { kind: "cast", who: alien.id, height: alien.height },
    { kind: "fixed", what: bird.id, speed: 16 },
    { kind: "carry", who: man.id, what: bird.id, start: 0, end: ESCAPE, distance: 1.1 },
    { kind: "runThrough", who: "traveller", cause: "break-15" },
    { kind: "support", who: "alien", on: "ledge", start: 6.2, end: 17.5 },
    { kind: "assist", who: "traveller", by: "alien", edge: "ledge" },
    { kind: "onCamera", who: "traveller" },
    { kind: "onCamera", who: "alien" },
  ],
  shots,
});
