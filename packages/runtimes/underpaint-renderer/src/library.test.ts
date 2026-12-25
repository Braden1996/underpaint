import { expect, test } from "bun:test";

import { coverOf, type Item, type Library, missingIn, reached, stretches } from "./library.ts";

const ada: Item = {
  id: "ada",
  kind: "character",
  known: true,
  described: true,
  keep: [],
  avoid: [],
  pictures: [{ file: "face.jpg", shows: "face", chosen: true }],
  ways: [
    {
      version: "shop",
      pictures: [{ file: "try.jpg", shows: "whole" }],
      missing: ["whole", "back"],
      seconds: 4,
      names: [],
    },
    { version: "road", pictures: [], missing: ["whole"], seconds: 2, names: [] },
  ],
};

test("a chosen picture stands for somebody before a try does", () => {
  expect(coverOf(ada)?.file).toBe("face.jpg");
  expect(coverOf({ ...ada, pictures: [] })?.file).toBe("try.jpg");
  expect(missingIn(ada)).toBe(3);
});

test("scenes that share a setting stand together, and those that say nothing are left out", () => {
  const dawn = { sequence: "farewell", setting: { hour: "Dawn" } };
  const all = stretches([
    { scene: "1.ts", ...dawn },
    { scene: "2.ts", ...dawn },
    { scene: "3.ts", sequence: "farewell", setting: { hour: "Dawn", weather: "Snow" } },
    { scene: "4.ts", setting: {} },
  ]);
  expect(all.map(({ scenes }) => scenes)).toEqual([["1.ts", "2.ts"], ["3.ts"]]);
});

test("every picture of the library is found from the page", () => {
  const library: Library = {
    style: { pictures: [{ file: "style.jpg", shows: "frame" }] },
    places: [{ scene: "1.ts", setting: { pictures: [{ file: "sky.jpg", shows: "sky" }] } }],
    items: [ada],
    faults: [],
  };
  const { style, places, items } = reached(library, "./");
  expect(style.pictures?.at(0)?.file).toBe("./style.jpg");
  expect(places.at(0)?.setting.pictures?.at(0)?.file).toBe("./sky.jpg");
  expect(items.at(0)?.ways.at(0)?.pictures.at(0)?.file).toBe("./try.jpg");
});
