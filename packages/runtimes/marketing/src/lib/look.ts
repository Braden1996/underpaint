import { clamp } from "./share.ts";

/** How much of the page is detailed: from 0, where everybody is a blob, to 1. Every picture that has both shows this share of it, from the left. */
let look = 0;
type Listener = (look: number, isTaken: boolean) => void;
const listeners = new Set<Listener>();

export const lookNow = (): number => look;

/** `isTaken` says that somebody moved the slider, and not the page itself. */
export function setLook(to: number, isTaken: boolean): void {
  look = clamp(to);
  document.documentElement.style.setProperty("--look", String(look));
  for (const listener of listeners) {
    listener(look, isTaken);
  }
}

export function onLook(call: Listener): void {
  listeners.add(call);
}
