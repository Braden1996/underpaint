import { page } from "./ink.ts";
import { clamp } from "./math.ts";

const INFINITE_SQUARED_DISTANCE = 1e9;
const LEFT_TO_RIGHT_READING_WEIGHT = 0.8;
const PEN_STROKE_ORDER_WEIGHT = 0.2;

const readByteOrNumber = (list: ArrayLike<number>, index: number): number => list[index] ?? 0;

function felzenszwalbNearestPixelTransform(
  inkAlpha: ArrayLike<number>,
  width: number,
  height: number,
  matchInsideInk: boolean,
): { squaredDistance: Float32Array; nearestPixelIndex: Int32Array } {
  const columnSquaredDist = new Float32Array(width * height).fill(INFINITE_SQUARED_DISTANCE);
  const columnNearestIndex = new Int32Array(width * height);
  for (let x = 0; x < width; x++) {
    for (const stepY of [1, -1]) {
      let lastMatchingY = -1;
      for (let i = 0; i < height; i++) {
        const y = stepY > 0 ? i : height - 1 - i;
        const pixelIndex = y * width + x;
        if (readByteOrNumber(inkAlpha, pixelIndex) > 127 === matchInsideInk) lastMatchingY = y;
        if (lastMatchingY < 0 || (lastMatchingY - y) ** 2 >= readByteOrNumber(columnSquaredDist, pixelIndex)) continue;
        columnSquaredDist[pixelIndex] = (lastMatchingY - y) ** 2;
        columnNearestIndex[pixelIndex] = lastMatchingY * width + x;
      }
    }
  }
  const squaredDistance = new Float32Array(width * height);
  const nearestPixelIndex = new Int32Array(width * height);
  const parabolaSites = new Int32Array(width);
  const envelopeBoundaries = new Float32Array(width + 1);
  for (let y = 0; y < height; y++) {
    const rowOffset = y * width;
    const parabolaHeight = (x: number): number => readByteOrNumber(columnSquaredDist, rowOffset + x) + x * x;
    let envelopeCount = 0;
    parabolaSites[0] = 0;
    envelopeBoundaries[0] = -INFINITE_SQUARED_DISTANCE;
    envelopeBoundaries[1] = INFINITE_SQUARED_DISTANCE;
    for (let x = 1; x < width; x++) {
      let intersectionX = 0;
      for (;;) {
        const siteX = readByteOrNumber(parabolaSites, envelopeCount);
        intersectionX = (parabolaHeight(x) - parabolaHeight(siteX)) / (2 * x - 2 * siteX);
        if (intersectionX > readByteOrNumber(envelopeBoundaries, envelopeCount) || envelopeCount === 0) break;
        envelopeCount--;
      }
      envelopeCount++;
      parabolaSites[envelopeCount] = x;
      envelopeBoundaries[envelopeCount] = intersectionX;
      envelopeBoundaries[envelopeCount + 1] = INFINITE_SQUARED_DISTANCE;
    }
    envelopeCount = 0;
    for (let x = 0; x < width; x++) {
      while (readByteOrNumber(envelopeBoundaries, envelopeCount + 1) < x) envelopeCount++;
      const siteX = readByteOrNumber(parabolaSites, envelopeCount);
      squaredDistance[rowOffset + x] = (x - siteX) ** 2 + readByteOrNumber(columnSquaredDist, rowOffset + siteX);
      nearestPixelIndex[rowOffset + x] = readByteOrNumber(columnNearestIndex, rowOffset + siteX);
    }
  }
  return { squaredDistance, nearestPixelIndex };
}

export function packWordDistanceAndTimingField(
  inkAlpha: ArrayLike<number>,
  width: number,
  height: number,
  { margin, advance, glowReachPx }: { margin: number; advance: number; glowReachPx: number },
): Uint8Array {
  const penStrokeProgress = page(inkAlpha, width, height, { halo: 2 });
  const toNearestInk = felzenszwalbNearestPixelTransform(inkAlpha, width, height, true);
  const toNearestBackground = felzenszwalbNearestPixelTransform(inkAlpha, width, height, false);
  const packedRgba = new Uint8Array(width * height * 4);
  for (let pixelIndex = 0; pixelIndex < width * height; pixelIndex++) {
    const inkCover = readByteOrNumber(inkAlpha, pixelIndex);
    const signedEdgeDistance =
      inkCover > 127
        ? 1 - inkCover / 255 - Math.sqrt(readByteOrNumber(toNearestBackground.squaredDistance, pixelIndex))
        : Math.sqrt(readByteOrNumber(toNearestInk.squaredDistance, pixelIndex)) - 0.5;
    const nearestStrokePixel = readByteOrNumber(toNearestInk.nearestPixelIndex, pixelIndex);
    const horizontalReadFraction = clamp(((nearestStrokePixel % width) - margin) / advance);
    const strokeOrderFraction = readByteOrNumber(penStrokeProgress.data, nearestStrokePixel * 4) / 255;
    packedRgba[pixelIndex * 4] =
      255 *
      clamp(LEFT_TO_RIGHT_READING_WEIGHT * horizontalReadFraction + PEN_STROKE_ORDER_WEIGHT * strokeOrderFraction);
    packedRgba[pixelIndex * 4 + 1] = inkCover;
    packedRgba[pixelIndex * 4 + 2] = 255 * clamp((signedEdgeDistance / glowReachPx) * 0.5 + 0.5);
    packedRgba[pixelIndex * 4 + 3] = 255;
  }
  return packedRgba;
}
