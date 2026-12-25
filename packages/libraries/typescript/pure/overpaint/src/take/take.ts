/** Something on the page, as a person or a screen reader would name it. */
export interface Named {
  readonly role: "button" | "group" | "img" | "link" | "menuitem" | "region" | "slider" | "tab" | "textbox";
  readonly name: string;
}

/** Something on the page that has no name. */
export interface Selected {
  readonly css: string;
}

/** What a hand goes to, or a camera looks at. */
export type Target = (Named | Selected) & {
  /** Where on it, from its upper left corner (0, 0) to its lower right one (1, 1). It is the middle without it. */
  readonly spot?: Point;
  /** Which one, when the page has several: 0 is the first. */
  readonly nth?: number;
};

export type Point = readonly [x: number, y: number];

/** What the camera shows. */
export interface Look {
  readonly at: Target;
  /** How much of the picture it fills, from side to side or from top to foot. More than 1 cuts its edges off. */
  readonly fill: number;
}

/** How quickly the camera gets there: at the pace of a hand, or so that nobody notices when it began. */
export type Pace = "brisk" | "calm" | "slow";

export type Action =
  | { readonly kind: "drag"; readonly from: Target; readonly by: Point; readonly seconds: number }
  | { readonly kind: "keys"; readonly keys: string }
  | { readonly kind: "look"; readonly look: Look | "all"; readonly pace: Pace }
  | { readonly kind: "move"; readonly to: Target }
  | { readonly kind: "press"; readonly to: Target }
  | { readonly kind: "rest"; readonly seconds: number }
  | { readonly kind: "scroll"; readonly over: Target; readonly by: number; readonly seconds: number }
  | { readonly kind: "write"; readonly text: string };

/** One picture format of a take. All of them are filmed at once, each with a camera of its own. */
export interface Format {
  /** The name of the file. */
  readonly name: string;
  readonly size: readonly [width: number, height: number];
  /** Pixels of the backdrop beside the window. */
  readonly margin: number;
  /** What `look("all")` shows. It is the whole window without it, which is too small to read on a phone. */
  readonly whole?: Look;
  /** How much closer every look comes than in the other formats, such as 1.3 for a phone. */
  readonly closer?: number;
}

/** A soft light on the backdrop. */
export interface Light {
  readonly color: string;
  readonly at: Point;
  /** Its reach, as a share of the width. */
  readonly size: number;
}

export interface Backdrop {
  readonly color: string;
  readonly lights: readonly Light[];
}

export interface Setting {
  /** The folder of a page that is built, from the folder in which `overpaint` starts, or the address of one that runs. */
  readonly page: string;
  /** The size of the window, in the pixels of the page. */
  readonly window: readonly [width: number, height: number];
  readonly formats: readonly Format[];
  readonly backdrop: Backdrop;
  /** Pictures in a second. */
  readonly rate: number;
  /** How many pixels the window has for one of the page. The camera goes no closer than they allow. */
  readonly density: number;
  /** What has to be there before the first picture. */
  readonly ready: Target;
  /** Where the hand waits, as a share of the window. */
  readonly home: Point;
  /** Whether the last picture leads back into the first one. */
  readonly loops: boolean;
}

/** Somebody uses a page, and a camera goes along. */
export interface Take extends Setting {
  readonly actions: readonly Action[];
}

type Needed = "formats" | "page" | "ready";

/** Writes a take. A file exports one as its default, and `overpaint check` and `overpaint record` read it. */
export const take = (
  setting: Partial<Omit<Setting, Needed>> & Pick<Setting, Needed>,
  ...actions: readonly Action[]
): Take => ({
  window: [1440, 900],
  backdrop: { color: "#0e0f11", lights: [] },
  rate: 60,
  density: 2,
  home: [0.6, 0.7],
  loops: false,
  ...setting,
  actions,
});

type Which = Omit<Target, "css" | "name" | "role">;

export const button = (name: string, which: Which = {}): Target => ({ role: "button", name, ...which });
export const tab = (name: string, which: Which = {}): Target => ({ role: "tab", name, ...which });
export const named = (role: Named["role"], name: string, which: Which = {}): Target => ({ role, name, ...which });
export const css = (selector: string, which: Which = {}): Target => ({ css: selector, ...which });

/** Turns the camera to something, and goes on at once: what comes next happens while it moves. */
export const look = (
  at: Target | "all",
  { fill = 0.8, pace = "calm" }: { readonly fill?: number; readonly pace?: Pace } = {},
): Action => ({ kind: "look", look: at === "all" ? at : { at, fill }, pace });

export const move = (to: Target): Action => ({ kind: "move", to });
export const press = (to: Target): Action => ({ kind: "press", to });
/** Nothing new happens, so that somebody can see what did. */
export const rest = (seconds: number): Action => ({ kind: "rest", seconds });
/** Takes hold of something, and pulls it this many pixels of the page to the right and down. */
export const drag = (from: Target, by: Point, seconds = 1.6): Action => ({ kind: "drag", from, by, seconds });
export const scroll = (over: Target, by: number, seconds = 1.2): Action => ({ kind: "scroll", over, by, seconds });
/** Writes into what has the focus, letter by letter. */
export const write = (text: string): Action => ({ kind: "write", text });
/** Presses one key, or several at once: `Enter`, `Meta+k`. */
export const keys = (pressed: string): Action => ({ kind: "keys", keys: pressed });

/** What a target is called in a sentence. */
export const called = (target: Target): string =>
  "css" in target ? target.css : `the ${target.role} "${target.name}"`;
