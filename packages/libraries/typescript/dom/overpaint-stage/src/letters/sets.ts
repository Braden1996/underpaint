import type { Ending, Paper } from "@underpaint/overpaint";

export type Hand = "pen" | "press";
export interface PageMargins {
  readonly left: number;
  readonly right: number;
  readonly top: number;
  readonly bottom: number;
}

/** How brightly a paper is lit, and the part of it that is written on. */
export const paperPresets: Readonly<Record<Paper, PageMargins & { readonly light: number }>> = {
  scrap: { light: 2.1, left: 0.15, right: 0.87, top: 0.15, bottom: 0.86 },
  royal: { light: 1.25, left: 0.13, right: 0.87, top: 0.24, bottom: 0.76 },
  old: { light: 1.45, left: 0.11, right: 0.89, top: 0.11, bottom: 0.8 },
};
export const handPresets: Readonly<Record<Hand, { readonly tremble: number }>> = {
  pen: { tremble: 0.05 },
  press: { tremble: 0 },
};
export const endingFrameCounts: Readonly<Record<Ending, number>> = { lower: 12, burn: 101, throw: 77, dive: 66 };
export const FRAMES_PER_SECOND = 24;
export const REQUIRED_HAND_FONT_FAMILIES: Record<Hand, string> = { pen: "Fell", press: "Fell" };
export const PAGE_PIXEL_SIZE = { width: 1500, height: 2100 };
export const PAGE_ASPECT_RATIO: number = PAGE_PIXEL_SIZE.height / PAGE_PIXEL_SIZE.width;
