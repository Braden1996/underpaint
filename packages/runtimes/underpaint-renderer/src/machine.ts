import type { Seat } from "@underpaint/design";
import type { Dress } from "@underpaint/block-in-stage/scene.ts";
import { assign, setup } from "xstate";

import type { Role } from "./movie.ts";
import { isSame, type Playable, type View, type Windowed } from "./places.ts";

/** How much of the movie plays, and how much of it the tracks show. */
export type Scope = "movie" | "scene" | "shot";
/** From where the stage is seen: from anywhere, from behind the film camera and along with it, or through it. */
export type Look = "orbit" | "ride" | "camera";
/** A group of tracks that can be folded into one line. */
export type Group = Role | "sounds" | "guide";
/** What a list of things looks like: pictures beside each other, or lines. */
export type Layout = "gallery" | "list";

/** How somebody likes the desk. None of it decides what is open. */
export interface Likes {
  look: Look;
  dress: Dress;
  /** The other view over the stage, and where it sticks. */
  second: Seat & { on: boolean };
  /** Whether spoken lines and sounds stand in words under the picture. */
  captions: boolean;
  /** Whether the view goes along with the film. It stops as soon as somebody turns the view. */
  follows: boolean;
  /** Whether sounds and voices are heard. */
  loud: boolean;
  /** Whether a take stands beside the stage. */
  beside: boolean;
  sidebar: boolean;
  /** The cards at the right. */
  rail: boolean;
  /** Whether the tracks are in sight, under the stage and under the storyboard. */
  dock: { stage: boolean; board: boolean };
  /** People, things and whole groups that are taken off the stage. Their tracks stay, in grey. */
  hidden: ReadonlySet<string>;
  /** The groups of tracks that are folded into one line. */
  folded: ReadonlySet<Group>;
  /** How the storyboard, the cards of shots, and the cards of people and things are laid out. */
  layouts: { board: Layout; shots: Layout; seen: Layout };
  /** The least width of a picture of the storyboard, in pixels. */
  least: number;
}

interface Context extends Likes {
  scope: Scope;
  /** The person on the stage that somebody clicked. */
  chosen: string | undefined;
  /** The windows over the desk, the one in front at the end. There are none exactly while `over` is `nothing`. */
  windows: readonly Windowed[];
}

export type Happening =
  /** Shows the whole movie in another way. */
  | { type: "view"; view: View }
  /** Goes to a scene or a shot on the stage and plays only that, or stands still at a key frame. */
  | { type: "go"; place: Playable }
  /** Goes to the stage and leaves the clock alone. */
  | { type: "watch" }
  /** Plays the whole movie on the whole screen, from its first second. */
  | { type: "cinema" }
  /** Opens a window over whatever is there. One that is open already comes to the front. */
  | { type: "open"; place: Windowed }
  /** Shows something else in the window in front. With `keeps` the clock stays at its second, if that is in it. */
  | { type: "turn"; place: Windowed; keeps?: boolean }
  /** Closes the window in front, or leaves the cinema. */
  | { type: "close" }
  /** Closes every window over this one. */
  | { type: "front"; at: number }
  | { type: "scope"; scope: Scope }
  | { type: "choose"; id: string | undefined }
  /** One step out: lets go of whom was chosen, or plays more of the movie. */
  | { type: "out" }
  | { type: "find" }
  | { type: "found" }
  | { type: "like"; change: Partial<Likes> }
  /** A script has changed, and some of what is open may be gone. */
  | { type: "changed"; isThere: (place: Windowed) => boolean };

/** What the clock has to do for a place that comes into sight. */
export interface Cue {
  place: Playable | Windowed | { kind: "movie" } | undefined;
  /** Goes to its beginning also when it is showing already. */
  fresh: boolean;
  /** Plays at once. */
  runs: boolean;
}

const WIDER: Record<Scope, Scope> = { shot: "scene", scene: "movie", movie: "movie" };

const isFilm = ({ kind }: Windowed): boolean => kind === "scene" || kind === "shot";

/** Only the types of these count. */
const TYPES: { context?: Context; events?: Happening; input?: Likes } = {};

/**
 * Every state that the desk can be in. One view of the movie is in front, over it lie windows, or the film on the whole
 * screen, or nothing, and the search is open or not. No part of the page can bring about anything that is not here, and the page draws nothing but this.
 */
export const desk = setup({
  types: TYPES,
  actions: {
    /** Sets the clock. The page says how, because the clock is hers. */
    cue: (_, _of: Cue) => undefined,
    /** Stops the clock. */
    rest: () => undefined,
    clear: assign({ windows: [] }),
  },
  guards: {
    isLast: ({ context }) => context.windows.length <= 1,
  },
}).createMachine({
  id: "desk",
  type: "parallel",
  context: ({ input }) => ({ ...input, scope: "movie", chosen: undefined, windows: [] }),
  on: {
    like: { actions: assign(({ event }) => event.change) },
    choose: { actions: assign({ chosen: ({ event }) => event.id }) },
    scope: { actions: assign({ scope: ({ event }) => event.scope }) },
    out: {
      actions: assign(({ context }) =>
        context.chosen === undefined ? { scope: WIDER[context.scope] } : { chosen: undefined },
      ),
    },
  },
  states: {
    view: {
      initial: "stage",
      on: {
        view: [
          { guard: ({ event }) => event.view === "stage", target: ".stage" },
          { guard: ({ event }) => event.view === "board", target: ".board" },
          // Nothing of the film is in sight under the next three, so it does not run on there.
          { guard: ({ event }) => event.view === "brief", target: ".brief", actions: "rest" },
          { guard: ({ event }) => event.view === "library", target: ".library", actions: "rest" },
          { guard: ({ event }) => event.view === "problems", target: ".problems", actions: "rest" },
        ],
        watch: ".stage",
        go: {
          target: ".stage",
          actions: [
            // A key frame is a moment. Whoever goes to one still wants to see as much round it as before.
            assign({
              chosen: undefined,
              scope: ({ context, event }) => (event.place.kind === "key" ? context.scope : event.place.kind),
            }),
            {
              type: "cue",
              params: ({ event: { place } }) => ({ place, fresh: true, runs: place.kind !== "key" }),
            },
          ],
        },
      },
      states: { stage: {}, board: {}, brief: {}, library: {}, problems: {} },
    },
    over: {
      initial: "nothing",
      on: {
        open: {
          target: ".windows",
          actions: [
            assign({
              windows: ({ context: { windows }, event: { place } }) => {
                const at = windows.findIndex((one) => isSame(one, place));
                return at < 0 ? [...windows, place] : windows.slice(0, at + 1);
              },
            }),
            { type: "cue", params: ({ event: { place } }) => ({ place, fresh: isFilm(place), runs: isFilm(place) }) },
          ],
        },
        cinema: {
          target: ".cinema",
          actions: [
            "clear",
            assign({ scope: "movie", chosen: undefined }),
            { type: "cue", params: { place: { kind: "movie" }, fresh: true, runs: true } },
          ],
        },
        view: { target: ".nothing", actions: "clear" },
        go: { target: ".nothing", actions: "clear" },
        watch: { target: ".nothing", actions: "clear" },
      },
      states: {
        nothing: {},
        // The clock stays where the viewer stopped, so the desk shows what they saw last.
        cinema: { on: { close: { target: "nothing", actions: "rest" }, open: {} } },
        windows: {
          on: {
            turn: {
              actions: [
                assign({ windows: ({ context, event }) => [...context.windows.slice(0, -1), event.place] }),
                {
                  type: "cue",
                  params: ({ event: { place, keeps = false } }) => ({
                    place,
                    fresh: isFilm(place) && !keeps,
                    runs: isFilm(place) && !keeps,
                  }),
                },
              ],
            },
            close: [
              { guard: "isLast", target: "nothing", actions: ["clear", "rest"] },
              {
                actions: [
                  assign({ windows: ({ context }) => context.windows.slice(0, -1) }),
                  "rest",
                  {
                    type: "cue",
                    params: ({ context }) => ({ place: context.windows.at(-1), fresh: false, runs: false }),
                  },
                ],
              },
            ],
            front: {
              actions: [
                assign({ windows: ({ context, event }) => context.windows.slice(0, Math.max(1, event.at + 1)) }),
                "rest",
                {
                  type: "cue",
                  params: ({ context }) => ({ place: context.windows.at(-1), fresh: false, runs: false }),
                },
              ],
            },
            changed: [
              {
                guard: ({ context, event }) => !context.windows.some((one) => event.isThere(one)),
                target: "nothing",
                actions: "clear",
              },
              {
                actions: assign({
                  windows: ({ context, event }) => context.windows.filter((one) => event.isThere(one)),
                }),
              },
            ],
          },
        },
      },
    },
    search: {
      initial: "closed",
      states: { closed: { on: { find: "open" } }, open: { on: { found: "closed" } } },
    },
  },
});
