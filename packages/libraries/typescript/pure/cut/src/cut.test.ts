import { expect, test } from "bun:test";

import {
  checkCut,
  clip,
  cut,
  type CutPlan,
  type CutRule,
  cutsOf,
  mend,
  ownSounds,
  picturesOf,
  placed,
  type Seen,
  soundOf,
} from "./index.ts";

const RATE = 10;
const PLAN: CutPlan = { size: [1280, 720], rate: RATE };

/** A take in which a bright square goes over a grey ground, one point with each picture. */
function take(first: number, count: number, more: { level?: number; loud?: number } = {}): Seen {
  const { level = 100, loud = -20 } = more;
  const pictures = Array.from({ length: count }, (_, index) => {
    const points = new Uint8Array(300).fill(level);
    return points.fill(level * 2, (first + index) * 3, (first + index) * 3 + 60);
  });
  return { size: [1280, 720], pictures, loud: Array.from({ length: count }, () => loud) };
}

const FILES: Readonly<Record<string, Seen>> = {
  a: take(0, 20),
  // Its first picture is the last one of a.
  b: take(19, 20),
  "b dark": take(19, 20, { level: 80 }),
  "b loud": take(19, 20, { loud: -8 }),
  elsewhere: take(60, 20),
  "c dark": take(40, 20, { level: 60 }),
  short: take(0, 5),
};

const rulesOf = (...film: Parameters<typeof cut>): readonly CutRule[] =>
  checkCut(cut(...film), (file) => FILES[file]).map(({ rule }) => rule);

const on = { goesOn: true };

test("a take that goes on from the one before is quiet, and shows the shared picture once", () => {
  const film = cut(PLAN, clip("a"), clip("b", on));
  expect(checkCut(film, (file) => FILES[file])).toEqual([]);
  const both = placed(film, () => 20);
  expect(both.map(({ start, first, count }) => [start, first, count])).toEqual([
    [0, 0, 20],
    [20, 1, 19],
  ]);
  expect(cutsOf(both, RATE)).toEqual([]);
});

test("what does not fit at a join is found, with what mends it", () => {
  expect(rulesOf(PLAN, clip("a"), clip("elsewhere", on))).toEqual(["leap"]);
  expect(rulesOf(PLAN, clip("a"), clip("b"))).toEqual(["shown-twice"]);
  expect(rulesOf(PLAN, clip("a"), clip("b loud", on))).toEqual(["loud-jump"]);
  expect(rulesOf(PLAN, clip("a"), clip("b loud", { ...on, louder: -12 }))).toEqual([]);
  const [dark] = checkCut(cut(PLAN, clip("a"), clip("b dark", on)), (file) => FILES[file]);
  expect(dark?.rule).toBe("other-light");
  expect(dark?.fix).toContain("light: [1.24");
  expect(rulesOf(PLAN, clip("a"), clip("b dark", { ...on, light: [1.25, 1.25, 1.25] }))).toEqual([]);
});

test("a dark clip between two that look alike is found, and a dark place is not", () => {
  expect(rulesOf(PLAN, clip("a"), clip("c dark"), clip("a"))).toEqual(["other-light"]);
  expect(rulesOf(PLAN, clip("a"), clip("c dark"), clip("c dark"))).toEqual([]);
});

test("a cut on a word breaks it, unless one recording lies under the film", () => {
  const voice = [{ word: "falls", start: 1.8, end: 2.3 }];
  const clips = [clip("a"), clip("elsewhere")];
  const severity = (plan: CutPlan): readonly string[] =>
    checkCut(cut(plan, ...clips), (file) => FILES[file]).map((one) => `${one.severity} ${one.rule}`);
  expect(severity({ ...PLAN, voice })).toEqual(["error cut-word"]);
  expect(severity({ ...PLAN, voice, sound: "voice.wav" })).toEqual(["warning cut-word"]);
  expect(rulesOf({ ...PLAN, voice, sound: "voice.wav" }, clip("a"), clip("b", on))).toEqual([]);
});

test("a file has to be there, and has to be long enough", () => {
  expect(rulesOf(PLAN, clip("gone"))).toEqual(["not-there"]);
  expect(rulesOf(PLAN, clip("a", { until: 2.5 }))).toEqual(["past-end"]);
  expect(rulesOf(PLAN, clip("a", { mends: [mend("short", { at: 0.5, until: 1.5 })] }))).toContain("past-end");
  expect(rulesOf(PLAN, clip("a", { from: -1 }))).toEqual(["past-end"]);
  expect(rulesOf(PLAN, clip("a", { mends: [mend("a", { at: 0.5, until: 1, from: -0.5 })] }))).toEqual(["past-end"]);
  // Nothing of a film goes missing in silence.
  expect(rulesOf(PLAN, clip("a", { from: 1.5, until: 1 }))).toEqual(["past-end"]);
  expect(rulesOf(PLAN, clip("a", { mends: [mend("a", { at: 3, until: 4 })] }))).toEqual(["past-end"]);
  const twice = [mend("a", { at: 0.5, until: 1, from: 0.5 }), mend("a", { at: 0.8, until: 1.5, from: 0.8 })];
  expect(rulesOf(PLAN, clip("a", { mends: twice }))).toEqual(["past-end"]);
  expect(rulesOf({ ...PLAN, size: [3840, 2160] }, clip("a"))).toEqual(["small"]);
});

test("a mended piece takes the place of the bad one, and the sound goes on", () => {
  const film = cut(PLAN, clip("a", { mends: [mend("a", { at: 0.5, until: 1, from: 0.5 })] }));
  const all = placed(film, () => 20);
  expect(all.at(0)?.pieces.map(({ first, count }) => [first, count])).toEqual([
    [0, 5],
    [5, 5],
    [10, 10],
  ]);
  expect(picturesOf(film, all).inputs).toEqual(["a", "a", "a"]);
  expect(soundOf(film, all, () => true).inputs).toEqual(["a"]);
  expect(rulesOf(PLAN, clip("a", { mends: [mend("elsewhere", { at: 0.5, until: 1 })] }))).toEqual(["leap", "leap"]);
});

test("one look lies over the whole film, and a take without sound is silent", () => {
  const film = cut({ ...PLAN, look: { warmth: 1, grain: 0.5 } }, clip("a"), clip("elsewhere"));
  const all = placed(film, () => 20);
  expect(picturesOf(film, all).filter).toContain("concat=n=2,format=gbrp,colorchannelmixer=rr=1.15:gg=1:bb=0.85,");
  expect(soundOf(film, all, (file) => file === "a").filter).toContain("anullsrc");
});

test("takes that all bring their own sound are found, and one mix for the film is quiet", () => {
  const own = (plan: Partial<CutPlan>): number =>
    ownSounds(cut({ ...PLAN, ...plan }, clip("a"), clip("elsewhere")), (file) => FILES[file]).length;
  expect([own({}), own({ sound: "voice.wav", under: -14 }), own({ sound: "night.wav" })]).toEqual([1, 1, 0]);
  expect(ownSounds(cut(PLAN, clip("a"), clip("a")), (file) => FILES[file])).toEqual([]);
});
