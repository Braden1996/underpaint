import { describe, expect, test } from "bun:test";
import { type Actor, createActor } from "xstate";

import { type Cue, desk, type Likes } from "./machine.ts";
import type { Windowed } from "./places.ts";

const LIKES: Likes = {
  look: "orbit",
  dress: "animatic",
  second: { on: true, corner: "top-right", width: 300 },
  captions: true,
  follows: true,
  loud: true,
  beside: true,
  sidebar: true,
  rail: true,
  dock: { stage: true, board: false },
  hidden: new Set(),
  folded: new Set(),
  layouts: { board: "gallery", shots: "list", seen: "gallery" },
  least: 190,
};

const shot: Windowed = { kind: "shot", scene: "inn.ts", id: "door" };
const other: Windowed = { kind: "shot", scene: "inn.ts", id: "letter" };
const wren: Windowed = { kind: "person", id: "wren" };
const cup: Windowed = { kind: "prop", id: "cup" };

/** A desk that writes down what its clock was told. */
const begin = (): { actor: Actor<typeof desk>; cues: Cue[]; rests: () => number } => {
  const cues: Cue[] = [];
  let rests = 0;
  const actor = createActor(
    desk.provide({
      actions: {
        cue: (_, of) => {
          cues.push(of);
        },
        rest: () => {
          rests += 1;
        },
      },
    }),
    { input: LIKES },
  );
  actor.start();
  return { actor, cues, rests: () => rests };
};

const now = (
  actor: Actor<typeof desk>,
): { view: string; over: string; windows: readonly Windowed[]; scope: string } => {
  const { value, context } = actor.getSnapshot();
  return { view: value.view, over: value.over, windows: context.windows, scope: context.scope };
};

describe("a press on a scene or a shot", () => {
  test("goes to the stage from any view and plays only that, at once", () => {
    const { actor, cues } = begin();
    actor.send({ type: "view", view: "brief" });
    actor.send({ type: "go", place: shot });
    expect(now(actor)).toEqual({ view: "stage", over: "nothing", windows: [], scope: "shot" });
    expect(cues).toEqual([{ place: shot, fresh: true, runs: true }]);
  });

  test("closes the windows that lay over the stage", () => {
    const { actor } = begin();
    actor.send({ type: "open", place: wren });
    actor.send({ type: "go", place: { kind: "scene", scene: "inn.ts" } });
    expect(now(actor)).toEqual({ view: "stage", over: "nothing", windows: [], scope: "scene" });
  });

  test("on a key frame stands still and keeps as much of the movie round it as before", () => {
    const { actor, cues } = begin();
    actor.send({ type: "scope", scope: "scene" });
    actor.send({ type: "go", place: { kind: "key", scene: "inn.ts", at: 2 } });
    expect(now(actor).scope).toBe("scene");
    expect(cues.at(-1)?.runs).toBe(false);
  });
});

describe("the windows", () => {
  test("lie on each other and close one by one", () => {
    const { actor, cues, rests } = begin();
    for (const place of [shot, wren, cup]) actor.send({ type: "open", place });
    expect(now(actor).windows).toEqual([shot, wren, cup]);
    actor.send({ type: "close" });
    expect(now(actor).windows).toEqual([shot, wren]);
    expect(cues.at(-1)).toEqual({ place: wren, fresh: false, runs: false });
    actor.send({ type: "close" });
    actor.send({ type: "close" });
    expect(now(actor)).toEqual({ view: "stage", over: "nothing", windows: [], scope: "movie" });
    expect(rests()).toBe(3);
  });

  test("come back to the front when they are open already", () => {
    const { actor } = begin();
    for (const place of [shot, wren, cup, wren]) actor.send({ type: "open", place });
    expect(now(actor).windows).toEqual([shot, wren]);
  });

  test("show the next shot in the same window", () => {
    const { actor } = begin();
    actor.send({ type: "open", place: shot });
    actor.send({ type: "turn", place: other });
    expect(now(actor).windows).toEqual([other]);
  });

  test("lose what a change to a script took away", () => {
    const { actor } = begin();
    for (const place of [shot, wren]) actor.send({ type: "open", place });
    actor.send({ type: "changed", isThere: (place) => place !== wren });
    expect(now(actor).windows).toEqual([shot]);
    actor.send({ type: "changed", isThere: () => false });
    expect(now(actor).over).toBe("nothing");
  });

  test("cannot be closed when there are none", () => {
    const { actor, rests } = begin();
    actor.send({ type: "close" });
    expect(now(actor).over).toBe("nothing");
    expect(rests()).toBe(0);
  });
});

describe("the cinema", () => {
  test("plays the whole movie from its beginning, over nothing", () => {
    const { actor, cues } = begin();
    actor.send({ type: "go", place: shot });
    actor.send({ type: "open", place: wren });
    actor.send({ type: "cinema" });
    expect(now(actor)).toEqual({ view: "stage", over: "cinema", windows: [], scope: "movie" });
    expect(cues.at(-1)).toEqual({ place: { kind: "movie" }, fresh: true, runs: true });
  });

  test("stops when somebody leaves, and no window opens in it", () => {
    const { actor, rests } = begin();
    actor.send({ type: "view", view: "board" });
    actor.send({ type: "cinema" });
    actor.send({ type: "open", place: wren });
    expect(now(actor)).toEqual({ view: "board", over: "cinema", windows: [], scope: "movie" });
    actor.send({ type: "close" });
    expect(now(actor)).toEqual({ view: "board", over: "nothing", windows: [], scope: "movie" });
    expect(rests()).toBe(1);
  });
});

describe("a step out", () => {
  test("lets go of somebody first, and then plays more of the movie", () => {
    const { actor } = begin();
    actor.send({ type: "go", place: shot });
    actor.send({ type: "choose", id: "wren" });
    actor.send({ type: "out" });
    expect(actor.getSnapshot().context.chosen).toBeUndefined();
    expect(now(actor).scope).toBe("shot");
    actor.send({ type: "out" });
    expect(now(actor).scope).toBe("scene");
    actor.send({ type: "out" });
    actor.send({ type: "out" });
    expect(now(actor).scope).toBe("movie");
  });
});

test("the clock rests where nothing of the film is in sight", () => {
  const { actor, rests } = begin();
  actor.send({ type: "view", view: "board" });
  expect(rests()).toBe(0);
  actor.send({ type: "view", view: "brief" });
  expect(rests()).toBe(1);
});
