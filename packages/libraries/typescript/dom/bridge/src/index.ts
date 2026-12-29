/**
 * The one way in which a page and the desktop app talk. `messages.ts` says what they can say. Nothing else in a page knows
 * that there is an app, and in a browser `hello` finds none.
 */
import { invoke } from "@tauri-apps/api/core";

import {
  type About,
  type DeskAsk,
  type Hello,
  type HomeAnswer,
  type HomeAsk,
  isHello,
  isHomeAnswer,
  isOpeningAnswer,
  isTell,
  type OpeningAnswer,
  type OpeningAsk,
  type PageAsk,
  type Tell,
  type Theme,
} from "./messages.ts";

export type { About, Movie } from "./messages.ts";

/** The app gives each kind of page one of these, and `page` to all of them. */
interface Asks {
  page: PageAsk;
  home: HomeAsk;
  opening: OpeningAsk;
  desk: DeskAsk;
}

const send = async <To extends keyof Asks>(to: To, ask: Asks[To]): Promise<unknown> => {
  try {
    return await invoke<unknown>(to, { ask });
  } catch (fault) {
    // The app refuses in words.
    throw fault instanceof Error ? fault : new Error(String(fault));
  }
};

const strange = (ask: string): Error => new Error(`The app gave no answer that this page knows to “${ask}”.`);

const askHome = async (ask: HomeAsk): Promise<HomeAnswer> => {
  const answer = await send("home", ask);
  if (!isHomeAnswer(answer)) throw strange(ask.ask);
  return answer;
};

const askOpening = async (ask: OpeningAsk): Promise<OpeningAnswer["answer"]> => {
  const answer = await send("opening", ask);
  if (!isOpeningAnswer(answer)) throw strange(ask.ask);
  return answer.answer;
};

const wish = async (ask: HomeAsk): Promise<void> => {
  await askHome(ask);
};

/** The window of the desktop app that this page stands in, if it does. */
export const hello = (): Hello | undefined => {
  const page: object = globalThis;
  const told = "underpaint" in page ? page.underpaint : undefined;
  return isHello(told) ? told : undefined;
};

/** What every page says of itself. Whatever becomes of it, it never throws: a page that breaks has nobody to catch it. */
const say = async (ask: PageAsk): Promise<void> => {
  if (hello() === undefined) return;
  try {
    await send("page", ask);
  } catch (fault) {
    console.error(fault);
  }
};

export const page = {
  up: async (): Promise<void> => say({ ask: "up" }),
  broke: async (words: string): Promise<void> => say({ ask: "broke", words }),
  /** Loads this page anew. A browser keeps to its own address, and the app gives the page a fresh one. */
  again: async (): Promise<void> => {
    if (hello() === undefined) {
      location.reload();
      return;
    }
    try {
      await send("page", { ask: "again" });
    } catch {
      location.reload();
    }
  },
  update: async (): Promise<void> => say({ ask: "update" }),
};

export const home = {
  about: async (): Promise<About> => {
    const answer = await askHome({ ask: "about" });
    if (answer.answer !== "about") throw strange("about");
    return answer.about;
  },
  open: async (folder: string): Promise<void> => wish({ ask: "open", folder }),
  pick: async (): Promise<void> => wish({ ask: "pick" }),
  create: async (): Promise<void> => wish({ ask: "create" }),
  example: async (): Promise<void> => wish({ ask: "example" }),
  forget: async (folder: string): Promise<void> => wish({ ask: "forget", folder }),
  copyWords: async (): Promise<void> => wish({ ask: "copyWords" }),
  install: async (): Promise<void> => wish({ ask: "install" }),
};

export const opening = {
  /** When the movie runs, the window goes to its desk. `asks` means that its scenes are programs from somebody new. */
  begin: async (trusted: boolean): Promise<OpeningAnswer["answer"]> => askOpening({ ask: "begin", trusted }),
  leave: async (): Promise<void> => {
    await askOpening({ ask: "leave" });
  },
};

export const desk = {
  wear: async (theme: Theme): Promise<void> => {
    await send("desk", { ask: "wear", theme });
  },
};

/** Listens to one kind of thing that the app says, until the answer is called. */
export const hear = <Kind extends Tell["tell"]>(
  kind: Kind,
  then: (told: Extract<Tell, { tell: Kind }>) => void,
): (() => void) => {
  const isKind = (told: Tell): told is Extract<Tell, { tell: Kind }> => told.tell === kind;
  const listen = (event: Event): void => {
    const told: unknown = event instanceof CustomEvent ? event.detail : undefined;
    if (isTell(told) && isKind(told)) then(told);
  };
  addEventListener("underpaint", listen);
  return () => {
    removeEventListener("underpaint", listen);
  };
};
