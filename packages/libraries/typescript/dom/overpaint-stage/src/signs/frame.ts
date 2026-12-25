import type { Feeling } from "@underpaint/overpaint";

/** How many frames something has been up, and how many are left. The last one has 0. */
interface Clock {
  readonly age: number;
  readonly left: number;
}

/** A word and the frames of its caption in which it is said. */
export interface SpokenWord {
  readonly text: string;
  readonly from: number;
  readonly to: number;
  readonly mark: Feeling | undefined;
}

export interface Caption extends Clock {
  readonly words: readonly SpokenWord[];
}

export interface Heading extends Clock {
  readonly name: string;
  readonly under: string | undefined;
}

export interface Remark extends Clock {
  readonly text: string;
}
