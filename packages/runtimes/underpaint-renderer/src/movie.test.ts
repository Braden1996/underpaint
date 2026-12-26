import { describe, expect, test } from "bun:test";

import type { Desk, Key, Shot } from "./desk.ts";
import { filmed, keyAt, sceneAt, shotAt } from "./find.ts";
import { linesOf, movieOf, seenIn } from "./movie.ts";

const key = (shot: string, film: number): Key => ({
  shot,
  film,
  kind: "opening",
  why: "Opens",
  fixes: "The room",
  worth: 1,
  paint: true,
  people: [],
});

const shot = (id: string, start: number, end: number): Shot => ({
  id,
  start,
  end,
  deeds: [
    { who: "Wren", does: 'says: "Come in."', craft: "dialogue", line: "Come in.", start: start + 1, end: end + 9 },
  ],
  sights: [{ of: "wren", start: start + 1, end }],
});

/** A scene of two shots, three seconds each. */
const desk = (script: string, look: string): Desk => ({
  script,
  scene: {
    id: script.replace(".ts", ""),
    look,
    picture: [16, 9],
    props: [],
    cast: [{ id: "wren", height: 1.7, look: "A tall woman" }],
    shots: [],
  },
  sounds: [{ caption: "a knock", level: "main", like: ["knock"], start: 1, end: 1.5, read: 2.6 }],
  shots: [shot("wide", 0, 3), shot("close", 3, 6)],
  keys: [key("wide", 0.5), key("close", 4)],
  people: [{ id: "wren", guide: [1, 0, 0], top: "#ffffff" }],
  handled: [],
  air: {
    above: [0, 0, 0],
    below: [0, 0, 0],
    beam: [0, 0, 0],
    sun: [0, 0, 1],
    top: [0, 0, 0],
    low: [0, 0, 0],
    haze: 0,
    exposure: 1,
  },
  findings: [],
  shown: [],
  look: { score: 100, shots: [], gaps: [] },
  prompt: "",
  stills: ["a", "b"],
  thumbs: ["a", "b"],
  takes: [],
  pictures: [],
  portraits: [{ of: "wren", face: `${script}.png`, sheet: "portraits.json" }],
});

const movie = movieOf("Two rooms", [
  desk("01-hall.ts", "film grain; a hall"),
  desk("02-cellar.ts", "film grain; a cellar"),
]);

describe("a movie", () => {
  test("puts every scene after the one before", () => {
    expect(movie.scenes.map(({ name, start, end }) => [name, start, end])).toEqual([
      ["Hall", 0, 6],
      ["Cellar", 6, 12],
    ]);
    expect(movie.frames.map(({ key: { film } }) => film)).toEqual([0.5, 4, 6.5, 10]);
    expect(movie.scenes.flatMap(({ sounds }) => sounds.map(({ start, end, read }) => [start, end, read]))).toEqual([
      [1, 1.5, 2.6],
      [7, 7.5, 8.6],
    ]);
  });

  test("says once what all scenes share", () => {
    expect([movie.look, movie.scenes.at(1)?.own]).toEqual(["Film grain.", "A cellar."]);
  });

  test("adds up how long somebody is seen and speaks", () => {
    const wren = movie.cast.at(0);
    expect([wren?.seen, wren?.speaks, wren?.looks.length]).toEqual([8, 8, 1]);
  });

  test("shows everybody as the first scene with that look draws them", () => {
    const wren = movie.cast.at(0);
    expect(wren).toMatchObject({ name: "Wren", role: "cast" });
    expect(wren?.looks.at(0)?.drawn?.face).toBe("01-hall.ts.png");
  });

  test("ends a line with its shot", () => {
    const first = movie.scenes.at(1)?.shots.at(0);
    expect(first && linesOf(first, "Wren")).toEqual([{ start: 7, end: 9, line: "Come in." }]);
    expect(first && seenIn(first, movie.cast)).toEqual([{ id: "wren", seen: 2 }]);
  });

  test("finds what shows at a second", () => {
    const scene = sceneAt(movie, 10);
    expect([scene.number, shotAt(scene, 10).id, keyAt(scene, 9.5), filmed(scene, 1)]).toEqual([2, "close", 1, 6]);
  });
});
