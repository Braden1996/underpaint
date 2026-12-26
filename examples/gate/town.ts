import { prop } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

type Prop = ReturnType<typeof prop>;

/** The gate, its two towers and the walls beside it. */
export const town: Prop[] = [
  prop("gate", {
    at: [0, 12],
    size: [3, 0.2, 2.6],
    material: "wood",
    look: "A closed double door of old oak with iron bands",
  }),
  prop("lintel", {
    at: [0, 12],
    size: [3, 0.7, 0.9],
    lift: 2.6,
    material: "stone",
    look: "A town wall of rough grey stone",
  }),
  prop("left-tower", {
    at: [-2.9, 12],
    size: [2.8, 2.8, 5.4],
    shape: "cylinder",
    material: "stone",
    look: "A town wall of rough grey stone",
  }),
  prop("right-tower", {
    at: [2.9, 12],
    size: [2.8, 2.8, 5.4],
    shape: "cylinder",
    material: "stone",
    look: "A town wall of rough grey stone",
  }),
  prop("left-roof", { at: [-2.9, 12], size: [3.4, 3.4, 2.2], lift: 5.4, shape: "cone", material: "tiles" }),
  prop("right-roof", { at: [2.9, 12], size: [3.4, 3.4, 2.2], lift: 5.4, shape: "cone", material: "tiles" }),
  prop("left-wall", {
    at: [-8.8, 12],
    size: [9.4, 0.8, 3.6],
    material: "stone",
    look: "A town wall of rough grey stone",
  }),
  prop("right-wall", {
    at: [8.8, 12],
    size: [9.4, 0.8, 3.6],
    material: "stone",
    look: "A town wall of rough grey stone",
  }),
  prop("torch", {
    at: [1.62, 10.62],
    size: [0.14, 0.14, 0.3],
    lift: 2.15,
    shape: "ball",
    glow: { colour: "#ff9a3c", reach: 1.6 },
    look: "A burning torch on the wall",
  }),
];

/** Who the two people are. */
export const looks = {
  mara: { height: 1.68, wears: { cut: "coat", head: "long", top: "#6b4a30", hair: "#2a1c14" } },
  guard: { height: 1.84, wears: { cut: "coat", head: "helmet", top: "#2c4268" } },
} as const;
