import { addAt, deterministicRandom, readNumber } from "./math.ts";
import { PAGE_ASPECT_RATIO } from "./sets.ts";

export const CLOTH_COLS = 57;
export const CLOTH_ROWS = 79;
const VERTEX_COUNT = CLOTH_COLS * CLOTH_ROWS;
const MIN_SELF_SEPARATION = 0.0165;
const CREASE_PATCH_COUNT = 70;
const BEND_ONLY_STIFFNESS_THRESHOLD = 0.6;
const HARD_CREASE_COMPRESSION_RATIO = 0.8;
const CREASE_RETENTION_RATE = 0.35;
const VERLET_DAMPING = 0.985;
const CONSTRAINT_SOLVER_ITERATIONS = 12;

interface SpringLink {
  readonly offsetA: number;
  readonly offsetB: number;
  restLength: number;
  readonly stiffness: number;
}

const vertexDistance = (positions: Float32Array, offsetA: number, offsetB: number): number =>
  Math.hypot(
    readNumber(positions, offsetA) - readNumber(positions, offsetB),
    readNumber(positions, offsetA + 1) - readNumber(positions, offsetB + 1),
    readNumber(positions, offsetA + 2) - readNumber(positions, offsetB + 2),
  );

const HALF_NEIGHBOR_CELL_OFFSETS: readonly (readonly [number, number, number])[] = [-1, 0, 1]
  .flatMap((dx) => [-1, 0, 1].flatMap((dy) => [-1, 0, 1].map((dz) => [dx, dy, dz] as const)))
  .filter(([dx, dy, dz]) => dx * 9 + dy * 3 + dz >= 0);

export class PaperCloth {
  readonly points: Float32Array = new Float32Array(VERTEX_COUNT * 3);
  readonly previousPoints: Float32Array;
  readonly flatCreasePatchByVertex: Int16Array = new Int16Array(VERTEX_COUNT);
  readonly targetBallDepthByPatch: readonly number[];
  readonly #links: SpringLink[] = [];
  readonly #spatialHashBuckets = new Map<number, number[]>();

  constructor(seed: number) {
    const positions = this.points;
    for (let row = 0; row < CLOTH_ROWS; row++) {
      for (let col = 0; col < CLOTH_COLS; col++) {
        const wave = 0.012 * Math.sin(col * 0.31 + seed) * Math.cos(row * 0.23);
        const grain = 0.004 * (deterministicRandom(col * 7 + row * 131 + seed) - 0.5);
        positions.set(
          [col / (CLOTH_COLS - 1) - 0.5, (0.5 - row / (CLOTH_ROWS - 1)) * PAGE_ASPECT_RATIO, wave + grain],
          (row * CLOTH_COLS + col) * 3,
        );
      }
    }
    this.previousPoints = positions.slice();
    const patchCenters = Array.from({ length: CREASE_PATCH_COUNT }, (_, patchIndex) => [
      deterministicRandom(patchIndex + seed) * CLOTH_COLS,
      deterministicRandom(patchIndex * 3 + seed + 9) * CLOTH_ROWS,
    ]);
    for (let vertex = 0; vertex < VERTEX_COUNT; vertex++) {
      let nearestDistanceSq = Infinity;
      for (const [patchIndex, center] of patchCenters.entries()) {
        const distanceSq =
          (readNumber(center, 0) - (vertex % CLOTH_COLS)) ** 2 +
          (readNumber(center, 1) - Math.floor(vertex / CLOTH_COLS)) ** 2;
        if (distanceSq < nearestDistanceSq) {
          nearestDistanceSq = distanceSq;
          this.flatCreasePatchByVertex[vertex] = patchIndex;
        }
      }
    }
    this.targetBallDepthByPatch = patchCenters.map(
      (_, patchIndex) =>
        Math.cbrt(deterministicRandom(patchIndex * 11 + seed)) * (deterministicRandom(patchIndex * 7 + seed) * 2 - 1),
    );
    this.#buildStructuralAndBendLinks();
  }

  #buildStructuralAndBendLinks(): void {
    const positions = this.points;
    const addLink = (vertexA: number, vertexB: number, stiffness: number): void => {
      const restLength = Math.hypot(
        readNumber(positions, vertexA * 3) - readNumber(positions, vertexB * 3),
        readNumber(positions, vertexA * 3 + 1) - readNumber(positions, vertexB * 3 + 1),
      );
      this.#links.push({ offsetA: vertexA * 3, offsetB: vertexB * 3, restLength, stiffness });
    };
    for (let row = 0; row < CLOTH_ROWS; row++) {
      for (let col = 0; col < CLOTH_COLS; col++) {
        const vertex = row * CLOTH_COLS + col;
        const hasRight = col + 1 < CLOTH_COLS;
        const hasBelow = row + 1 < CLOTH_ROWS;
        if (hasRight) addLink(vertex, vertex + 1, 1);
        if (hasBelow) addLink(vertex, vertex + CLOTH_COLS, 1);
        if (hasRight && hasBelow) {
          addLink(vertex, vertex + CLOTH_COLS + 1, 0.7);
          addLink(vertex + 1, vertex + CLOTH_COLS, 0.7);
        }
        const bendStiffness = (otherVertex: number): number =>
          this.flatCreasePatchByVertex[vertex] === this.flatCreasePatchByVertex[otherVertex] ? 0.42 : 0.01;
        for (const span of [2, 4]) {
          if (col + span < CLOTH_COLS) addLink(vertex, vertex + span, bendStiffness(vertex + span));
          if (row + span < CLOTH_ROWS) {
            addLink(vertex, vertex + span * CLOTH_COLS, bendStiffness(vertex + span * CLOTH_COLS));
          }
        }
      }
    }
  }

  step(applyExternalForces: (positions: Float32Array, previousPositions: Float32Array) => void): void {
    const positions = this.points;
    const previous = this.previousPoints;
    for (let index = 0; index < positions.length; index++) {
      const current = readNumber(positions, index);
      positions[index] = current + (current - readNumber(previous, index)) * VERLET_DAMPING;
      previous[index] = current;
    }
    applyExternalForces(positions, previous);
    for (let round = 0; round < CONSTRAINT_SOLVER_ITERATIONS; round++) {
      this.#satisfySpringConstraints();
      if (round % 5 === 4) this.#resolveSelfCollisionsUsingSpatialHash();
    }
    this.#retainHardCreases();
  }

  #satisfySpringConstraints(): void {
    const positions = this.points;
    for (const { offsetA, offsetB, restLength, stiffness } of this.#links) {
      const dx = readNumber(positions, offsetB) - readNumber(positions, offsetA);
      const dy = readNumber(positions, offsetB + 1) - readNumber(positions, offsetA + 1);
      const dz = readNumber(positions, offsetB + 2) - readNumber(positions, offsetA + 2);
      const currentSpan = Math.sqrt(dx * dx + dy * dy + dz * dz) + 1e-9;
      const isBendResistanceOnly = stiffness < BEND_ONLY_STIFFNESS_THRESHOLD;
      if (isBendResistanceOnly && currentSpan >= restLength) continue;
      const correction = ((currentSpan - restLength) / currentSpan) * 0.5 * stiffness;
      addAt(positions, offsetA, dx * correction);
      addAt(positions, offsetA + 1, dy * correction);
      addAt(positions, offsetA + 2, dz * correction);
      addAt(positions, offsetB, -dx * correction);
      addAt(positions, offsetB + 1, -dy * correction);
      addAt(positions, offsetB + 2, -dz * correction);
    }
  }

  #retainHardCreases(): void {
    const positions = this.points;
    for (const link of this.#links) {
      if (link.stiffness >= BEND_ONLY_STIFFNESS_THRESHOLD) continue;
      const currentSpan = vertexDistance(positions, link.offsetA, link.offsetB);
      if (currentSpan < link.restLength * HARD_CREASE_COMPRESSION_RATIO) {
        link.restLength += (currentSpan / HARD_CREASE_COMPRESSION_RATIO - link.restLength) * CREASE_RETENTION_RATE;
      }
    }
  }

  #resolveSelfCollisionsUsingSpatialHash(): void {
    const positions = this.points;
    const buckets = this.#spatialHashBuckets;
    buckets.clear();
    const cellCoord = (offset: number): number => Math.floor(readNumber(positions, offset) / MIN_SELF_SEPARATION) + 512;
    for (let vertex = 0; vertex < VERTEX_COUNT; vertex++) {
      const key = (cellCoord(vertex * 3) << 20) | (cellCoord(vertex * 3 + 1) << 10) | cellCoord(vertex * 3 + 2);
      const bucket = buckets.get(key);
      if (bucket) bucket.push(vertex);
      else buckets.set(key, [vertex]);
    }
    for (const [key, bucket] of buckets) {
      const [cellX, cellY, cellZ] = [key >> 20, (key >> 10) & 1023, key & 1023];
      for (const [dx, dy, dz] of HALF_NEIGHBOR_CELL_OFFSETS) {
        const neighborBucket = buckets.get(((cellX + dx) << 20) | ((cellY + dy) << 10) | (cellZ + dz));
        if (!neighborBucket) continue;
        for (const vertexA of bucket) {
          for (const vertexB of neighborBucket) {
            if (neighborBucket !== bucket || vertexB > vertexA) this.#pushOverlappingVerticesApart(vertexA, vertexB);
          }
        }
      }
    }
  }

  #pushOverlappingVerticesApart(vertexA: number, vertexB: number): void {
    const adjacentInGrid =
      Math.abs((vertexA % CLOTH_COLS) - (vertexB % CLOTH_COLS)) < 2 &&
      Math.abs(Math.floor(vertexA / CLOTH_COLS) - Math.floor(vertexB / CLOTH_COLS)) < 2;
    if (adjacentInGrid) return;
    const positions = this.points;
    const span = vertexDistance(positions, vertexA * 3, vertexB * 3);
    if (span >= MIN_SELF_SEPARATION || span < 1e-6) return;
    const pushFactor = ((MIN_SELF_SEPARATION - span) / span) * 0.4;
    for (let axis = 0; axis < 3; axis++) {
      const push = (readNumber(positions, vertexB * 3 + axis) - readNumber(positions, vertexA * 3 + axis)) * pushFactor;
      addAt(positions, vertexA * 3 + axis, -push);
      addAt(positions, vertexB * 3 + axis, push);
    }
  }
}
