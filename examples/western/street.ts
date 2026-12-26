import { type actor, part, prop } from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

type Prop = ReturnType<typeof prop>;

/** A wooden house on the street: its walls, the board that stands over them, and a porch on two posts. */
function house(id: string, [x, y]: [number, number], wide: number, high: number, colour: string): Prop[] {
  const inward = x < 0 ? 1 : -1;
  const porch = x + inward * 3;
  return [
    prop(id, { at: [x, y], size: [4, wide, high], material: "wood", colour, look: "A sun-bleached timber house" }),
    prop(`${id}-front`, {
      at: [x + inward * 2.05, y],
      size: [0.12, wide * 0.86, 1.3],
      lift: high - 0.3,
      material: "wood",
      colour,
    }),
    prop(`${id}-porch`, { at: [porch, y], size: [2, wide, 0.12], lift: 2.5, material: "wood", colour: "#6d5138" }),
    prop(`${id}-floor`, { at: [porch, y], size: [2, wide, 0.18], material: "wood", colour: "#7c6046" }),
    ...[-1, 1].map((end) =>
      prop(`${id}-${end < 0 ? "near" : "far"}-post`, {
        at: [porch + inward * 0.85, y + end * (wide / 2 - 0.25)],
        size: [0.14, 0.14, 2.5],
        material: "wood",
        colour: "#5b4330",
      }),
    ),
    prop(`${id}-door`, {
      at: [x + inward * 2.02, y],
      size: [0.1, 1.1, 2.1],
      lift: 0.18,
      material: "wood",
      colour: "#3f2d20",
    }),
  ];
}

/** A street of wooden houses, with a church and a water tower at its end. */
export const street: Prop[] = [
  ...house("saloon", [-7.4, 4], 7, 4.6, "#9a6b45"),
  ...house("store", [-7.4, 12.4], 6.4, 3.8, "#80735f"),
  ...house("bank", [7.4, 2.2], 6.2, 4.2, "#8c5a40"),
  ...house("hotel", [7.4, 10.6], 8, 5.2, "#a08058"),
  ...house("stable", [-7.4, -5], 8, 4.4, "#7d5a3c"),
  ...house("sheriff", [7.4, -5.8], 6.6, 3.9, "#93785a"),
  prop("mesa", { at: [-9, -52], size: [18, 12, 8], material: "stone", colour: "#a5623c", look: "A red mesa" }),
  prop("mesa-two", { at: [17, -60], size: [10, 10, 11], material: "stone", colour: "#9a5a38", look: "A red mesa" }),
  prop("tower-tank", { at: [-3.4, 24], size: [3.4, 3.4, 2.8], lift: 5, shape: "cylinder", material: "wood" }),
  prop("tower-roof", { at: [-3.4, 24], size: [3.9, 3.9, 1.3], lift: 7.8, shape: "cone", material: "wood" }),
  prop("tower-legs", { at: [-3.4, 24], size: [2, 2, 5], material: "wood", colour: "#4c3828" }),
  prop("church", { at: [4.6, 27], size: [5, 6, 5], material: "plaster", look: "A white timber church" }),
  prop("steeple", { at: [4.6, 25], size: [1.9, 1.9, 9], material: "plaster" }),
  prop("spire", { at: [4.6, 25], size: [2.3, 2.3, 3], lift: 9, shape: "cone", material: "tiles" }),
  prop("barrel", { at: [-3.3, 7.9], size: [0.6, 0.6, 0.9], shape: "cylinder", material: "wood" }),
  prop("barrel-two", { at: [-3.4, 8.7], size: [0.6, 0.6, 0.9], shape: "cylinder", material: "wood" }),
  prop("crate", { at: [3.3, 5.8], size: [0.9, 0.9, 0.8], facing: 20, material: "wood" }),
  prop("trough", { at: [3.1, -1.6], size: [0.8, 2.2, 0.6], material: "wood" }),
];

/** A wide hat, which goes along with a head. */
export const hat = (who: ReturnType<typeof actor>, colour: string): Prop[] => [
  part(who, "brim", {
    spot: "head",
    at: [0, 0],
    lift: 0.12,
    size: [0.36, 0.4, 0.025],
    shape: "cylinder",
    material: "cloth",
    colour,
  }),
  part(who, "crown", {
    spot: "head",
    at: [0, 0],
    lift: 0.14,
    size: [0.2, 0.23, 0.12],
    shape: "cylinder",
    material: "cloth",
    colour,
  }),
];

/** Who the two people are. */
export const looks = {
  ruth: {
    height: 1.74,
    look: "A bounty hunter of about forty, sun-worn, long duster coat",
    wears: { cut: "coat", top: "#8e3524", legs: "#2c2622", hair: "#2a1a12", head: "long" },
  },
  cole: {
    height: 1.86,
    look: "An outlaw of about thirty in a blue coat",
    wears: { cut: "coat", top: "#34508a", legs: "#1b1d22", hair: "#16110d" },
  },
} as const;
