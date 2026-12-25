import type { Point } from "./math.ts";
import type { SignPress } from "./press.ts";
import { createPrintedInk, FRAMES_PER_SECOND } from "./theme.ts";
import type { Typeface } from "./word.ts";

interface LitLineStyle {
  readonly at: Point;
  readonly face: Typeface;
  readonly color: string;
  readonly glow: string;
  readonly outline: number;
  readonly alpha: number;
  readonly spokenDurationSeconds: number;
  readonly calm: number;
}

/** Draws one line that lights up from its first letter to its last. It starts at `at`, on the line under the letters. */
export function drawLitLine(press: SignPress, text: string, framesSinceStart: number, style: LitLineStyle): void {
  if (framesSinceStart <= 0) {
    return;
  }
  const { face, at, color, glow, outline, alpha, spokenDurationSeconds, calm } = style;
  press.drawLetteringGroupInThreePasses([
    {
      text,
      face,
      look: {
        at: [at[0] + press.type.measure(text, face) / 2, at[1]],
        mode: "voice",
        ink: createPrintedInk(color, glow),
        outline,
        secondsSinceSpoken: framesSinceStart / FRAMES_PER_SECOND,
        spokenDurationSeconds,
        alpha,
        calm,
        seed: at[0] % 17,
      },
    },
  ]);
}
