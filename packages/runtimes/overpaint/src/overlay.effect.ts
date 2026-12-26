import { written } from "@underpaint/film-files";
import type { Overlay } from "@underpaint/overpaint";
import type { Take } from "@underpaint/overpaint/take";

const isOverlay = (value: unknown): value is Overlay =>
  typeof value === "object" && value !== null && "film" in value && "layers" in value && Array.isArray(value.layers);

/** A take has actions, and an overlay has layers. */
export const isTake = (value: Overlay | Take): value is Take => "actions" in value;

const canBeTake = (value: unknown): value is Take =>
  typeof value === "object" && value !== null && "actions" in value && Array.isArray(value.actions);

/** Reads the overlay or the take that a file exports as its default. It draws nothing, so no browser is needed. */
export async function read(file: string): Promise<Overlay | Take> {
  const value = await written(file);
  if (!isOverlay(value) && !canBeTake(value)) {
    throw new Error(
      `${file} exports neither \`overlay(film, ...layers)\` nor \`take(setting, ...actions)\` as its default`,
    );
  }
  return value;
}
