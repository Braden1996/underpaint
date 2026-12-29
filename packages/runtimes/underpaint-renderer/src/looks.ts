import type { Performer, Prop } from "@underpaint/block-in-stage/scene.ts";
import { named } from "./desk.ts";
import { paintOf } from "@underpaint/block-in-stage/paint.ts";

/** One thing that can be said about how somebody or something looks. */
export interface Trait {
  name: string;
  value?: string;
  colour?: string;
  /** It gives light. */
  shines?: boolean;
}

/** How a person or a thing looks. Both are described in the same way: in words, by their form, and by their colours. */
export interface Look {
  words: string | undefined;
  form: Trait[];
  colours: Trait[];
}

/** "1.4 m", or "7 cm" for what is small. */
const metres = (size: number): string =>
  size < 1 ? `${Number((size * 100).toFixed(1))} cm` : `${Number(size.toFixed(2))} m`;

const trait = (name: string, value: string | undefined): Trait[] => (value === undefined ? [] : [{ name, value }]);

const colour = (name: string, paint: string | undefined): Trait[] =>
  paint === undefined ? [] : [{ name, colour: paint }];

export const lookOfPerson = ({ look, height, wears = {} }: Performer, top: string): Look => ({
  words: look,
  form: [
    { name: "Height", value: metres(height) },
    ...trait("Clothes", wears.cut === undefined ? undefined : named(wears.cut)),
    ...trait("Hair or hat", wears.head === undefined ? undefined : named(wears.head)),
  ],
  colours: [
    ...colour("Top", wears.top ?? top),
    ...colour("Legs", wears.legs),
    ...colour("Hair", wears.hair),
    ...colour("Skin", wears.skin),
  ],
});

export const lookOfProp = ({ look, size, shape = "block", material, colour: paint, glow }: Prop): Look => ({
  words: look,
  form: [
    { name: "Size", value: size.map(metres).join(" × ") },
    { name: "Shape", value: named(shape) },
    ...trait("Material", material === undefined ? undefined : named(material)),
  ],
  colours: [
    { name: "Colour", colour: paintOf(material, paint) },
    ...(glow ? [{ name: "Light", colour: glow.colour, shines: true }] : []),
  ],
});
