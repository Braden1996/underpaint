interface Page {
  readonly width: number;
  readonly height: number;
  readonly data: Uint8ClampedArray;
}

const PAGE_CHANNEL_PEN_TIME = 0;
const PAGE_CHANNEL_INK_ALPHA = 1;
const PAGE_CHANNEL_SOFT_HALO = 2;
const PAGE_CHANNEL_OPAQUE_ALPHA = 3;
const INK_THRESHOLD_ALPHA = 24;
const DEFAULT_HALO_HEIGHT_RATIO = 0.045;
const SOFT_HALO_GAIN = 2.2;
const BOX_BLUR_PASSES = 3;
const EAST_HEADING_INDEX = 2;
const HEADING_TURN_PREFERENCE = [0, -1, 1, -2, 2, -3, 3, 4] as const;
const FORK_START_PENALTY = 4;
const ROW_WEIGHT_FOR_LEFT_TO_RIGHT = 0.29;

const clampUnit = (value: number): number => Math.min(1, Math.max(0, value));
const readAt = (list: ArrayLike<number>, index: number): number => list[index] ?? 0;

function thinMaskToCenterlineSkeleton(
  mask: Uint8Array,
  strokePixels: readonly number[],
  eightNeighbors: readonly number[],
): void {
  for (let changed = true; changed;) {
    changed = false;
    for (const subIteration of [0, 1]) {
      const removable = strokePixels.filter((pixel) => {
        if (readAt(mask, pixel) === 0) return false;
        const ring = eightNeighbors.map((offset) => readAt(mask, pixel + offset));
        const neighborCount = ring.reduce((sum, bit) => sum + bit, 0);
        const zeroToOneTransitions = ring.filter((bit, i) => bit === 0 && ring[(i + 1) % 8] === 1).length;
        if (neighborCount < 2 || neighborCount > 6 || zeroToOneTransitions !== 1) return false;
        const [north = 0, , east = 0, , south = 0, , west = 0] = ring;
        return subIteration !== 0 ? north * west * (east + south) === 0 : east * south * (north + west) === 0;
      });
      for (const pixel of removable) mask[pixel] = 0;
      changed ||= removable.length > 0;
    }
  }
}

function findConnectedStrokesLeftToRight(
  inkMask: Uint8Array,
  width: number,
  eightNeighbors: readonly number[],
): number[][] {
  const visited = new Uint8Array(inkMask.length);
  const components: { leftmostX: number; pixels: number[] }[] = [];
  for (let start = 0; start < inkMask.length; start++) {
    if (readAt(visited, start) !== 0 || readAt(inkMask, start) === 0) continue;
    const pixels = [start];
    let leftmostX = start % width;
    visited[start] = 1;
    for (const current of pixels) {
      leftmostX = Math.min(leftmostX, current % width);
      for (const offset of eightNeighbors) {
        if (readAt(visited, current + offset) !== 0 || readAt(inkMask, current + offset) === 0) continue;
        visited[current + offset] = 1;
        pixels.push(current + offset);
      }
    }
    components.push({ leftmostX, pixels });
  }
  return components.toSorted((a, b) => a.leftmostX - b.leftmostX).map((component) => component.pixels);
}

function traceSkeletonLeftToRight(
  remainingPoints: Set<number>,
  width: number,
  eightNeighbors: readonly number[],
): number[] {
  const orderedPath: number[] = [];
  const startPreferenceCost = (pixel: number): number =>
    (pixel % width) +
    Math.floor(pixel / width) * ROW_WEIGHT_FOR_LEFT_TO_RIGHT +
    (eightNeighbors.filter((offset) => remainingPoints.has(pixel + offset)).length > 1 ? FORK_START_PENALTY : 0);
  const nextHeadingFrom = (pixel: number, heading: number): number | undefined =>
    HEADING_TURN_PREFERENCE.map((turn) => (turn + heading + 8) % 8).find((dir) =>
      remainingPoints.has(pixel + (eightNeighbors[dir] ?? 0)),
    );
  while (remainingPoints.size > 0) {
    let bestStart = -1;
    let lowestCost = Infinity;
    for (const pixel of remainingPoints) {
      const score = startPreferenceCost(pixel);
      if (score < lowestCost) [bestStart, lowestCost] = [pixel, score];
    }
    let heading = EAST_HEADING_INDEX;
    for (let current = bestStart; remainingPoints.delete(current);) {
      orderedPath.push(current);
      const nextHeading = nextHeadingFrom(current, heading);
      if (nextHeading === undefined) break;
      heading = nextHeading;
      current += eightNeighbors[nextHeading] ?? 0;
    }
  }
  return orderedPath;
}

function threePassBoxBlur(source: Float32Array, width: number, height: number, radius: number): Float32Array {
  let buffer = source;
  const blurAxis = (lineCount: number, lineLength: number, lineStride: number, step: number): void => {
    const next = new Float32Array(buffer.length);
    const sampleOf = (line: number, i: number): number =>
      i < 0 || i >= lineLength ? 0 : readAt(buffer, line * lineStride + i * step);
    for (let line = 0; line < lineCount; line++) {
      let windowSum = 0;
      for (let i = -radius; i <= radius; i++) windowSum += sampleOf(line, i);
      for (let i = 0; i < lineLength; i++) {
        next[line * lineStride + i * step] = windowSum / (2 * radius + 1);
        windowSum += sampleOf(line, i + radius + 1) - sampleOf(line, i - radius);
      }
    }
    buffer = next;
  };
  for (let pass = 0; pass < BOX_BLUR_PASSES; pass++) {
    blurAxis(height, width, width, 1);
    blurAxis(width, height, 1, width);
  }
  return buffer;
}

function propagateStrokeTimeToInkWidth(
  penTimeByPixel: Float32Array,
  strokeCenterline: readonly number[],
  inkMask: Uint8Array,
  eightNeighbors: readonly number[],
): void {
  const frontier = [...strokeCenterline];
  for (const pixel of frontier)
    for (const offset of eightNeighbors) {
      if (readAt(inkMask, pixel + offset) === 0 || readAt(penTimeByPixel, pixel + offset) >= 0) continue;
      penTimeByPixel[pixel + offset] = readAt(penTimeByPixel, pixel);
      frontier.push(pixel + offset);
    }
}

function propagateInkTimeIntoHaloMargin(penTimeByPixel: Float32Array, width: number): void {
  const frontier: number[] = [];
  for (let pixel = 0; pixel < penTimeByPixel.length; pixel++)
    if (readAt(penTimeByPixel, pixel) >= 0) frontier.push(pixel);
  const fourNeighbors = [-width, 1, width, -1];
  for (const pixel of frontier)
    for (const offset of fourNeighbors) {
      const neighbor = pixel + offset;
      if (
        neighbor < 0 ||
        neighbor >= penTimeByPixel.length ||
        Math.abs((neighbor % width) - (pixel % width)) > 1 ||
        readAt(penTimeByPixel, neighbor) >= 0
      )
        continue;
      penTimeByPixel[neighbor] = readAt(penTimeByPixel, pixel);
      frontier.push(neighbor);
    }
}

export function page(
  alpha: ArrayLike<number>,
  width: number,
  height: number,
  options: { readonly halo?: number } = {},
): Page {
  const { halo = height * DEFAULT_HALO_HEIGHT_RATIO } = options;
  const eightNeighbors = [-width, 1 - width, 1, 1 + width, width, width - 1, -1, -width - 1];
  const inkMask = new Uint8Array(width * height);
  for (let y = 1; y < height - 1; y++)
    for (let x = 1; x < width - 1; x++)
      inkMask[y * width + x] = readAt(alpha, y * width + x) > INK_THRESHOLD_ALPHA ? 1 : 0;
  const connectedStrokes = findConnectedStrokesLeftToRight(inkMask, width, eightNeighbors);
  const skeletonMask = Uint8Array.from(inkMask);
  const strokePaths = connectedStrokes.map((strokePixels) => {
    thinMaskToCenterlineSkeleton(skeletonMask, strokePixels, eightNeighbors);
    const skeletonPoints = new Set(strokePixels.filter((pixel) => Boolean(skeletonMask[pixel])));
    return traceSkeletonLeftToRight(
      skeletonPoints.size > 0 ? skeletonPoints : new Set(strokePixels.slice(0, 1)),
      width,
      eightNeighbors,
    );
  });
  const totalSkeletonPixels = strokePaths.reduce((count, path) => count + path.length, 0);
  const penTimeByPixel = new Float32Array(width * height).fill(-1);
  let stepIndex = 0;
  for (const path of strokePaths) {
    for (const pixel of path) penTimeByPixel[pixel] = stepIndex++ / Math.max(1, totalSkeletonPixels - 1);
    propagateStrokeTimeToInkWidth(penTimeByPixel, path, inkMask, eightNeighbors);
  }
  const inkCoverage = Float32Array.from({ length: width * height }, (_, pixel) => readAt(alpha, pixel) / 255);
  const softHalo = threePassBoxBlur(inkCoverage, width, height, Math.max(1, Math.round(halo)));
  propagateInkTimeIntoHaloMargin(penTimeByPixel, width);
  const encodedChannels = new Uint8ClampedArray(width * height * 4);
  for (let pixel = 0; pixel < width * height; pixel++) {
    encodedChannels[4 * pixel + PAGE_CHANNEL_PEN_TIME] = Math.round(clampUnit(readAt(penTimeByPixel, pixel)) * 255);
    encodedChannels[4 * pixel + PAGE_CHANNEL_INK_ALPHA] = Math.round(readAt(inkCoverage, pixel) * 255);
    encodedChannels[4 * pixel + PAGE_CHANNEL_SOFT_HALO] = Math.round(
      clampUnit(readAt(softHalo, pixel) * SOFT_HALO_GAIN) * 255,
    );
    encodedChannels[4 * pixel + PAGE_CHANNEL_OPAQUE_ALPHA] = 255;
  }
  return { width, height, data: encodedChannels };
}
