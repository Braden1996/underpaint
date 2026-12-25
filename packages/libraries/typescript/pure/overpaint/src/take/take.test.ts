import { describe, expect, test } from "bun:test";

import { type Found, type Picture, shoot, type TakeFinding } from "./shoot.ts";
import { type Action, button, look, press, rest, type Setting, take, type Target, write } from "./take.ts";

const RATE = 60;
const save: Target = button("Save");
const setting = {
  page: "page",
  ready: save,
  rate: RATE,
  formats: [
    { name: "wide", size: [1600, 1000], margin: 50 },
    { name: "tall", size: [1080, 1350], margin: 50, whole: { at: save, fill: 0.2 }, closer: 1.2 },
  ],
} as const;

const there: Found = { count: 1, area: { left: 200, top: 100, width: 300, height: 200 } };

/** Plays a take on a page where everything is in one place. */
async function shot(
  more: Partial<Setting>,
  actions: readonly Action[],
  found: Found = there,
): Promise<{ readonly pictures: readonly Picture[]; readonly told: readonly TakeFinding[] }> {
  const told: TakeFinding[] = [];
  const pictures = await Array.fromAsync(
    shoot(take({ ...setting, ...more }, ...actions), {
      find: () => Promise.resolve(found),
      tell: (finding) => {
        told.push(finding);
      },
    }),
  );
  return { pictures, told };
}

const widths = (pictures: readonly Picture[], format: number): readonly number[] =>
  pictures.map(({ moments }) => moments.at(0)?.views.at(format)?.width ?? 0);

/** The largest step from one number to the next. */
const jump = (values: readonly number[]): number =>
  Math.max(...values.slice(1).map((value, index) => Math.abs(value - (values.at(index) ?? 0))));

describe("a take", () => {
  test("goes to the middle of a button, and presses it once it is there", async () => {
    const { pictures, told } = await shot({}, [press(save)]);
    const down = pictures.find(({ acts }) => acts.some(({ kind }) => kind === "down"));
    expect(down?.moments.at(0)?.hand).toEqual([350, 200]);
    expect(pictures.at(0)?.moments.at(0)?.hand).not.toEqual([350, 200]);
    expect(pictures.flatMap(({ acts }) => acts.map(({ kind }) => kind))).toEqual(["down", "up"]);
    expect(told).toEqual([]);
  });

  test("moves its hand and its cameras without a jump", async () => {
    const { pictures } = await shot({}, [look(save, { fill: 0.4 }), press(save), rest(1.5)]);
    expect(jump(pictures.map(({ moments }) => moments.at(0)?.hand[0] ?? 0))).toBeLessThan(30);
    expect(jump(widths(pictures, 0))).toBeLessThan(35);
    // The button is 200 pixels high, and they are to fill 0.4 of a picture that is 1.6 times as wide as high.
    expect(widths(pictures, 0).at(-1)).toBeCloseTo((200 * 1.6) / 0.4, 0);
  });

  test("ends where it began, so that it can go round", async () => {
    const { pictures } = await shot({ loops: true }, [look(save), press(save), rest(0.5)]);
    const [first, last] = [pictures.at(0), pictures.at(-1)];
    expect(last?.closes).toBeCloseTo(1, 1);
    expect(last?.moments.at(0)?.hand[0]).toBeCloseTo(first?.moments.at(0)?.hand[0] ?? 0, 0);
    for (const format of [0, 1]) {
      const all = widths(pictures, format);
      expect(Math.abs((all.at(-1) ?? 0) - (all.at(0) ?? 0))).toBeLessThan(3);
    }
  });

  test("comes closer for a phone, and begins with what that format shows of the whole", async () => {
    const { pictures } = await shot({}, [rest(0.1)]);
    expect(widths(pictures, 0).at(0)).toBe(1600);
    expect(widths(pictures, 1).at(0)).toBeLessThan(1080);
  });

  test("writes letter by letter, in the same rhythm each time", async () => {
    const [once, again] = await Promise.all([shot({}, [write("Mara")]), shot({}, [write("Mara")])]);
    const letters = once.pictures.flatMap(({ acts }) => acts);
    expect(letters).toHaveLength(4);
    expect(again.pictures).toEqual(once.pictures);
  });
});

const rules = (told: readonly TakeFinding[]): readonly string[] => told.map(({ rule }) => rule);

describe("the check of a take", () => {
  const wide = { formats: [setting.formats[0]] };

  test("says when something is not there, and goes on", async () => {
    const { told, pictures } = await shot(wide, [press(save), rest(1)], { count: 0 });
    expect(rules(told)).toEqual(["not-there"]);
    expect(pictures).toHaveLength(RATE);
  });

  test("says when a press would not reach a button, or could mean several", async () => {
    const { told } = await shot(wide, [press(save)], { ...there, count: 2, under: "a menu" });
    expect(rules(told)).toEqual(["several", "covered"]);
  });

  test("says when a look comes too early, or closer than the window has pixels", async () => {
    const { told } = await shot(wide, [look(save, { fill: 4 }), rest(0.2), look("all")]);
    expect(rules(told)).toEqual(["not-close", "restless"]);
  });

  test("says when a format can't be a film", async () => {
    const { told } = await shot({ formats: [{ name: "odd", size: [900, 1125], margin: 0 }] }, [rest(0.1)]);
    expect(rules(told)).toEqual(["odd-size"]);
  });
});
