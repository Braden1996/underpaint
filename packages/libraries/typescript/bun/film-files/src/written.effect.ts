import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

/** What a file exports as its default. Whoever asks has to look what it is. */
export async function written(file: string): Promise<unknown> {
  const module: unknown = await import(pathToFileURL(resolve(file)).href);
  return typeof module === "object" && module !== null && "default" in module ? module.default : undefined;
}
