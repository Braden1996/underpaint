import type { Remark } from "./frame.ts";
import { splitSentenceIntoBalancedLines } from "./layout.ts";
import { drawLitLine } from "./line.ts";
import { easeOutCubic, smooth } from "./math.ts";
import type { SignPress } from "./press.ts";
import { NARRATOR_VOICE_FACE } from "./theme.ts";
import type { Typeface } from "./word.ts";

const MAX_TEXT_WIDTH_PX = 878;
const DEFAULT_NOTE_FONT_SIZE_PX = 54;
const MIN_NOTE_FONT_SIZE_PX = 30;
const NOTE_FONT_SIZE_STEP_PX = 4;

interface BalancedNoteText {
  readonly rows: readonly string[];
  readonly face: Typeface;
}

function layoutNoteWithinThreeBalancedLines(press: SignPress, text: string): BalancedNoteText {
  for (let size = DEFAULT_NOTE_FONT_SIZE_PX; size > MIN_NOTE_FONT_SIZE_PX; size -= NOTE_FONT_SIZE_STEP_PX) {
    const face: Typeface = { ...NARRATOR_VOICE_FACE, size, bold: 1, track: 0, glowReachPx: 40 };
    const rows = splitSentenceIntoBalancedLines(text, MAX_TEXT_WIDTH_PX, (segment) =>
      press.type.measure(segment, face),
    );
    if (rows) {
      return { rows, face };
    }
  }
  throw new Error(`This note is too long: ${text}`);
}

/** Draws a note with its upper left corner at 0. */
export function drawQuietNote(press: SignPress, { age, left, text }: Remark): void {
  const alpha = smooth((age + 1) / 8) * smooth((left + 1) / 10);
  const { rows, face } = layoutNoteWithinThreeBalancedLines(press, text);
  const slideInOffsetX = (1 - easeOutCubic((age + 1) / 12)) * -16;
  for (const [rowIndex, row] of rows.entries()) {
    drawLitLine(press, row, age - 3 - rowIndex * 4, {
      at: [slideInOffsetX, face.size + rowIndex * face.size * 1.16],
      face,
      color: "#fff3d8",
      glow: "#ffb63c",
      outline: 6,
      alpha,
      spokenDurationSeconds: 0.4,
      calm: 0.3,
    });
  }
}
