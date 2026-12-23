import { describe, expect, test } from "bun:test";

import { addTab, closeTab, FIRST, frontOf, goAhead, goBack, moveTab, type Place, visit } from "./places.ts";

const board: Place = { kind: "board" };
const osric: Place = { kind: "person", id: "osric" };
const wren: Place = { kind: "person", id: "wren" };

describe("a tab", () => {
  test("goes back and ahead the way it came", () => {
    const there = visit(visit(FIRST, osric), wren);
    const back = goBack(there);
    expect(frontOf(back).place).toEqual(osric);
    expect(frontOf(goAhead(back)).place).toEqual(wren);
  });

  test("does not remember the page that it is on", () => {
    expect(frontOf(visit(visit(FIRST, osric), osric)).back).toHaveLength(1);
  });

  test("forgets what lay ahead when it goes somewhere new", () => {
    const there = visit(goBack(visit(FIRST, osric)), board);
    expect(frontOf(there).ahead).toHaveLength(0);
  });
});

describe("the tabs", () => {
  test("open at the right of the one in front", () => {
    const { list, front } = addTab({ ...addTab(FIRST, osric), front: 0 }, wren);
    expect(list.map(({ place }) => place)).toEqual([{ kind: "stage" }, wren, osric]);
    expect(list.find(({ id }) => id === front)?.place).toEqual(wren);
  });

  test("hand the front to a neighbour when the one in front closes", () => {
    const two = addTab(FIRST, osric);
    expect(frontOf(closeTab(two, two.front)).place).toEqual({ kind: "stage" });
  });

  test("go where they are dragged, and the front stays the front", () => {
    const three = addTab(addTab(FIRST, osric), wren);
    const moved = moveTab(three, 2, 0);
    expect(moved.list.map(({ place }) => place)).toEqual([wren, { kind: "stage" }, osric]);
    expect(frontOf(moved).place).toEqual(wren);
  });

  test("never close altogether", () => {
    expect(closeTab(FIRST, 0)).toEqual(FIRST);
  });
});
