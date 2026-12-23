import type { Desk, Track } from "./desk.ts";

/** The movie that this page can show, and where its files are. */
export interface Source {
  /** The title and the scripts of its scenes, in their order. */
  contents: () => Promise<Contents>;
  desk: (scene: string) => Promise<Desk>;
  /** Where everybody is, shot by shot. It is much larger than all the rest. */
  tracks: (scene: string) => Promise<Track[]>;
  /** The whole movie in words, as Markdown. */
  brief: () => Promise<string>;
  /** The picture with all sides of somebody or something. */
  sheet: (drawn: { scene: string; sheet: string }, of: string) => Promise<string>;
  /** Changes with every change to the folder. It is not there when nobody can change it. */
  revision?: () => Promise<string>;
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

const read = async <What>(path: string): Promise<What> => (await (await asked(path)).json()) as What;

/** The path of every file in a scene, as this page finds it. */
const under = (desk: Desk, folder: string): Desk => ({
  ...desk,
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

/** The scenes of a folder on this computer, straight from their scripts. */
const served: Source = {
  contents: () => read("./api/scenes"),
  desk: async (scene) => under(await read(`./api/desk?scene=${encodeURIComponent(scene)}`), "./"),
  tracks: (scene) => read(`./api/tracks?scene=${encodeURIComponent(scene)}`),
  brief: async () => (await asked("./api/brief")).text(),
  sheet: ({ sheet }) => Promise.resolve(sheet),
  revision: async () => (await asked("./api/revision")).text(),
};

/** Scenes that `underpaint desk` wrote beside this page. */
const written: Source = {
  contents: () => read("./scenes.json"),
  desk: async (scene) => {
    const folder = `./${encodeURIComponent(scene)}/`;
    return under(await read(`${folder}desk.json`), folder);
  },
  tracks: (scene) => read(`./${encodeURIComponent(scene)}/tracks.json`),
  brief: async () => (await asked("./brief.md")).text(),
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
