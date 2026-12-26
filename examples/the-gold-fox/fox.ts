/* The change: a man who has carried a gold fox out of a mountain lets it go, because he needs both hands for her.
   He wants the fox. She wants to live, and does not ask. The moment: 15.3 s, his hand opens. */
import type { Prop, Scene } from "../../packages/libraries/rust/pure/block-in-script/src/ts/schema.ts";
import { actor, cut, keys, part, prop, scene, soft, sound, way } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

type Three = [number, number, number];
type Two = [number, number];
const END = 24;
const TOP = 12; // The bridge and the ledge are twelve metres above the bottom of the shaft. The ledge begins at 0.
// Each cause has its own second. The stone breaks because of its age, and she falls because of the stone.
const BREAK = 3.0;
const GRAB = 8.75;
const OPEN = 15.3;
const box = (id: string, x: number, y: number, size: Three, more: Partial<Prop> = {}) => prop(id, { at: [x, y] as Two, size, ...more });
const STONE = { material: "stone", colour: "#8a8377" } as const;
const DARK = { material: "stone", colour: "#57534c" } as const;

// ---- The shaft, the ledge and the way out.
const shaft = [
  ...[-1, 1].map((s) => box(`side-${s}`, s * 7, -6, [0.6, 34, 30], { ...DARK, look: "Wet black rock carved with rows of foxes" })),
  box("far-wall", 0, -19, [14, 0.6, 30], { ...DARK, look: "The far wall of the shaft with a tall dark doorway in it" }),
  box("far-door", 0, -18.66, [2.2, 0.1, 3.4], { lift: TOP, colour: "#15130f" }),
  box("ledge", 0, 5.25, [14, 9.5, 1.2], { lift: TOP - 1.2, ...STONE, look: "A broad ledge of worn, dusty flagstones" }),
  box("cliff", 0, 5.6, [14, 8.8, TOP - 1.2], { ...DARK, look: "The rock face under the ledge, straight down into the dark" }),
  ...[-1, 1].map((s) => box(`gate-${s}`, s * 4.2, 10, [5.8, 0.8, 9], { lift: TOP, ...STONE, look: "The stone wall behind the ledge, carved with foxes" })),
  box("gate-over", 0, 10, [2.8, 0.8, 5.6], { lift: TOP + 3.4, ...STONE }),
  box("daylight", 0, 10.9, [2.8, 0.1, 3.4], { lift: TOP, guide: [], colour: "#fff0d2", glow: { colour: "#ffe2b0", reach: 4 }, look: "Low golden daylight through the open doorway" }),
  ...[-1, 1].map((s) => box(`post-${s}`, s * 3.1, 0.9, [0.5, 0.5, 1.3], { lift: TOP, ...STONE, look: "A broken stone post with a carved fox on it" })),
];
// ---- Nine slabs. Each goes when its neighbour no longer holds it, from the far side to the ledge.
const goes = (i: number): number => BREAK - (8 - i) * 0.35;
const slabs = Array.from({ length: 9 }, (_, i) =>
  box(`slab-${i}`, 0, -17 + i * 2, [1.9, 1.96, 0.45], {
    lift: TOP - 0.45, ...STONE, look: "A cracked slab of the old stone bridge",
    moves: keys(goes(i) - 0.1, goes(i) + 1.7, (time) => {
      const s = Math.max(0, time - goes(i));
      return { lift: Math.max(-3, TOP - 0.45 - 4.9 * s * s), tilt: [Math.min(70, 34 * s * s * (i % 2 ? 1 : 0.6)), (i % 3 - 1) * 14 * s] as Two };
    }),
  }));

// ---- The last yard of the edge, which goes when the two are clear of it.
const LIP = 20.0;
const lip = box("edge", 0, 0.25, [3.4, 0.5, 1.2], { lift: TOP - 1.2, ...STONE, look: "The cracked broken edge of the ledge",
  moves: keys(LIP - 0.1, LIP + 1.4, (time) => { const s = Math.max(0, time - LIP); return { lift: Math.max(-3, TOP - 1.2 - 4.9 * s * s), tilt: [-26 * s * s, 5 * s] as Two }; }) });

// ---- What carries them. It leans, so that a body lies on its front (lean south) or its back (lean north) round its feet.
/** Where the feet are, and the lean of the body in degrees, for somebody whose script stopped at `own`. */
const carry = (id: string, own: number, from: number, to: number, feet: (time: number) => [number, number, number, number]): Prop =>
  prop(id, { guide: [], at: [0, 0], lift: TOP, size: [0.02, 0.02, 0.01], moves: keys(from, to, (time) => {
    const [y, up, lean, side] = feet(time), a = (lean * Math.PI) / 180;
    return { at: [side, y - own * Math.cos(a)] as Two, lift: TOP + up + own * Math.sin(a), tilt: [lean, 0] as Two };
  }, 1 / 24) });
const HANG = 1.88;
const HIS = 1.5;
const HER = -0.6;
const his = carry("his", HIS, 7.9, END, (t) => [
  HIS + 0.26 * soft(t, 8, 8.65) - 0.3 * soft(t, 17.8, 19.2) + 0.5 * soft(t, 19.6, 20.8),
  0.16 * soft(t, 8.1, 8.6) + 0.06 * soft(t, 19.4, 20.7),
  -90 * soft(t, 8, 8.65) + 42 * soft(t, 17.5, 19.2) + 138 * soft(t, 19.3, 20.7),
  -0.2 * soft(t, 19.4, 20.6),
]);
const hers = carry("hers", HER, BREAK - 0.1, END, (t) => [
  HER + 0.12 * soft(t, 3.2, 3.8) + 1.0 * soft(t, 18.35, 19.2) + 1.62 * soft(t, 19.4, 20.8),
  -Math.min(HANG, 4.9 * Math.max(0, t - BREAK - 0.12) ** 2) + (HANG + 0.12) * soft(t, 17.5, 18.5) + 0.12 * soft(t, 18.7, 19.2),
  65 * soft(t, 17.9, 18.7) + 25 * soft(t, 18.7, 19.6),
  0.2 * soft(t, 18.2, 19.2) + 0.05 * soft(t, 19.4, 20.6),
]);
const fox = prop("fox", { at: [0.24, -13.6], size: [0.17, 0.3, 0.26], shape: "ball", material: "metal", colour: "#e8b430", look: "A sitting gold fox the size of a loaf of bread, with green stone eyes",
  moves: keys(0, 17.2, (t) => {
    const y = -13.6 + 14.8 * Math.min(1, t / 2.5) + 1.2 * soft(t, 2.5, 3.1) - 0.9 * soft(t, 5.6, 7.6);
    const down = soft(t, 8, 8.65), out = soft(t, 13.6, 14.6), turned = soft(t, 3.9, 4.5);
    const x = 0.24 - 0.78 * turned - 0.16 * down;
    const held = 1.12 - 1.05 * down - 0.2 * out;
    return { at: [x, y - 0.45 * Math.sin(Math.PI * turned) + (-1.1 * down - 0.72 * out)] as Two, lift: Math.max(0.1, TOP + held - 4.9 * Math.max(0, t - OPEN) ** 2), tilt: [Math.max(0, t - OPEN) * 260, 0] as Two };
  }, 1 / 24) });

const red = actor("red", { height: 1.72, at: [0.3, -16], facing: 0, on: "hers", look: "A woman of 35, strong nose, wide cheekbones, dark brown chin-length bob, in a faded rust-red canvas jacket, a climbing harness and scuffed boots, dust on her face", wears: { top: "#a2402c", legs: "#4a4238", hair: "#7a3b1e" } });
const blue = actor("blue", { height: 1.84, at: [-0.2, -13.6], facing: 0, on: "his", look: "A lean man of 38, long face, once-broken nose, heavy brows, short black hair, in a dark blue wool jumper with torn elbows and leather gloves without fingers", wears: { top: "#24407c", legs: "#2b2c30", hair: "#14100e" } });

const run = (who: typeof red, stops: [number, number, number][]) => {
  stops.slice(1).forEach(([end, x, y], i) => {
    const start = stops[i]![0];
    who.at(start).go("run", [x, y]);
    const last = who.script().actions.at(-1)! as { end?: number };
    last.end = end;
  });
};
run(blue, [[0, -0.2, -13.6], [2.5, -0.15, 1.2], [3.1, -0.15, 2.4]]);
run(red, [[0, 0.3, -16], [3.0, 0.15, HER]]);
blue.at(0).meanwhile("sprints flat out with the gold fox clamped under his right arm like a ball", 2.2);
red.at(0).meanwhile("sprints flat out, arms pumping", 1.0);
red.at(1.15).glance("far-wall", 0.8).how("throws her whole head and shoulder round to look behind, sees the stone going, and runs harder");
red.at(3.1).meanwhile("the floor drops from under her, both arms fly up, she falls straight down, and her right hand slaps onto the broken edge and holds", 1.3);
blue.at(3.9).turn(180);
blue.at(3.9).look(red).how("hears it, stops hard on his heels and whips round, and sees nobody there");
blue.at(4.4).meanwhile("breath stops, eyes search the empty bridge and drop to four fingers on the edge", 1.2);
run(blue, [[5.6, -0.15, 2.4], [7.6, -0.15, HIS]]);
red.at(3.7).look(blue);
red.at(5.6).meanwhile("hangs by one hand over the black drop, boots kicking for a hold, face turned up to him", 2.4);
blue.at(8.0).meanwhile("throws himself flat on his chest at the edge, dust jumping, and his left hand shoots down", 0.7);
red.at(8.0).meanwhile("her fingers slide off the edge one by one, and in that instant his hand closes round her wrist and her weight jerks his arm straight", 1.6);
blue.at(9.6).meanwhile("his bare fingers slip over her dusty wrist, a little at a time, the leather creaking", 1.2);
red.at(10.8).meanwhile("looks past his face at the gold fox under his other arm, then back at him, and says nothing, her chin starting to shake", 1.6);
blue.at(12.4).meanwhile("teeth clenched, cheek against the stone, his eyes go to the fox, stay there a moment too long, come back to her, and something in his face gives way", 2.0);
blue.at(14.4).meanwhile("his right hand holds the fox at the edge, the thumb strokes it once, and the fingers open", 1.6);
blue.at(16.1).meanwhile("his empty right hand clamps onto her forearm beside the left one", 1.4);
red.at(16.2).meanwhile("her eyes follow the gold down into the dark", 1.2);
blue.at(17.5).meanwhile("hauls back with both arms, veins up in his neck, boots scraping for grip, dragging her up over the edge", 1.8);
red.at(17.5).meanwhile("gets an elbow over the edge, then a knee, and falls forward onto him", 1.8);
red.at(19.4).meanwhile("they scramble back from the edge on hands and heels, holding on to each other, as the edge itself cracks and goes", 1.7);
red.at(19.6).turn(180);
red.at(21.2).look(blue);
blue.at(21.3).look(red);
red.at(21.4).say("You dropped it.", 1.0).how("flat, out of breath, not looking away from him");
blue.at(22.6).say("I noticed.", 0.8).how("dry, still fighting for air, and one corner of his mouth goes up");
red.at(23.2).meanwhile("starts to laugh without a sound, tears cutting through the dust", 0.8);

// ---- Fourteen shots. [id, from, until, size, lens, camera at the start, what it looks at, camera and aim at the end]
type Shot = [string, number, number, string, number, Three, Three, Three, Three, string, typeof red | typeof blue | Prop];
const z = TOP;
const shots: Shot[] = [
  ["chase", 0, 1.1, "medium full", 28, [0.75, -18.4, z + 1.75], [-0.1, -11, z + 1.0], [0.6, -12.8, z + 1.5], [-0.1, -5.5, z + 1.0], "Right behind them at a dead run, low over her shoulder: the narrow bridge ahead, and the bright doorway at the end of it", red],
  ["bridge", 1.1, 2.2, "wide", 28, [1.1, 3.2, z + 0.7], [0, -8, z + 0.8], [1.0, 3.6, z + 0.7], [0, -3.5, z + 0.9], "They come straight at us, and the bridge falls away right behind her heels, slab after slab", red],
  ["boot", 2.2, 3.0, "extreme close", 50, [1.5, -0.6, z + 0.4], [0.15, -1.8, z + 0.15], [1.5, -0.4, z + 0.35], [0.15, -0.8, z + 0.12], "A boot comes down, and a crack runs through the stone under it", red],
  ["falls", 3.0, 4.2, "medium full", 35, [3.6, -2.0, z + 0.7], [0.1, -0.5, z + 0.7], [3.4, -1.9, z + 0.3], [0.1, -0.3, z - 0.35], "The slab drops out of the picture and she goes down with it, dust hanging where she was", red],
  ["turns", 4.2, 5.5, "close", 75, [-0.5, -0.4, z + 1.6], [-0.15, 2.4, z + 1.66], [-0.45, 0.0, z + 1.6], [-0.15, 2.4, z + 1.66], "Low gold light behind his head, dust between him and us", blue],
  ["over", 5.5, 8.0, "wide", 24, [0.35, 0.6, z + 2.2], [0.1, -0.7, z - 1.4], [0.3, 0.4, z + 1.8], [0.1, -0.65, z - 1.3], "Straight down over the edge: she is small above a black shaft, and pieces of the bridge are still falling", red],
  ["catch", 8.0, 9.5, "medium", 35, [2.9, -1.7, z + 0.15], [0, 0.1, z + 0.15], [2.6, -1.6, z + 0.1], [0, 0, z - 0.2], "From the side, level with the edge", red],
  ["slip", 9.5, 10.6, "extreme close", 50, [1.4, -1.5, z + 0.15], [0, -0.25, z - 0.05], [1.3, -1.4, z + 0.1], [0, -0.25, z - 0.08], "Only two hands and the broken edge", red],
  ["her", 10.6, 12.3, "close", 50, [0.62, -0.25, z + 0.8], [0.15, -0.5, z - 0.45], [0.58, -0.25, z + 0.7], [0.15, -0.5, z - 0.45], "Her face turned up into the light, the black drop far below out of focus", red],
  ["him", 12.3, 14.3, "close", 75, [0.35, -1.8, z - 0.5], [-0.15, 0.0, z + 0.15], [0.3, -1.6, z - 0.45], [-0.15, 0.0, z + 0.15], "His face over the edge, from where she hangs", blue],
  ["opens", 14.3, 16.0, "extreme close", 65, [-1.9, -1.9, z + 0.2], [-0.55, -0.25, z + 0.05], [-1.85, -1.85, z + 0.15], [-0.55, -0.25, z - 0.05], "The gold fox in his right hand over the edge. The hand opens, and it is gone", fox],
  ["down", 16.0, 17.4, "wide", 24, [-0.5, -2.2, z - 7.4], [-0.1, -0.2, z - 1.0], [-0.5, -2.2, z - 7.4], [-0.1, -0.2, z - 1.0], "From far below: the gold fox tumbles down at us, flashing, and goes past, and the two of them are small against the light", red],
  ["heaves", 17.4, 19.4, "medium full", 35, [3.3, -1.4, z + 0.6], [0, 0.1, z + 0.1], [3.2, -1.0, z + 0.9], [0, 0.8, z + 0.6], "He drags her up over the edge with both hands", red],
  ["clear", 19.4, 21.1, "full", 28, [2.6, 5.0, z + 0.9], [0, 0.9, z + 0.5], [2.4, 5.3, z + 0.8], [0, 1.8, z + 0.4], "Behind them the last yard of the edge breaks off and drops into the dark", blue],
  ["laugh", 21.1, 24, "medium close", 35, [0, 3.0, z + 1.95], [0, 3.5, z + 0.2], [0, 3.1, z + 1.7], [0, 3.5, z + 0.2], "The two of them on their backs side by side, heads together, dust coming down through gold light", red],
];
const film: Scene = scene({
  id: "fox",
  ground: { material: "stone", colour: "#201e1b" },
  light: { sky: "dusk", sun: [10, 14], haze: 0.3 },
  look: "A vast square shaft in black rock inside a mountain: a narrow stone bridge without rails, broken posts carved with foxes, hanging roots, thin waterfalls, floating dust. Low golden daylight from one tall doorway behind the ledge, cold blue gloom from far above, black below",
  props: [...shaft, lip, ...slabs, his, hers, fox],
  cast: [red, blue],
  shots: cut(...shots.map(([id, from, until, size, lens, e0, a0, e1, a1, story, of]) => ({
    id, until, of, size: size as never, lens, story, operator: "handheld" as never,
    allow: { ...(id === "boot" && { "out-of-picture": "the shot is of a boot, not of a face" }), "seems-to-float": "they lie on the ledge", "copied-pose": "they lie on the ledge" },
    path: way(from, until, (t) => { const k = soft(t, from - 0.6, until + 0.6), m = (a: Three, b: Three): Three => [0, 1, 2].map((i) => a[i]! + (b[i]! - a[i]!) * k) as Three; return { eye: m(e0, e1), at: m(a0, a1) }; }, 1 / 6),
  }))),
});
export default film;
