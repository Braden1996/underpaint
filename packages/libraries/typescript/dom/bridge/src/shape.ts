/** Says whether something from outside is what it should be. */
export type Check<What> = (value: unknown) => value is What;

type Of<One> = One extends Check<infer What> ? What : never;

export const text: Check<string> = (value) => typeof value === "string";
export const number: Check<number> = (value) => typeof value === "number";
export const flag: Check<boolean> = (value) => typeof value === "boolean";

export const nullable =
  <What>(fits: Check<What>): Check<What | null> =>
  (value): value is What | null =>
    value === null || fits(value);

export const exactly =
  <const Word extends string>(...words: readonly Word[]): Check<Word> =>
  (value): value is Word =>
    words.some((word) => word === value);

export const list =
  <What>(fits: Check<What>): Check<What[]> =>
  (value): value is What[] =>
    Array.isArray(value) && value.every((one) => fits(one));

export const either =
  <Ways extends readonly Check<unknown>[]>(...ways: Ways): Check<Of<Ways[number]>> =>
  (value): value is Of<Ways[number]> =>
    ways.some((fits) => fits(value));

/** A field that nobody asked for does no harm. */
export const record =
  <Fields extends Record<string, Check<unknown>>>(
    fields: Fields,
  ): Check<{ [Name in keyof Fields]: Of<Fields[Name]> }> =>
  (value): value is { [Name in keyof Fields]: Of<Fields[Name]> } => {
    if (typeof value !== "object" || value === null) return false;
    const there = new Map<string, unknown>(Object.entries(value));
    return Object.entries(fields).every(([name, fits]) => fits(there.get(name)));
  };
