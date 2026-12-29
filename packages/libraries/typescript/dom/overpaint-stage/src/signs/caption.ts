import type { Caption, SpokenWord } from "./frame.ts";
import { splitWordsIntoBalancedLines } from "./layout.ts";
import { deterministicRandom, easeOutCubic, mix, smooth } from "./math.ts";
import type { AdditiveSpark, LetteringStyle, SignPress } from "./press.ts";
import { FRAMES_PER_SECOND, NARRATOR_VOICE_FACE, NARRATOR_VOICE_INKS, REEL_CAPTION_STYLE } from "./theme.ts";
import type { Typeface } from "./word.ts";

interface CaptionBounds {
  readonly middleY: number;
  readonly maxLineWidth: number;
}

interface PlacedCaptionWord {
  readonly word: SpokenWord;
  readonly face: Typeface;
  readonly centerX: number;
  readonly baselineY: number;
  readonly width: number;
}

const MIN_CAPTION_FONT_SIZE_PX = 40;
const CAPTION_FONT_SIZE_STEP_PX = 6;

function layoutReelCaptionWords(
  press: SignPress,
  words: readonly SpokenWord[],
  { middleY, maxLineWidth }: CaptionBounds,
): PlacedCaptionWord[] {
  for (
    let fontSize = NARRATOR_VOICE_FACE.size;
    fontSize > MIN_CAPTION_FONT_SIZE_PX;
    fontSize -= CAPTION_FONT_SIZE_STEP_PX
  ) {
    const faces = words.map((word) => ({
      ...NARRATOR_VOICE_FACE,
      size: Math.round(fontSize * (word.mark !== undefined ? REEL_CAPTION_STYLE.markedWordScale : 1)),
    }));
    const widths = words.map((word, index) => press.type.measure(word.text, faces[index] ?? NARRATOR_VOICE_FACE));
    const spaceWidth = fontSize * 0.31;
    const wordCountsPerLine = splitWordsIntoBalancedLines(widths, spaceWidth, maxLineWidth);
    if (!wordCountsPerLine) continue;
    const lineLead = (REEL_CAPTION_STYLE.lineLead * fontSize) / NARRATOR_VOICE_FACE.size;
    const placed: PlacedCaptionWord[] = [];
    let wordOffset = 0;
    for (const [rowIndex, wordCount] of wordCountsPerLine.entries()) {
      const lineWords = words.slice(wordOffset, wordOffset + wordCount);
      const lineWidths = widths.slice(wordOffset, wordOffset + wordCount);
      const totalLineWidth = lineWidths.reduce((sum, width) => sum + width, 0) + spaceWidth * (wordCount - 1);
      let cursorX = REEL_CAPTION_STYLE.centerX - totalLineWidth / 2;
      const baselineY = middleY + (rowIndex - (wordCountsPerLine.length - 1) / 2) * lineLead;
      for (const [indexInLine, word] of lineWords.entries()) {
        const width = lineWidths[indexInLine] ?? 0;
        placed.push({
          word,
          face: faces[wordOffset + indexInLine] ?? NARRATOR_VOICE_FACE,
          centerX: cursorX + width / 2,
          baselineY,
          width,
        });
        cursorX += width + spaceWidth;
      }
      wordOffset += wordCount;
    }
    return placed;
  }
  throw new Error("Split this caption: " + words.map((word) => word.text).join(" "));
}

function emitMarkedWordEmbers(
  { word, face, centerX, baselineY, width }: PlacedCaptionWord,
  secondsSinceSpoken: number,
  spokenDurationSeconds: number,
  alpha: number,
): AdditiveSpark[] {
  const { hot, glow } = NARRATOR_VOICE_INKS[word.mark ?? "plain"];
  const seed = word.from;
  const sparks: AdditiveSpark[] = [];
  for (let index = 0; index < 30; index++) {
    const positionAcrossWord = deterministicRandom(seed * 3 + index * 7.7);
    const emberAgeSeconds = secondsSinceSpoken - positionAcrossWord * spokenDurationSeconds;
    const normalizedLife = emberAgeSeconds / (0.7 + deterministicRandom(index + seed));
    if (normalizedLife < 0 || normalizedLife > 1) continue;
    sparks.push({
      at: [
        centerX +
          width * (positionAcrossWord - 0.5) +
          Math.sin(emberAgeSeconds * 5 + index) * 14 * normalizedLife +
          22 * normalizedLife,
        baselineY -
          face.size * 0.45 * deterministicRandom(index * 3 + seed) -
          normalizedLife * (70 + 110 * deterministicRandom(index * 2)),
      ],
      size: (5 + 8 * deterministicRandom(index * 11)) * (1 - normalizedLife * 0.6),
      color: normalizedLife < 0.3 ? hot : glow,
      light: 1.25 * (1 - normalizedLife) * alpha,
    });
  }
  if (secondsSinceSpoken > 0 && secondsSinceSpoken < 0.24) {
    for (let index = 0; index < 10; index++) {
      const launchAngle = -deterministicRandom(index + seed * 2) * Math.PI;
      const travelDistance = secondsSinceSpoken * (280 + 420 * deterministicRandom(index * 3));
      sparks.push({
        at: [
          centerX - width * 0.35 + Math.cos(launchAngle) * travelDistance,
          baselineY - face.size * 0.3 + Math.sin(launchAngle) * travelDistance + secondsSinceSpoken ** 2 * 800,
        ],
        width: 20,
        size: 6,
        turn: launchAngle,
        color: hot,
        light: 1.2 * (1 - secondsSinceSpoken / 0.24) * alpha,
        shape: "streak",
      });
    }
  }
  return sparks;
}

const cachedLayoutsByPress = new WeakMap<SignPress, Map<string, PlacedCaptionWord[]>>();

export function drawReelCaption(press: SignPress, { words, age, left }: Caption, bounds: CaptionBounds): void {
  const layoutCache = cachedLayoutsByPress.get(press) ?? new Map<string, PlacedCaptionWord[]>();
  cachedLayoutsByPress.set(press, layoutCache);
  const cacheKey = JSON.stringify(words);
  const placedWords = layoutCache.get(cacheKey) ?? layoutReelCaptionWords(press, words, bounds);
  layoutCache.set(cacheKey, placedWords);
  const alpha = smooth((age + 1) / 2.4) * smooth((left + 1) / 3);
  const entranceRisePx = (1 - easeOutCubic((age + 1) / 4)) * 14;
  const wordBatch = placedWords.map((placed) => {
    const { word, face, centerX, baselineY } = placed;
    const secondsSinceSpoken = (age - word.from) / FRAMES_PER_SECOND;
    const spokenDurationSeconds = Math.max(0.12, ((word.to - word.from) / FRAMES_PER_SECOND) * 0.92);
    const emphasisPunch = secondsSinceSpoken > 0 ? Math.exp(-secondsSinceSpoken / 0.1) : 0;
    const look: LetteringStyle = {
      at: [centerX, baselineY + entranceRisePx],
      mode: "voice",
      ink: NARRATOR_VOICE_INKS[word.mark ?? "plain"],
      outline: mix(4, REEL_CAPTION_STYLE.outlineWidth, face.size / NARRATOR_VOICE_FACE.size),
      secondsSinceSpoken,
      spokenDurationSeconds,
      alpha,
      scale: word.mark !== undefined ? 1 + 0.05 * emphasisPunch : 1,
      key: word.mark !== undefined ? 0.75 : 0,
      calm: word.mark !== undefined ? 1 : 0.5,
      hop: word.mark !== undefined ? 24 : 13,
      seed: (word.from * 1.37) % 50,
    };
    if (word.mark !== undefined)
      press.queueSparks(...emitMarkedWordEmbers(placed, secondsSinceSpoken, spokenDurationSeconds, alpha));
    return { text: word.text, face, look };
  });
  press.drawLetteringGroupInThreePasses(wordBatch);
}
