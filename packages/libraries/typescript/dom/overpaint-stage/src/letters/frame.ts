import type { Ending, Feeling, Paper, Stain as Mark } from "@underpaint/overpaint";

import type { Hand } from "./sets.ts";

type SpokenFrameFromAppearance = number;
type NormalizedPageCoord = number;
type NormalizedUnitRange = number;
type FramesSinceAppearance = number;
type RemainingFramesZeroAtLast = number;
type UnreadHeaderPrint = string;
type FireIgnitionLocation = "edge" | "words";
type DiveTargetWord = string;

export interface LetterWord {
  readonly text: string;
  readonly from: SpokenFrameFromAppearance;
  readonly to: SpokenFrameFromAppearance;
  readonly key?: Feeling | undefined;
}

export interface Stain {
  readonly kind: Mark;
  readonly x: NormalizedPageCoord;
  readonly y: NormalizedPageCoord;
  readonly size: NormalizedPageCoord;
  readonly strength?: number;
  readonly turn?: number;
}

export interface Letter {
  readonly paper: Paper;
  readonly hand: Hand;
  readonly head?: UnreadHeaderPrint | undefined;
  readonly paragraphs: readonly (readonly LetterWord[])[];
  readonly marks?: readonly Stain[];
  readonly ending: Ending;
  readonly spark?: FireIgnitionLocation;
  readonly through?: DiveTargetWord | undefined;
  readonly behind: NormalizedUnitRange;
  readonly age: FramesSinceAppearance;
  readonly left: RemainingFramesZeroAtLast;
}
