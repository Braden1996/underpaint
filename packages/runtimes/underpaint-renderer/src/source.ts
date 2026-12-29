import type { Track } from "@underpaint/block-in-stage/scene.ts";
import type { Choice, Desk } from "./desk.ts";
import { type Library, reached } from "./library.ts";
import { underpaintCli } from "./needs.ts";

/** The movie that this page can show, and where its files are. */
export interface Source {
  /** The title and the scripts of its scenes, in their order. */
  contents: () => Promise<Contents>;
  desk: (scene: string) => Promise<Desk>;
  /** Where everybody is, shot by shot. It is much larger than all the rest. */
  tracks: (scene: string) => Promise<Track[]>;
  /** The whole movie in words, as Markdown. */
  brief: () => Promise<string>;
  /** The style, the settings, and the pictures of everybody and everything. */
  library: () => Promise<Library>;
  /** The picture with all sides of somebody or something. */
  sheet: (drawn: { scene: string; sheet: string }, of: string) => string | Promise<string>;
  /** Changes with every change to the folder. It is not there when nobody can change it. */
  revision?: () => Promise<string>;
  /** Writes a choice for the guide film beside the scenes. It is there where a change shows at once. */
  choose?: (choice: Choice) => Promise<void>;
}

export interface Contents {
  title: string;
  scenes: string[];
  first: string;
}

const asked = async (path: string): Promise<Response> => {
  const answer = await fetch(path);
  if (!answer.ok) throw new Error(await answer.text());
  return answer;
};

/** What a file of the engine holds. The caller names its type: the engine that wrote it is built from the same commit as this page. */
async function read<What>(path: string): Promise<What>;
async function read(path: string): Promise<unknown> {
  const answer = await asked(path);
  const said: unknown = await answer.json();
  return said;
}

/** The path of every file in a scene, as this page finds it. */
const under = ({ sound, ...desk }: Desk, folder: string): Desk => ({
  ...desk,
  sound: sound === undefined ? undefined : folder + sound,
  stills: desk.stills.map((file) => folder + file),
  thumbs: desk.thumbs.map((file) => folder + file),
  takes: desk.takes.map((take) => ({ ...take, file: folder + take.file })),
  pictures: desk.pictures.map((picture) => ({ ...picture, file: folder + picture.file })),
  portraits: desk.portraits.map(({ of, face, sheet }) => ({
    of,
    // In a folder of files the small ones are written into the sheet itself.
    face: face.startsWith("data:") ? face : folder + face,
    sheet: folder + sheet,
  })),
});

/** Where the scenes come from. While somebody works on the page, `sgt dev` runs their server at a place of its own. */
const from = (): string => (import.meta.env.DEV ? underpaintCli() : ".");

/** The scenes of a folder on this computer, straight from their scripts. */
const served: Source = {
  contents: async () => read(`${from()}/api/scenes`),
  desk: async (scene) => under(await read(`${from()}/api/desk?scene=${encodeURIComponent(scene)}`), `${from()}/`),
  tracks: async (scene) => read(`${from()}/api/tracks?scene=${encodeURIComponent(scene)}`),
  brief: async () => (await asked(`${from()}/api/brief`)).text(),
  library: async () => reached(await read(`${from()}/api/library`), `${from()}/`),
  sheet: ({ sheet }) => sheet,
  revision: async () => (await asked(`${from()}/api/revision`)).text(),
  choose: async (choice) => {
    const head = { "content-type": "application/json" };
    const answer = await fetch(`${from()}/api/guide`, { method: "POST", headers: head, body: JSON.stringify(choice) });
    if (!answer.ok) throw new Error(await answer.text());
  },
};

/** Scenes that `underpaint desk` wrote beside this page. */
const written: Source = {
  contents: async () => read("./scenes.json"),
  desk: async (scene) => {
    const folder = `./${encodeURIComponent(scene)}/`;
    return under(await read(`${folder}desk.json`), folder);
  },
  tracks: async (scene) => read(`./${encodeURIComponent(scene)}/tracks.json`),
  brief: async () => (await asked("./brief.md")).text(),
  library: async () => reached(await read("./library.json"), "./"),
  sheet: async ({ sheet }, of) => {
    const all = new Map(Object.entries(await read<Record<string, string>>(sheet)));
    return all.get(of) ?? "";
  },
};

/** A page that `underpaint open` serves is live. Any other page has its scenes beside it. */
export const find = async (): Promise<Source> => {
  try {
    await served.contents();
    return served;
  } catch {
    return written;
  }
};
