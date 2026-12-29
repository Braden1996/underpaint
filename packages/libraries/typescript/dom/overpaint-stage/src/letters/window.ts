import type { PlacedWord } from "./layout.ts";
import { clamp, type Point, readNumber } from "./math.ts";

const SUPERSAMPLE_SCALE = 3;
const DIAGONAL_CHAMFER_COST = Math.round(Math.SQRT2 * 1000) / 1000;
const PREVENT_SUBPIXEL_GLYPH_JITTER: CanvasTextRendering = "geometricPrecision";

function computeTwoPassEdgeDistanceField(distanceField: Float32Array, width: number): void {
  const sweep = (start: number, end: number, step: 1 | -1): void => {
    for (let index = start; index !== end; index += step) {
      const col = index % width;
      if (readNumber(distanceField, index) === 0) continue;
      const isBorderCol = col === 0 || col === width - 1;
      const orthogonalNeighbor =
        Math.min(readNumber(distanceField, index - step), readNumber(distanceField, index - step * width)) + 1;
      const diagonalNeighbor =
        Math.min(
          readNumber(distanceField, index - step * (width + 1)),
          readNumber(distanceField, index - step * (width - 1)),
        ) + DIAGONAL_CHAMFER_COST;
      distanceField[index] = isBorderCol
        ? 1
        : Math.min(readNumber(distanceField, index), orthogonalNeighbor, diagonalNeighbor);
    }
  };
  sweep(0, distanceField.length, 1);
  sweep(distanceField.length - 1, -1, -1);
}

export function findWidestInkOpeningForCamera(
  word: PlacedWord,
  fontSize: number,
  fontFamily: string,
): { centerPagePixel: Point; clearanceRadiusPx: number } {
  const canvas = document.createElement("canvas");
  const [width, height] = [
    Math.ceil(word.width * SUPERSAMPLE_SCALE) + 20,
    Math.ceil(fontSize * 1.5 * SUPERSAMPLE_SCALE),
  ];
  Object.assign(canvas, { width, height });
  const context = canvas.getContext("2d", { willReadFrequently: true });
  if (!context) throw new Error("No canvas");
  const [leftPadding, baselineY] = [10, fontSize * 1.1 * SUPERSAMPLE_SCALE];
  context.font = `${fontSize * SUPERSAMPLE_SCALE}px ${fontFamily}`;
  context.fillText(word.text, leftPadding, baselineY);
  const { data } = context.getImageData(0, 0, width, height);
  const distanceToInkEdge = Float32Array.from({ length: width * height }, (_, pixelIndex) =>
    readNumber(data, pixelIndex * 4 + 3) > 128 ? 1e6 : 0,
  );
  computeTwoPassEdgeDistanceField(distanceToInkEdge, width);
  let bestScore = 0;
  let bestPixelIndex = 0;
  for (const [pixelIndex, edgeDistance] of distanceToInkEdge.entries()) {
    const centerPreferenceScore = edgeDistance * (1 - (0.5 * Math.abs((pixelIndex % width) - width / 2)) / width);
    if (centerPreferenceScore > bestScore) {
      bestScore = centerPreferenceScore;
      bestPixelIndex = pixelIndex;
    }
  }
  const [bestX, bestY] = [bestPixelIndex % width, Math.floor(bestPixelIndex / width)];
  const [offsetX, offsetY] = [(bestX - leftPadding) / SUPERSAMPLE_SCALE, (bestY - baselineY) / SUPERSAMPLE_SCALE];
  const [cosSlant, sinSlant] = [Math.cos(word.slantRadians), Math.sin(word.slantRadians)];
  return {
    centerPagePixel: [
      word.baselineX + offsetX * cosSlant - offsetY * sinSlant,
      word.baselineY + offsetX * sinSlant + offsetY * cosSlant,
    ],
    clearanceRadiusPx: Math.max(1, readNumber(distanceToInkEdge, bestPixelIndex)) / SUPERSAMPLE_SCALE,
  };
}

export class SharpWordMaskCanvas {
  readonly canvas: HTMLCanvasElement;
  readonly #context: CanvasRenderingContext2D;

  constructor(width: number, height: number) {
    this.canvas = Object.assign(document.createElement("canvas"), { width, height });
    const context = this.canvas.getContext("2d");
    if (!context) throw new Error("No canvas");
    this.#context = context;
  }

  renderProjectedWord(
    word: PlacedWord,
    typeface: { fontSize: number; fontFamily: string },
    projectPagePixelToScreen: (pagePixel: Point) => Point,
    cameraMagnification: number,
  ): void {
    const context = this.#context;
    const [originScreen, rightBasisScreen, downBasisScreen] = [
      projectPagePixelToScreen([word.baselineX, word.baselineY]),
      projectPagePixelToScreen([word.baselineX + 100, word.baselineY]),
      projectPagePixelToScreen([word.baselineX, word.baselineY + 100]),
    ];
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.filter = "none";
    context.fillStyle = "#000";
    context.fillRect(0, 0, this.canvas.width, this.canvas.height);
    const basisStep = (projectedBasis: Point, axis: 0 | 1): number => (projectedBasis[axis] - originScreen[axis]) / 100;
    context.setTransform(
      basisStep(rightBasisScreen, 0),
      basisStep(rightBasisScreen, 1),
      basisStep(downBasisScreen, 0),
      basisStep(downBasisScreen, 1),
      ...originScreen,
    );
    context.rotate(word.slantRadians);
    context.fillStyle = "#fff";
    context.font = `${typeface.fontSize}px ${typeface.fontFamily}`;
    context.textRendering = PREVENT_SUBPIXEL_GLYPH_JITTER;
    if (cameraMagnification > 1.02) context.filter = `blur(${clamp((cameraMagnification - 1) * 0.22, 0, 9)}px)`;
    context.fillText(word.text, 0, 0);
  }
}
