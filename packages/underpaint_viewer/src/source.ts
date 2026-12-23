import type { Desk } from "./desk.ts";

/** The scenes that this page can show, and where their files are. */
export interface Source {
  scenes: string[];
  first: string;
  desk: (scene: string) => Promise<Desk>;
  /** Changes with every change to the folder. It is not there when nobody can change it. */
  revision?: () => Promise<string>;
}

interface Contents {
  scenes: string[];
  first: string;
}

const asked = async (path: string): Promise<Response> => {
  const answer = await fetch(path);
  if (!answer.ok) throw new Error(await answer.text());
  return answer;
};

/** The path of every file in a scene, as this page finds it. */
const under = (desk: Desk, folder: string): Desk => ({
  ...desk,
  stills: desk.stills.map((file) => folder + file),
  takes: desk.takes.map((take) => ({ ...take, file: folder + take.file })),
  pictures: desk.pictures.map((picture) => ({ ...picture, file: folder + picture.file })),
});

/** The scenes of a folder on this computer, straight from their scripts. */
const served = async (): Promise<Source> => {
  const contents = (await (await asked("./api/scenes")).json()) as Contents;
  return {
    ...contents,
    desk: async (scene) => {
      const answer = await asked(`./api/desk?scene=${encodeURIComponent(scene)}`);
      return under((await answer.json()) as Desk, "./");
    },
    revision: async () => (await asked("./api/revision")).text(),
  };
};

/** Scenes that `underpaint desk` wrote beside this page. */
const written = async (): Promise<Source> => {
  const contents = (await (await asked("./scenes.json")).json()) as Contents;
  return {
    ...contents,
    desk: async (scene) => {
      const folder = `./${encodeURIComponent(scene)}/`;
      return under((await (await asked(`${folder}desk.json`)).json()) as Desk, folder);
    },
  };
};

/** A page that `underpaint open` serves is live. Any other page has its scenes beside it. */
export const find = async (): Promise<Source> => {
  try {
    return await served();
  } catch {
    return await written();
  }
};
