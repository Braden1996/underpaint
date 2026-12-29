import type { PlacedWord } from "./layout.ts";
import { deterministicRandom, mix, readNumber, smooth } from "./math.ts";
import { PAGE_PIXEL_SIZE } from "./sets.ts";

export const SPREAD_GRID_WIDTH = 300;
export const SPREAD_GRID_HEIGHT = 420;

export type IgnitionPoint = readonly [normalizedX: number, normalizedY: number, delay: number];

export interface BurnSpreadMap {
  readonly arrivalTimeGrid: Float32Array;
  readonly finalArrivalTime: number;
}

const UPWARD_CLIMB_COST_BIAS = 0.38;
const STROKE_IGNITION_FRACTIONS = [0.1, 0.3, 0.5, 0.7, 0.9] as const;

class MinPriorityQueue {
  readonly #priorities: number[] = [];
  readonly #cellIndices: number[] = [];

  push(priority: number, cellIndex: number): void {
    let index = this.#priorities.length;
    while (index > 0) {
      const parentIndex = (index - 1) >> 1;
      if (readNumber(this.#priorities, parentIndex) <= priority) break;
      this.#copyEntry(index, parentIndex);
      index = parentIndex;
    }
    this.#priorities[index] = priority;
    this.#cellIndices[index] = cellIndex;
  }

  popMin(): readonly [number, number] | undefined {
    const [topPriority, topCell] = [this.#priorities[0], this.#cellIndices[0]];
    const [lastPriority, lastCell] = [this.#priorities.pop(), this.#cellIndices.pop()];
    if (topPriority === undefined || topCell === undefined || lastPriority === undefined || lastCell === undefined) {
      return undefined;
    }
    const size = this.#priorities.length;
    if (size === 0) return [topPriority, topCell];
    let index = 0;
    for (let childIndex = 1; childIndex < size; childIndex = 2 * index + 1) {
      if (
        childIndex + 1 < size &&
        readNumber(this.#priorities, childIndex + 1) < readNumber(this.#priorities, childIndex)
      ) {
        childIndex++;
      }
      if (readNumber(this.#priorities, childIndex) >= lastPriority) break;
      this.#copyEntry(index, childIndex);
      index = childIndex;
    }
    this.#priorities[index] = lastPriority;
    this.#cellIndices[index] = lastCell;
    return [topPriority, topCell];
  }

  #copyEntry(destination: number, source: number): void {
    this.#priorities[destination] = readNumber(this.#priorities, source);
    this.#cellIndices[destination] = readNumber(this.#cellIndices, source);
  }
}

function buildPaperWeaknessBurnSpeedGrid(seed: number): Float32Array {
  const latticeValue = (x: number, y: number): number => deterministicRandom(x * 17.3 + y * 91.7 + seed);
  const valueNoise = (x: number, y: number): number => {
    const [gridX, gridY, u, v] = [Math.floor(x), Math.floor(y), smooth(x % 1), smooth(y % 1)];
    return mix(
      mix(latticeValue(gridX, gridY), latticeValue(gridX + 1, gridY), u),
      mix(latticeValue(gridX, gridY + 1), latticeValue(gridX + 1, gridY + 1), u),
      v,
    );
  };
  return Float32Array.from({ length: SPREAD_GRID_WIDTH * SPREAD_GRID_HEIGHT }, (_, cellIndex) => {
    const [u, v] = [
      (cellIndex % SPREAD_GRID_WIDTH) / SPREAD_GRID_WIDTH,
      Math.floor(cellIndex / SPREAD_GRID_WIDTH) / SPREAD_GRID_HEIGHT,
    ];
    const paperWeakness =
      valueNoise(u * 5, v * 5) * 0.55 + valueNoise(u * 13, v * 13) * 0.3 + valueNoise(u * 34, v * 34) * 0.15;
    return Math.exp((paperWeakness - 0.5) * 3.4);
  });
}

export function computeFireSpreadGrid(ignitionPoints: readonly IgnitionPoint[], seed: number): BurnSpreadMap {
  const burnSpeedGrid = buildPaperWeaknessBurnSpeedGrid(seed);
  const arrivalTimeGrid = new Float32Array(SPREAD_GRID_WIDTH * SPREAD_GRID_HEIGHT).fill(1e9);
  const frontier = new MinPriorityQueue();
  for (const [normalizedX, normalizedY, delay] of ignitionPoints) {
    const cellIndex =
      Math.round(normalizedY * (SPREAD_GRID_HEIGHT - 1)) * SPREAD_GRID_WIDTH +
      Math.round(normalizedX * (SPREAD_GRID_WIDTH - 1));
    arrivalTimeGrid[cellIndex] = delay;
    frontier.push(delay, cellIndex);
  }
  const neighborSteps: { dx: number; dy: number; directionalCost: number }[] = [];
  for (let dy = -2; dy <= 2; dy++) {
    for (let dx = -2; dx <= 2; dx++) {
      const distance = Math.hypot(dx, dy);
      if (distance > 0) {
        neighborSteps.push({ dx, dy, directionalCost: (distance + UPWARD_CLIMB_COST_BIAS * dy) / SPREAD_GRID_WIDTH });
      }
    }
  }
  for (let current = frontier.popMin(); current; current = frontier.popMin()) {
    const [arrivalTime, cellIndex] = current;
    if (arrivalTime > readNumber(arrivalTimeGrid, cellIndex)) continue;
    for (const { dx, dy, directionalCost } of neighborSteps) {
      const [nextX, nextY] = [(cellIndex % SPREAD_GRID_WIDTH) + dx, Math.floor(cellIndex / SPREAD_GRID_WIDTH) + dy];
      if (nextX < 0 || nextY < 0 || nextX >= SPREAD_GRID_WIDTH || nextY >= SPREAD_GRID_HEIGHT) continue;
      const nextCell = nextY * SPREAD_GRID_WIDTH + nextX;
      const candidateArrival = Math.fround(arrivalTime + directionalCost / readNumber(burnSpeedGrid, nextCell));
      if (candidateArrival >= readNumber(arrivalTimeGrid, nextCell)) continue;
      arrivalTimeGrid[nextCell] = candidateArrival;
      frontier.push(candidateArrival, nextCell);
    }
  }
  return {
    arrivalTimeGrid,
    finalArrivalTime: arrivalTimeGrid.reduce((latest, time) => Math.max(latest, time), 0),
  };
}

export function buildKeyWordIgnitionPoints(words: readonly PlacedWord[], fontSize: number): IgnitionPoint[] {
  const keyWords = words.filter((word) => Boolean(word.key));
  return keyWords.flatMap((word, wordOrder) =>
    STROKE_IGNITION_FRACTIONS.map((fractionAcrossWord, strokeIndex) => {
      const pageX = word.baselineX + word.width * fractionAcrossWord;
      const pageY = word.baselineY - fontSize * (0.2 + 0.35 * deterministicRandom(wordOrder * 5 + strokeIndex));
      const sequentialDelay = wordOrder * 0.05 + 0.06 * deterministicRandom(wordOrder * 7 + strokeIndex * 3);
      return [pageX / PAGE_PIXEL_SIZE.width, pageY / PAGE_PIXEL_SIZE.height, sequentialDelay] as const;
    }),
  );
}
