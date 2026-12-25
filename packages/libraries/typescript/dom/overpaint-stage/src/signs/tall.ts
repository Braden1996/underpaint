import type { Heading } from "./frame.ts";
import { splitWordsIntoBalancedLines } from "./layout.ts";
import { drawLitLine } from "./line.ts";
import { smooth } from "./math.ts";
import type { SignPress } from "./press.ts";
import { NARRATOR_VOICE_FACE } from "./theme.ts";
import type { Typeface } from "./word.ts";

const [MIDDLE_X, TOP_Y, MAX_WIDTH_PX] = [540, 250, 860];
const UNDER_FACE: Typeface = { ...NARRATOR_VOICE_FACE, size: 42, bold: 0.6, glowReachPx: 40 };

/** Two lines come before smaller letters. */
function layoutName(press: SignPress, name: string): readonly [rows: readonly string[], face: Typeface] {
  const oneLine = press.type.fitToMaxWidth(name, { ...NARRATOR_VOICE_FACE, size: 124 }, MAX_WIDTH_PX);
  const words = name.split(" ");
  if (oneLine.size >= 90 || words.length < 2) {
    return [[name], oneLine];
  }
  for (let size = 90; size > oneLine.size; size -= 6) {
    const face: Typeface = { ...NARRATOR_VOICE_FACE, size };
    const widths = words.map((word) => press.type.measure(word, face));
    const [first, second] = splitWordsIntoBalancedLines(widths, press.type.measure(" ", face), MAX_WIDTH_PX) ?? [];
    if (first !== undefined && second !== undefined && first + second === words.length) {
      return [[words.slice(0, first).join(" "), words.slice(first).join(" ")], face];
    }
  }
  return [[name], oneLine];
}

/** Draws a title on a film that is taller than wide: large, and in the middle of the top. */
export function drawTallTitle(press: SignPress, { age, left, name, under }: Heading): void {
  const alpha = smooth((left + 1) / 6);
  const [rows, face] = layoutName(press, name);
  const lead = face.size * 0.92;
  const line = (text: string, lineFace: Typeface, y: number, after: number, color: string, outline: number): void => {
    const since = age - after;
    drawLitLine(press, text, since, {
      at: [MIDDLE_X - press.type.measure(text, lineFace) / 2, y],
      face: lineFace,
      color,
      glow: "#ffb63c",
      outline,
      alpha: alpha * smooth(since / 2),
      spokenDurationSeconds: 0.4 / rows.length,
      calm: 0.7,
    });
  };
  for (const [index, row] of rows.entries()) {
    line(row, face, TOP_Y + face.size + index * lead, index * 5, "#fff3d8", 6);
  }
  if (under !== undefined) {
    const y = TOP_Y + face.size + (rows.length - 1) * lead + 54;
    line(under, press.type.fitToMaxWidth(under, UNDER_FACE, MAX_WIDTH_PX), y, 6, "#ffcf6a", 4);
  }
}
