import type { Caption, Heading } from "./frame.ts";
import { splitSentenceIntoBalancedLines } from "./layout.ts";
import { hexToRgbColor, type Point, smooth } from "./math.ts";
import type { SignPress } from "./press.ts";
import { createPrintedInk, FRAMES_PER_SECOND } from "./theme.ts";
import type { Typeface } from "./word.ts";

const IVORY_HEX = "#fdf6e6";
const BRASS_HEX = "#f1c27d";
const NIGHT_SCRIM_RGB = hexToRgbColor("#040910");
const WIDESCREEN_TITLE_FACE: Typeface = { font: "Texturina Print", size: 62, track: 1, glowReachPx: 40 };
const WIDESCREEN_SUBTITLE_LABEL_FACE: Typeface = {
  font: "Texturina Print",
  size: 24,
  bold: 0.8,
  track: 4.5,
  glowReachPx: 40,
};
const WIDESCREEN_SPOKEN_SUBTITLE_FACE: Typeface = { font: "Texturina Print", size: 48, bold: 0.9, glowReachPx: 40 };
const MAX_COMFORTABLE_SUBTITLE_WIDTH_PX = 1120;

function drawStillUnlitText(
  press: SignPress,
  text: string,
  face: Typeface,
  center: Point,
  inkHex: string,
  alpha: number,
): void {
  const look = {
    at: center,
    mode: "plain",
    ink: createPrintedInk(inkHex, inkHex),
    outline: 0,
    secondsSinceSpoken: 9,
    spokenDurationSeconds: 1,
    alpha,
  } as const;
  press.drawLetteringGroupInThreePasses([{ text, face, look }]);
}

export function drawWidescreenTitle(
  press: SignPress,
  { age, left, name, under }: Heading,
  reference1080pWidth: number,
): void {
  const alpha = smooth((age + 1) / (0.7 * FRAMES_PER_SECOND)) * smooth((left + 1) / (0.6 * FRAMES_PER_SECOND));
  const [leftX, baselineY] = [reference1080pWidth * 0.065, 886];
  const drawLeftAligned = (text: string, face: Typeface, y: number, inkHex: string): number => {
    const fittedFace = press.type.fitToMaxWidth(text, face, reference1080pWidth * 0.55);
    const width = press.type.measure(text, fittedFace);
    drawStillUnlitText(press, text, fittedFace, [leftX + width / 2, y], inkHex, alpha);
    return width;
  };
  const nameWidth = press.type.measure(name, WIDESCREEN_TITLE_FACE);
  press.drawInkOrSoftWash(
    { at: [leftX + nameWidth / 2, baselineY - 4], size: [nameWidth + 620, 380], alpha: alpha * 0.55 },
    NIGHT_SCRIM_RGB,
    true,
  );
  const goldRuleWidth = 84 * smooth((age + 1) / (1.4 * FRAMES_PER_SECOND));
  press.drawInkOrSoftWash(
    { at: [leftX + goldRuleWidth / 2, baselineY - 74], size: [goldRuleWidth, 2.4], alpha },
    hexToRgbColor(BRASS_HEX),
  );
  drawLeftAligned(name, WIDESCREEN_TITLE_FACE, baselineY, IVORY_HEX);
  if (under !== undefined)
    drawLeftAligned(under.toUpperCase(), WIDESCREEN_SUBTITLE_LABEL_FACE, baselineY + 43, BRASS_HEX);
}

export function drawWidescreenSubtitle(
  press: SignPress,
  { words, age, left }: Caption,
  reference1080pWidth: number,
): void {
  const sentence = words.map((word) => word.text).join(" ");
  const alpha = smooth((age + 1) / 3) * smooth((left + 1) / 3);
  const rows = splitSentenceIntoBalancedLines(sentence, MAX_COMFORTABLE_SUBTITLE_WIDTH_PX, (segment) =>
    press.type.measure(segment, WIDESCREEN_SPOKEN_SUBTITLE_FACE),
  );
  if (!rows || rows.length > 2) throw new Error("Split this caption: " + sentence);
  const rowWidths = rows.map((row) => press.type.measure(row, WIDESCREEN_SPOKEN_SUBTITLE_FACE));
  const bottomBaselineY = 990;
  const scrimHeight = 150 + rows.length * 70;
  press.drawInkOrSoftWash(
    {
      at: [reference1080pWidth / 2, bottomBaselineY - 14 - (rows.length - 1) * 29],
      size: [Math.max(...rowWidths) + 420, scrimHeight],
      alpha: alpha * 0.5,
    },
    NIGHT_SCRIM_RGB,
    true,
  );
  for (const [rowIndex, row] of rows.entries()) {
    drawStillUnlitText(
      press,
      row,
      WIDESCREEN_SPOKEN_SUBTITLE_FACE,
      [reference1080pWidth / 2, bottomBaselineY - (rows.length - 1 - rowIndex) * 58],
      IVORY_HEX,
      alpha,
    );
  }
}
