import type { OwnLayer, Second, Span } from "@underpaint/overpaint";

/** Draws a second on its canvas. What is clear there shows the film. */
export type Draw = (time: Second) => Promise<void> | void;

/** A layer that a project draws itself, on a canvas as large as the film. */
export interface Own extends OwnLayer {
  /** Is called once, before the first picture. Everything it draws has to follow from the second alone. */
  readonly open: (canvas: HTMLCanvasElement) => Draw | Promise<Draw>;
}

/** Brings a layer of your own, with any way of drawing that a canvas has: `own("sparks", { at: 2, until: 5, open })`. */
export const own = (name: string, more: Pick<Own, "open"> & Span): Own => ({ kind: "own", name, ...more });
