import type { LetterWord } from "./frame.ts";
import { deterministicRandom, mix } from "./math.ts";
import { PAGE_PIXEL_SIZE, type PageMargins } from "./sets.ts";

export type PlacedWord = LetterWord & {
  readonly baselineX: number;
  readonly baselineY: number;
  readonly width: number;
  readonly slantRadians: number;
};

export interface PageLayout {
  readonly fontSize: number;
  readonly words: readonly PlacedWord[];
}

const LINE_HEIGHT_RATIO = 1.28;
const PARAGRAPH_GAP_RATIO = 0.85;
const MAX_FONT_SIZE_PX = 190;
const MIN_FONT_SIZE_PX = 56;
const FONT_SIZE_STEP_PX = 2;
const REFERENCE_MEASURE_FONT_SIZE_PX = 100;
const VERTICAL_BIAS_ABOVE_CENTER = 0.35;
const SURROUNDING_PUNCTUATION = /^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu;

export function layoutLetterParagraphs(
  paragraphs: readonly (readonly LetterWord[])[],
  margins: PageMargins,
  measureWidthAt100Px: (text: string) => number,
  handTrembleAmplitude = 0,
): PageLayout {
  const [leftEdge, rightEdge] = [margins.left * PAGE_PIXEL_SIZE.width, margins.right * PAGE_PIXEL_SIZE.width];
  const [topEdge, bottomEdge] = [margins.top * PAGE_PIXEL_SIZE.height, margins.bottom * PAGE_PIXEL_SIZE.height];
  for (let fontSize = MAX_FONT_SIZE_PX; fontSize >= MIN_FONT_SIZE_PX; fontSize -= FONT_SIZE_STEP_PX) {
    const measureAtSize = (text: string): number =>
      (measureWidthAt100Px(text) * fontSize) / REFERENCE_MEASURE_FONT_SIZE_PX;
    const wrappedParagraphs = paragraphs.map((words) => wrapParagraphWords(words, rightEdge - leftEdge, measureAtSize));
    if (wrappedParagraphs.some((lines) => lines === undefined)) continue;
    const totalLineCount = wrappedParagraphs.reduce((sum, lines) => sum + (lines?.length ?? 0), 0);
    const spareVerticalRoom =
      bottomEdge -
      topEdge -
      fontSize * (1 + LINE_HEIGHT_RATIO * (totalLineCount - 1) + PARAGRAPH_GAP_RATIO * (wrappedParagraphs.length - 1));
    if (spareVerticalRoom < 0) continue;
    const extraParagraphBreathingGap =
      wrappedParagraphs.length > 1
        ? Math.min(fontSize * 0.8, (spareVerticalRoom * 0.7) / (wrappedParagraphs.length - 1))
        : 0;
    const remainingVerticalRoom = spareVerticalRoom - extraParagraphBreathingGap * (wrappedParagraphs.length - 1);
    let baselineY = topEdge + fontSize * 0.9 + mix(0, remainingVerticalRoom, VERTICAL_BIAS_ABOVE_CENTER);
    const words: PlacedWord[] = [];
    for (const lines of wrappedParagraphs) {
      for (const line of lines ?? []) {
        let baselineX = leftEdge;
        for (const word of line) {
          const width = measureAtSize(word.text);
          words.push({
            ...word,
            baselineX,
            baselineY,
            width,
            slantRadians: handTrembleAmplitude * (deterministicRandom(baselineX + baselineY) - 0.5),
          });
          baselineX += width + measureAtSize(" ");
        }
        baselineY += fontSize * LINE_HEIGHT_RATIO;
      }
      baselineY += fontSize * PARAGRAPH_GAP_RATIO + extraParagraphBreathingGap;
    }
    return { fontSize, words };
  }
  throw new Error("This letter is too long for one page");
}

function wrapParagraphWords(
  words: readonly LetterWord[],
  maxLineWidth: number,
  measureText: (text: string) => number,
): LetterWord[][] | undefined {
  const lines: LetterWord[][] = [];
  let currentLineWidth = 0;
  for (const word of words) {
    const wordWidth = measureText(word.text);
    if (wordWidth > maxLineWidth) return undefined;
    const currentLine = lines.at(-1);
    if (currentLine && currentLineWidth + measureText(" ") + wordWidth <= maxLineWidth) {
      currentLine.push(word);
      currentLineWidth += measureText(" ") + wordWidth;
    } else {
      lines.push([word]);
      currentLineWidth = wordWidth;
    }
  }
  return lines;
}

const stripPunctuation = (text: string): string => text.replace(SURROUNDING_PUNCTUATION, "").toLowerCase();

export function findDiveWordOrFallbackToLast(
  words: readonly PlacedWord[],
  targetWordName: string | undefined,
): PlacedWord {
  const matched =
    targetWordName === undefined
      ? words.at(-1)
      : words.find(({ text }) => stripPunctuation(text) === stripPunctuation(targetWordName));
  if (!matched) throw new Error("The letter does not say " + (targetWordName ?? "anything"));
  return matched;
}
