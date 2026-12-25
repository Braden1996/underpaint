import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

import type { Finding, Overlay } from "@underpaint/overpaint";
import type { Cut } from "@underpaint/overpaint/cut";
import type { Take } from "@underpaint/overpaint/take";

const isOverlay = (value: unknown): value is Overlay =>
  typeof value === "object" && value !== null && "film" in value && "layers" in value && Array.isArray(value.layers);

/** A take has actions, a film made of takes has clips, and an overlay has layers. */
export const isTake = (value: Cut | Overlay | Take): value is Take => "actions" in value;
export const isCut = (value: Cut | Overlay | Take): value is Cut => "clips" in value;

const canBeCut = (value: unknown): value is Cut =>
  typeof value === "object" && value !== null && "clips" in value && Array.isArray(value.clips);

const canBeTake = (value: unknown): value is Take =>
  typeof value === "object" && value !== null && "actions" in value && Array.isArray(value.actions);

/** Reads the overlay, the take or the cut that a file exports as its default. It draws nothing, so no browser is needed. */
export async function read(file: string): Promise<Cut | Overlay | Take> {
  const module: unknown = await import(pathToFileURL(resolve(file)).href);
  const value = typeof module === "object" && module !== null && "default" in module ? module.default : undefined;
  if (!isOverlay(value) && !canBeTake(value) && !canBeCut(value)) {
    throw new Error(
      `${file} exports no \`overlay(film, ...layers)\`, \`cut(plan, ...clips)\` or \`take(setting, ...actions)\` as its default`,
    );
  }
  return value;
}

/** What `check` prints for people. It looks like the answer of `underpaint check`. */
export function told(found: readonly Finding<string>[]): string {
  const lines = found.flatMap(({ severity, rule, at, who, message, fix }) => [
    `${severity.padEnd(8)}${rule.padEnd(15)}${who} at ${at.toFixed(1)} s`,
    `        ${message}`,
    `        fix: ${fix}\n`,
  ]);
  const errors = found.filter(({ severity }) => severity === "error").length;
  return [...lines, `${errors} errors, ${found.length - errors} warnings`].join("\n");
}
