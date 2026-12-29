import { encodeFeelingInInkRedChannel } from "./feelings.ts";
import type { Letter, Stain } from "./frame.ts";
import type { LetterGpu } from "./gpu.ts";
import { layoutLetterParagraphs, type PageLayout, type PlacedWord } from "./layout.ts";
import { clamp, readNumber } from "./math.ts";
import { FRAMES_PER_SECOND, handPresets, PAGE_PIXEL_SIZE, paperPresets, REQUIRED_HAND_FONT_FAMILIES } from "./sets.ts";

export type Pictures = Readonly<Record<string, CanvasImageSource>>;

export type PreparedPage = PageLayout & {
  readonly fontFamily: string;
  readonly stainedPaperTexture: WebGLTexture;
  readonly inkFeelingAndHaloTexture: WebGLTexture;
  readonly wordReadSecondTexture: WebGLTexture;
  readonly voiceFinishedSecond: number;
};

const { width: PAGE_WIDTH, height: PAGE_HEIGHT } = PAGE_PIXEL_SIZE;
const UNREAD_WORD_TIMESTAMP_SECONDS = 1000;
const THICK_BLOOD_STAIN_COATS = 2;
const SINGLE_STAIN_COAT = 1;

function createPageCanvasContext(): CanvasRenderingContext2D {
  const canvas = Object.assign(document.createElement("canvas"), { width: PAGE_WIDTH, height: PAGE_HEIGHT });
  const context = canvas.getContext("2d", { willReadFrequently: true });
  if (!context) throw new Error("No canvas");
  return context;
}

export function renderLetterPageTextures(gpu: LetterGpu, letter: Letter, pictures: Pictures): PreparedPage {
  const fontFamily = REQUIRED_HAND_FONT_FAMILIES[letter.hand];
  const inkCanvas = createPageCanvasContext();
  inkCanvas.font = `100px ${fontFamily}`;
  const measureWidthAt100Px = (text: string): number => inkCanvas.measureText(text).width;
  const layout = layoutLetterParagraphs(
    letter.paragraphs,
    paperPresets[letter.paper],
    measureWidthAt100Px,
    handPresets[letter.hand].tremble,
  );
  inkCanvas.fillStyle = "#fff";
  for (const { text, baselineX, baselineY, slantRadians } of layout.words) {
    inkCanvas.font = `${layout.fontSize}px ${fontFamily}`;
    inkCanvas.save();
    inkCanvas.translate(baselineX, baselineY);
    inkCanvas.rotate(slantRadians);
    inkCanvas.fillText(text, 0, 0);
    inkCanvas.restore();
  }
  if (letter.head !== undefined) {
    inkCanvas.font = `70px ${fontFamily}`;
    inkCanvas.textAlign = "center";
    inkCanvas.fillText(letter.head, PAGE_WIDTH / 2, PAGE_HEIGHT * 0.155, PAGE_WIDTH * 0.78);
  }
  return {
    ...layout,
    fontFamily,
    stainedPaperTexture: gpu.uploadImageTexture(compositeStainsPreservingPaperAlpha(letter, pictures), true),
    inkFeelingAndHaloTexture: gpu.uploadImageTexture(encodeInkFeelingAndHaloTexture(inkCanvas, layout), true),
    wordReadSecondTexture: gpu.uploadSingleChannelFloatTexture(
      buildHalfResReadSecondGrid(layout),
      PAGE_WIDTH / 2,
      PAGE_HEIGHT / 2,
      false,
    ),
    voiceFinishedSecond: Math.max(...layout.words.map((word) => word.to)) / FRAMES_PER_SECOND,
  };
}

function compositeStainsPreservingPaperAlpha({ paper, marks = [] }: Letter, pictures: Pictures): ImageData {
  const requirePicture = (name: string): CanvasImageSource => {
    const picture = pictures[name];
    if (!picture) throw new Error("Missing picture " + name);
    return picture;
  };
  const canvas = createPageCanvasContext();
  canvas.drawImage(requirePicture(paper), 0, 0, PAGE_WIDTH, PAGE_HEIGHT);
  const originalPaperAlpha = canvas.getImageData(0, 0, PAGE_WIDTH, PAGE_HEIGHT);
  canvas.globalCompositeOperation = "multiply";
  const applyStain = ({ kind, x, y, size, strength = 1, turn = 0 }: Stain): void => {
    canvas.save();
    canvas.translate(x * PAGE_WIDTH, y * PAGE_HEIGHT);
    canvas.rotate(turn);
    canvas.globalAlpha = strength;
    const stainSpanPx = size * PAGE_WIDTH;
    const coatCount = kind === "blood" ? THICK_BLOOD_STAIN_COATS : SINGLE_STAIN_COAT;
    for (let coat = 0; coat < coatCount; coat++) {
      canvas.drawImage(requirePicture(kind), -stainSpanPx / 2, -stainSpanPx / 2, stainSpanPx, stainSpanPx);
    }
    canvas.restore();
  };
  for (const stain of marks) applyStain(stain);
  const stainedPage = canvas.getImageData(0, 0, PAGE_WIDTH, PAGE_HEIGHT);
  for (let alphaOffset = 3; alphaOffset < stainedPage.data.length; alphaOffset += 4) {
    stainedPage.data[alphaOffset] = readNumber(originalPaperAlpha.data, alphaOffset);
  }
  return stainedPage;
}

function encodeInkFeelingAndHaloTexture(
  inkCanvas: CanvasRenderingContext2D,
  { fontSize, words }: PageLayout,
): ImageData {
  const packedPixels = inkCanvas.getImageData(0, 0, PAGE_WIDTH, PAGE_HEIGHT);
  const blurredHaloCanvas = createPageCanvasContext();
  blurredHaloCanvas.filter = "blur(16px)";
  blurredHaloCanvas.drawImage(inkCanvas.canvas, 0, 0);
  const haloAlphaBytes = blurredHaloCanvas.getImageData(0, 0, PAGE_WIDTH, PAGE_HEIGHT).data;
  const feelingMaskCanvas = createPageCanvasContext();
  const keyWordPadding = fontSize * 0.12;
  for (const { key, baselineX, baselineY, width: wordWidth } of words) {
    if (key === undefined) continue;
    feelingMaskCanvas.fillStyle = `rgb(${encodeFeelingInInkRedChannel(key)} 0 0)`;
    feelingMaskCanvas.fillRect(
      Math.floor(baselineX - keyWordPadding),
      Math.floor(baselineY - fontSize),
      Math.ceil(wordWidth + keyWordPadding * 2),
      Math.ceil(fontSize * 1.4),
    );
  }
  const feelingRedBytes = feelingMaskCanvas.getImageData(0, 0, PAGE_WIDTH, PAGE_HEIGHT).data;
  for (let pixelOffset = 0; pixelOffset < packedPixels.data.length; pixelOffset += 4) {
    const redFeelingCode = readNumber(feelingRedBytes, pixelOffset);
    const greenInkCoverage = readNumber(packedPixels.data, pixelOffset + 3);
    const blueSoftHalo = Math.min(255, readNumber(haloAlphaBytes, pixelOffset + 3) * 2.4);
    packedPixels.data.set([redFeelingCode, greenInkCoverage, blueSoftHalo, 255], pixelOffset);
  }
  return packedPixels;
}

function buildHalfResReadSecondGrid({ fontSize, words }: PageLayout): Float32Array {
  const [gridWidth, gridHeight] = [PAGE_WIDTH / 2, PAGE_HEIGHT / 2];
  const readSeconds = new Float32Array(gridWidth * gridHeight).fill(UNREAD_WORD_TIMESTAMP_SECONDS);
  const horizontalPad = fontSize * 0.12;
  const paintWordTimestamps = (word: PlacedWord): void => {
    const [rowStart, rowEnd] = [
      Math.max(0, Math.floor((word.baselineY - fontSize) / 2)),
      Math.min(gridHeight, (word.baselineY + fontSize * 0.4) / 2),
    ];
    const [colStart, colEnd] = [
      Math.max(0, Math.floor((word.baselineX - horizontalPad) / 2)),
      Math.min(gridWidth, (word.baselineX + word.width + horizontalPad) / 2),
    ];
    for (let row = rowStart; row < rowEnd; row++) {
      for (let col = colStart; col < colEnd; col++) {
        const acrossWord = clamp((col * 2 - word.baselineX) / word.width);
        readSeconds[row * gridWidth + col] = (word.from + (word.to - word.from) * acrossWord) / FRAMES_PER_SECOND;
      }
    }
  };
  for (const word of words) paintWordTimestamps(word);
  return readSeconds;
}
