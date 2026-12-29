import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

import { loadEsm } from "load-esm";

/** What a file exports as its default. Whoever asks has to look what it is. */
export async function written(file: string): Promise<unknown> {
  const module = await loadEsm<unknown>(pathToFileURL(resolve(file)).href);
  return typeof module === "object" && module !== null && "default" in module ? module.default : undefined;
}
