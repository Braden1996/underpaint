import { useSyncExternalStore } from "react";

/** A place in one picture at one second. Its name is what an agent reads, so it is a sentence. */
export interface Spot {
  view: string;
  time: number;
  /** From 0 at the left and the top to 1 at the right and the bottom. */
  across: number;
  down: number;
}

export interface Note {
  id: string;
  spot: Spot;
}

interface Point {
  x: number;
  y: number;
}

/** The part of the comments of an artifact that this page uses. */
interface Anchors {
  compose: (anchor: string, at: Point, words: { label: string; detail: string }) => Promise<{ opened: boolean }>;
  open: (id: string, at: Point) => Promise<void>;
  placed: (pins: Record<string, Point>) => void;
  exitMode: () => void;
}

interface Thread {
  id: string;
  anchor: string;
  resolved: boolean;
}

interface Comments {
  customAnchors: (calls: {
    mode: (on: boolean) => void;
    threads: (list: Thread[]) => void;
    reveal: (id: string) => void;
  }) => Promise<Anchors>;
}

/** What the site of the artifact gives a page. Elsewhere it is not there. */
interface Host {
  claude?: { use: (name: string) => Promise<unknown> };
}

/** A note is shown in the picture this many seconds before and after its own. */
const NEAR = 0.3;
const NAME = /^(?<view>.+) at (?<time>[\d.]+) s, (?<across>\d+)% across, (?<down>\d+)% down$/u;

export const nameOf = ({ view, time, across, down }: Spot): string =>
  `${view} at ${time.toFixed(2)} s, ${Math.round(across * 100)}% across, ${Math.round(down * 100)}% down`;

export const spotOf = (name: string): Spot | undefined => {
  const found = NAME.exec(name)?.groups;
  if (!found) return undefined;
  const { view = "", time, across, down } = found;
  return { view, time: Number(time), across: Number(across) / 100, down: Number(down) / 100 };
};

const pointOf = (screen: Element, spot: Spot): Point => {
  const box = screen.getBoundingClientRect();
  return { x: box.left + scrollX + box.width * spot.across, y: box.top + scrollY + box.height * spot.down };
};

/** Notes on frames. They are the comments of the page where it is published, and nothing where it is not. */
export class Notes {
  /** Whether a click on a picture writes a note. */
  placing = false;
  list: Note[] = [];
  onReveal: (spot: Spot) => void = () => undefined;
  readonly #screens = new Map<Element, string>();
  readonly #listeners = new Set<() => void>();
  #anchors: Anchors | undefined;
  #time = 0;
  #turn = 0;
  #sent = "";

  get ready(): boolean {
    return this.#anchors !== undefined;
  }

  async connect(): Promise<void> {
    try {
      const comments = (await (globalThis as Host).claude?.use("comments")) as Comments | null | undefined;
      this.#anchors = await comments?.customAnchors({
        mode: (on) => {
          this.placing = on;
          this.#tell();
        },
        threads: (threads) => {
          this.list = threads.flatMap(({ id, anchor, resolved }) => {
            const spot = resolved ? undefined : spotOf(anchor);
            return spot ? [{ id, spot }] : [];
          });
          this.#sent = "";
          this.#tell();
        },
        reveal: (id) => {
          this.#reveal(id);
        },
      });
    } catch {
      // Without comments the page is for looking only.
      this.#anchors = undefined;
    }
    this.#tell();
  }

  readonly watch = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  };

  /** Changes with every change, for React. */
  readonly turn = (): number => this.#turn;

  toggle(): void {
    this.placing = !this.placing;
    if (!this.placing) this.#anchors?.exitMode();
    this.#tell();
  }

  /** Opens the box to write in, beside the place that was clicked. */
  async write(spot: Spot, screen: Element, words: { label: string; detail: string }): Promise<void> {
    const name = nameOf(spot);
    const at = pointOf(screen, spot);
    try {
      const first = await this.#anchors?.compose(name, at, words);
      // The first call may only close a box that was open.
      if (first && !first.opened) await this.#anchors?.compose(name, at, words);
    } catch {
      return;
    }
    this.placing = false;
    this.#tell();
  }

  /** Goes to the note and opens it. */
  async open(note: Note): Promise<void> {
    this.onReveal(note.spot);
    await new Promise(requestAnimationFrame);
    const screen = this.#showing(note.spot.view) ?? document.body;
    await this.#anchors?.open(note.id, pointOf(screen, note.spot)).catch(() => undefined);
  }

  /** Says which picture an element shows, until the answer is called. */
  shows(screen: Element, view: string): () => void {
    this.#screens.set(screen, view);
    this.place();
    return () => {
      this.#screens.delete(screen);
    };
  }

  /** Puts the pins where they belong at this second. */
  place(time = this.#time): void {
    this.#time = time;
    const pins: Record<string, Point> = {};
    for (const { id, spot } of this.list) {
      const screen = this.#showing(spot.view);
      if (screen && Math.abs(spot.time - time) <= NEAR) pins[id] = pointOf(screen, spot);
    }
    const now = JSON.stringify(pins);
    if (now === this.#sent) return;
    this.#sent = now;
    this.#anchors?.placed(pins);
  }

  #showing(view: string): Element | undefined {
    return [...this.#screens].find(([, name]) => name === view)?.[0];
  }

  #reveal(id: string): void {
    const note = this.list.find((one) => one.id === id);
    if (note) this.onReveal(note.spot);
  }

  #tell(): void {
    this.#turn += 1;
    this.place();
    for (const listener of this.#listeners) listener();
  }
}

export const useNotes = (notes: Notes): number => useSyncExternalStore(notes.watch, notes.turn);
