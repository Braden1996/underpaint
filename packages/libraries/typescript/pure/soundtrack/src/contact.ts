import type { Second } from "@underpaint/overpaint";

/** How a material sounds. */
interface Nature {
  /** Materials of one family can stand in for each other. */
  readonly family: "hard" | "metal" | "soft" | "wood" | "glass" | "body";
  /** How much of a sound a wall of it gives back, low and high, from 0 to 1. */
  readonly back: readonly [low: number, high: number];
}

export type Material =
  | "air"
  | "carpet"
  | "cloth"
  | "concrete"
  | "crystal"
  | "fur"
  | "glass"
  | "ground"
  | "leather"
  | "metal"
  | "paper"
  | "plaster"
  | "porcelain"
  | "skin"
  | "stone"
  | "tile"
  | "wood";

const NATURES: Readonly<Record<Material, Nature>> = {
  stone: { family: "hard", back: [0.98, 0.93] },
  concrete: { family: "hard", back: [0.98, 0.95] },
  tile: { family: "hard", back: [0.98, 0.97] },
  plaster: { family: "hard", back: [0.86, 0.94] },
  metal: { family: "metal", back: [0.95, 0.96] },
  wood: { family: "wood", back: [0.82, 0.9] },
  paper: { family: "wood", back: [0.8, 0.78] },
  glass: { family: "glass", back: [0.8, 0.96] },
  crystal: { family: "glass", back: [0.8, 0.96] },
  porcelain: { family: "glass", back: [0.85, 0.96] },
  carpet: { family: "soft", back: [0.9, 0.45] },
  cloth: { family: "soft", back: [0.88, 0.4] },
  leather: { family: "soft", back: [0.85, 0.6] },
  ground: { family: "soft", back: [0.7, 0.4] },
  skin: { family: "body", back: [0.8, 0.5] },
  fur: { family: "body", back: [0.8, 0.35] },
  air: { family: "soft", back: [0.05, 0.02] },
};

export const natureOf = (material: Material): Nature => NATURES[material];

export const isMaterial = (name: unknown): name is Material => typeof name === "string" && Object.hasOwn(NATURES, name);

/** Nothing in a room slides or rolls faster than this, in metres a second. Where a runner brushes a chair, a log can hold far more. */
const SLIDES = 6;

/** What a scene calls some of them. */
const ALSO: ReadonlyMap<string, Material> = new Map([
  ["brick", "stone"],
  ["cobbles", "stone"],
  ["earth", "ground"],
  ["grass", "ground"],
  ["leaves", "ground"],
  ["sand", "ground"],
  ["snow", "ground"],
  ["tiles", "tile"],
]);

const materialOf = (name: string | undefined): Material | undefined => {
  const own = name === undefined ? undefined : (ALSO.get(name) ?? name);
  return isMaterial(own) ? own : undefined;
};

const KINDS = ["hit", "step", "slide", "roll", "break"] as const;

/** Two things touch. The physics of the scene writes these down, and so does whoever finds steps in a take. */
export interface Contact {
  readonly at: Second;
  /** When it ends, for what slides or rolls. */
  readonly until?: Second;
  readonly kind: (typeof KINDS)[number];
  readonly what: string;
  /** What the moving thing is made of, and then what it touches. */
  readonly of: readonly [Material, Material];
  /** Kilograms. */
  readonly mass?: number;
  /** Metres a second, towards each other. */
  readonly speed?: number;
  readonly side?: number;
  readonly far?: number;
}

type Fields = ReadonlyMap<string, unknown>;

const numberIn = (fields: Fields, name: string): number | undefined => {
  const value = fields.get(name);
  return typeof value === "number" && Number.isFinite(value) ? value : undefined;
};

const wordIn = (fields: Fields, name: string): string | undefined => {
  const value = fields.get(name);
  return typeof value === "string" ? value : undefined;
};

/** The mass of something that hits with this energy at this speed. */
const massOf = (energy: number | undefined, speed: number | undefined): number | undefined =>
  energy === undefined || speed === undefined || speed <= 0 ? undefined : (2 * energy) / speed ** 2;

/** What is there, and nothing in the place of what is not. */
const given = <Name extends string>(name: Name, value: number | undefined): Partial<Record<Name, number>> => {
  const some: Partial<Record<Name, number>> = {};
  if (value !== undefined) {
    some[name] = value;
  }
  return some;
};

/** Reads one record of an impact log, and says what is wrong with it. */
function contactOf(value: unknown, index: number, { ground, shoe = "leather" }: Read): Contact | string {
  if (typeof value !== "object" || value === null) {
    return `record ${index} is not a contact`;
  }
  const record: Fields = new Map<string, unknown>(Object.entries(value));
  // The time that was measured in the finished take is truer than the plan.
  const at = numberIn(record, "measured") ?? numberIn(record, "time") ?? numberIn(record, "at");
  const what = wordIn(record, "what") ?? wordIn(record, "who");
  if (at === undefined || what === undefined) {
    return `record ${index} does not say what touches, or when`;
  }
  const step = wordIn(record, "kind") === "step";
  // A person has no material of their own in the log.
  const person = record.get("hitsMaterial") === null ? "skin" : ground;
  const [own, below] = [
    wordIn(record, "material") ?? (step ? shoe : undefined),
    wordIn(record, "hitsMaterial") ?? person,
  ];
  const [material, under] = [materialOf(own), materialOf(below)];
  if (material === undefined || under === undefined) {
    return `"${what}" at ${at} s is made of "${own ?? ""}" on "${below}", and one of them is not known. Known are: ${Object.keys(NATURES).join(", ")}`;
  }
  const said = wordIn(record, "kind");
  const top = said === "slide" || said === "roll" ? SLIDES : Number.POSITIVE_INFINITY;
  const measured = numberIn(record, "speed");
  const speed = measured === undefined ? undefined : Math.min(top, measured);
  const kind = KINDS.find((one) => one === said) ?? (record.get("breaks") === true ? "break" : "hit");
  return {
    at,
    kind,
    what,
    of: [material, under],
    ...given("until", numberIn(record, "end")),
    ...given("mass", numberIn(record, "mass") ?? massOf(numberIn(record, "energy"), speed)),
    ...given("speed", speed),
    ...given("side", numberIn(record, "side")),
    ...given("far", numberIn(record, "far")),
  };
}

/** What the log of a scene leaves open. */
export interface Read {
  /** What things hit when the log does not say it. */
  readonly ground: Material;
  /** What feet are made of in the steps. */
  readonly shoe?: Material;
  /** The second of the film for a second of the scene, and nothing for what no shot shows. */
  readonly film?: (scene: Second) => Second | undefined;
}

/** The records of a log, or nothing when it is no log. */
function recordsOf(log: unknown): readonly unknown[] | undefined {
  if (Array.isArray(log)) {
    return Array.from<unknown>(log);
  }
  const lists = typeof log === "object" && log !== null ? Object.entries(log) : [];
  const own = lists.filter(([name, list]) => (name === "impacts" || name === "steps") && Array.isArray(list));
  return own.length === 0 ? undefined : own.flatMap(([, list]): unknown => list);
}

/** The contacts of an impact log, as `underpaint impacts <scene> --json` writes it, or of a plain list of them. */
export function contactsOf(log: unknown, how: Read): readonly Contact[] {
  const records = recordsOf(log);
  if (records === undefined) {
    throw new TypeError("an impact log has a list of `impacts` or of `steps`");
  }
  const { film = (scene: Second): Second => scene } = how;
  const all = records.flatMap((record, index) => {
    const contact = contactOf(record, index, how);
    if (typeof contact === "string") {
      throw new TypeError(contact);
    }
    const at = film(contact.at);
    if (at === undefined) {
      return [];
    }
    const { until } = contact;
    return [{ ...contact, at, ...given("until", until === undefined ? undefined : until - contact.at + at) }];
  });
  return all.toSorted((one, two) => one.at - two.at);
}
