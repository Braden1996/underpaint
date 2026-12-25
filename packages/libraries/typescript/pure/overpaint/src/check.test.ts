import { expect, test } from "bun:test";

import {
  captions,
  check,
  type Film,
  letter,
  type Layer,
  note,
  overlay,
  pagesOf,
  panel,
  type Rule,
  said,
  title,
  type Word,
} from "./index.ts";

const FILM: Film = { size: [1920, 1080], seconds: 20 };

/** Words that follow each other with a pause between two sentences. */
const VOICE: readonly Word[] = [
  { word: "The", start: 1, end: 1.2 },
  { word: "wall", start: 1.2, end: 1.6 },
  { word: "falls.", start: 1.6, end: 2.2 },
  { word: "I", start: 3, end: 3.1 },
  { word: "stand", start: 3.1, end: 3.5 },
  { word: "still.", start: 3.5, end: 4 },
];

const code = (more: Partial<Parameters<typeof panel>[1]> = {}): Layer =>
  panel("house.ts", {
    place: "middle left",
    width: 1000,
    code: [{ at: 5, lines: ["const wall = 1.45;"] }],
    foot: [{ at: 6, tone: "error", says: "Red is inside the wall", about: "1.45" }],
    until: 12,
    ...more,
  });

const rules = (film: Partial<Film>, ...layers: readonly Layer[]): readonly Rule[] =>
  check(overlay({ ...FILM, ...film }, ...layers)).map(({ rule }) => rule);

test("a good overlay is quiet", () => {
  const all = [
    title("Nevada", { at: 0, until: 4, under: "Dawn" }),
    code(),
    captions([]),
    note("The wall weighs two tonnes.", { at: 13, until: 17 }),
  ];
  expect(rules({ cuts: [2.5, 12.5] }, ...all)).toEqual([]);
  expect(rules({ cuts: [2.6] }, captions(VOICE, { wall: "danger" }))).toEqual([]);
});

test("a cut on a word is named with the nearest pause", () => {
  const [found] = check(overlay({ ...FILM, cuts: [1.9] }, captions(VOICE)));
  expect(found).toMatchObject({ rule: "cut-word", at: 1.9, severity: "error", fix: "cut at 2.2 s" });
});

test("times that cannot be right are found", () => {
  expect(rules({}, title("Nevada", { at: 4, until: 3 }))).toEqual(["never-up"]);
  expect(rules({}, title("Nevada", { at: 18, until: 23 }))).toEqual(["after-film"]);
  expect(rules({}, note("A sentence that nobody can read in one second.", { at: 1, until: 2 }))).toEqual(["too-fast"]);
  expect(rules({ cuts: [3] }, title("Nevada", { at: 2.9, until: 8 }))).toEqual(["flash"]);
});

test("a panel has to stand in the picture, and its lines in the panel", () => {
  expect(rules({}, code({ place: [1200, 400] }))).toEqual(["out-of-picture"]);
  expect(rules({}, code({ place: (time) => [900 - time * 90, 400] }))).toEqual(["out-of-picture"]);
  expect(rules({}, code({ width: 300 }))).toEqual(["too-long"]);
  expect(rules({}, code({ foot: [{ at: 6, tone: "error", says: "no", about: "1.54" }] }))).toEqual(["about-nothing"]);
  expect(rules({}, code({ foot: [6, 5.5].map((at) => ({ at, tone: "good", says: "yes" })) }))).toEqual([
    "out-of-order",
  ]);
});

test("two things in one place at one time are found", () => {
  expect(rules({}, title("Nevada", { at: 5, until: 9 }), code({ place: "bottom left" }))).toEqual(["covers"]);
  expect(rules({}, title("Nevada", { at: 0, until: 4 }), code({ place: "bottom left" }))).toEqual([]);
});

test("a letter follows the recording, and says the word that the camera flies through", () => {
  const read = letter(["The wall falls.", "I stand still."], {
    at: 0.5,
    voice: VOICE,
    ending: "dive",
    through: "wall",
  });
  expect(read.paragraphs.map((words) => words.length)).toEqual([3, 3]);
  expect(read.until).toBeCloseTo(6.9);
  expect(rules({}, read)).toEqual([]);
  expect(rules({}, { ...read, through: "door" })).toEqual(["not-said"]);
  expect(() => letter(["The door falls."], { at: 0.5, voice: VOICE })).toThrow('does not say "door"');
});

test("a line of the recording gives its seconds", () => {
  expect(said(VOICE, "i stand still")).toMatchObject({ start: 3, end: 4 });
  expect(() => said(VOICE, "I fall")).toThrow('nobody says "I fall"');
});

test("a long sentence goes on pages of about the same length", () => {
  const words = "He is standing one step too close."
    .split(" ")
    .map((word, index): Word => ({ word, start: index, end: index + 0.9 }));
  const pages = pagesOf(words, { size: [1080, 1920], seconds: 9 });
  expect(pages.map((page) => page.words.map(({ word }) => word).join(" "))).toEqual([
    "He is standing one",
    "step too close.",
  ]);
});
