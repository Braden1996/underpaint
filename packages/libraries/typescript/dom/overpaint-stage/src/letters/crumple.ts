import { PaperCloth } from "./cloth.ts";
import { addAt, clamp, deterministicRandom, mix, readNumber, smooth } from "./math.ts";

const KEYFRAME_COUNT = 120;
const SUBSTEPS_PER_KEYFRAME = 4;
const CLOSING_HAND_COUNT = 11;
const POLAR_DECOMPOSITION_ITERATIONS = 30;

type VertexPositions = Float32Array;

export interface CrumpleSequence {
  readonly keyframes: readonly VertexPositions[];
  readonly cumulativeVertexTravel: readonly number[];
}

interface ClosingHand {
  readonly x: number;
  readonly y: number;
  readonly z: number;
  readonly startDelay: number;
  readonly radius: number;
}

function createClosingHands(seed: number): ClosingHand[] {
  return Array.from({ length: CLOSING_HAND_COUNT }, (_, index) => {
    const angle = (index / CLOSING_HAND_COUNT) * 6.283 + deterministicRandom(index + seed) * 0.5;
    const sideSign = index % 2 !== 0 ? -1 : 1;
    return {
      x: Math.cos(angle) * 0.78,
      y: Math.sin(angle) * 0.837,
      z: sideSign * (0.15 + 0.5 * deterministicRandom(index * 5 + seed)) * 0.8,
      startDelay: deterministicRandom(index * 9 + seed) * 0.11,
      radius: 0.12 + 0.06 * deterministicRandom(index),
    };
  });
}

export function simulatePaperCrumple(seed: number): CrumpleSequence {
  const cloth = new PaperCloth(seed);
  const closingHands = createClosingHands(seed);
  const keyframes: VertexPositions[] = [cloth.points.slice()];
  for (let keyframe = 0; keyframe < KEYFRAME_COUNT; keyframe++) {
    for (let substep = 1; substep <= SUBSTEPS_PER_KEYFRAME; substep++) {
      const progress = (keyframe + substep / SUBSTEPS_PER_KEYFRAME) / KEYFRAME_COUNT;
      const boundingBallRadius = mix(0.93, 0.235, smooth(progress / 0.8));
      const patchDepthPull = progress < 0.92 ? 0.016 * smooth((progress - 0.28) / 0.42) : 0;
      cloth.step((positions, previousPositions) => {
        clampVerticesInsideBoundingSphere(positions, previousPositions, boundingBallRadius);
        for (const [vertex, patch] of cloth.flatCreasePatchByVertex.entries()) {
          const zOffset = vertex * 3 + 2;
          const targetZ = readNumber(cloth.targetBallDepthByPatch, patch) * boundingBallRadius * 0.75;
          addAt(positions, zOffset, (targetZ - readNumber(positions, zOffset)) * patchDepthPull);
        }
        if (progress > 0.84) return;
        for (const hand of closingHands) {
          const radialFactor = 1 - clamp((progress - hand.startDelay) / 0.62) * 0.86;
          indentSheetWithHandSphere(
            positions,
            [hand.x * radialFactor, hand.y * radialFactor, hand.z * radialFactor],
            hand.radius,
          );
        }
      });
    }
    keyframes.push(cloth.points.slice());
  }
  removeGlobalRotationAndDrift(keyframes);
  const cumulativeVertexTravel = [0];
  for (const [index, keyframe] of keyframes.entries()) {
    const previous = keyframes[index - 1];
    if (!previous) continue;
    let totalDisplacement = 0;
    for (let offset = 0; offset < keyframe.length; offset += 3) {
      totalDisplacement += Math.hypot(
        ...[0, 1, 2].map((axis) => readNumber(keyframe, offset + axis) - readNumber(previous, offset + axis)),
      );
    }
    cumulativeVertexTravel.push(
      readNumber(cumulativeVertexTravel, index - 1) + (totalDisplacement * 3) / keyframe.length,
    );
  }
  return { keyframes, cumulativeVertexTravel };
}

export function interpolateCrumpleAtProgress(
  { keyframes, cumulativeVertexTravel }: CrumpleSequence,
  normalizedProgress: number,
): VertexPositions {
  const targetTravel = (cumulativeVertexTravel.at(-1) ?? 0) * clamp(normalizedProgress);
  let segmentIndex = 0;
  while (
    segmentIndex < cumulativeVertexTravel.length - 2 &&
    readNumber(cumulativeVertexTravel, segmentIndex + 1) < targetTravel
  ) {
    segmentIndex++;
  }
  const [fromShape, toShape] = [keyframes[segmentIndex], keyframes[segmentIndex + 1]];
  if (!fromShape || !toShape) throw new Error("No shape");
  const segmentStart = readNumber(cumulativeVertexTravel, segmentIndex);
  const segmentEnd = readNumber(cumulativeVertexTravel, segmentIndex + 1);
  const blend = clamp((targetTravel - segmentStart) / (segmentEnd - segmentStart + 1e-9));
  return fromShape.map((coord, offset) => mix(coord, readNumber(toShape, offset), blend));
}

function clampVerticesInsideBoundingSphere(
  positions: VertexPositions,
  previousPositions: VertexPositions,
  maxRadius: number,
): void {
  for (let offset = 0; offset < positions.length; offset += 3) {
    const distance = Math.hypot(
      readNumber(positions, offset),
      readNumber(positions, offset + 1) * 0.93,
      readNumber(positions, offset + 2) * 1.05,
    );
    if (distance <= maxRadius) continue;
    for (let axisOffset = offset; axisOffset < offset + 3; axisOffset++) {
      const clampedCoord = readNumber(positions, axisOffset) * (1 + (maxRadius / distance - 1) * 0.6);
      positions[axisOffset] = clampedCoord;
      previousPositions[axisOffset] = mix(readNumber(previousPositions, axisOffset), clampedCoord, 0.5);
    }
  }
}

function indentSheetWithHandSphere(
  positions: VertexPositions,
  [handX, handY, handZ]: readonly [number, number, number],
  handRadius: number,
): void {
  for (let offset = 0; offset < positions.length; offset += 3) {
    const dx = readNumber(positions, offset) - handX;
    const dy = readNumber(positions, offset + 1) - handY;
    const dz = readNumber(positions, offset + 2) - handZ;
    const distanceSq = dx * dx + dy * dy + dz * dz;
    if (distanceSq >= handRadius * handRadius) continue;
    const distance = Math.sqrt(distanceSq) + 1e-6;
    const pushFactor = ((handRadius - distance) / distance) * 0.5;
    addAt(positions, offset, dx * pushFactor);
    addAt(positions, offset + 1, dy * pushFactor);
    addAt(positions, offset + 2, dz * pushFactor);
  }
}

const det2x2 = (matrix: readonly number[], a: number, b: number, c: number, d: number): number =>
  readNumber(matrix, a) * readNumber(matrix, d) - readNumber(matrix, b) * readNumber(matrix, c);

const matrix3x3Cofactors = (matrix: readonly number[]): number[] => [
  det2x2(matrix, 4, 5, 7, 8),
  det2x2(matrix, 5, 3, 8, 6),
  det2x2(matrix, 3, 4, 6, 7),
  det2x2(matrix, 2, 1, 8, 7),
  det2x2(matrix, 0, 2, 6, 8),
  det2x2(matrix, 1, 0, 7, 6),
  det2x2(matrix, 1, 2, 4, 5),
  det2x2(matrix, 2, 0, 5, 3),
  det2x2(matrix, 0, 1, 3, 4),
];

const matrix3x3Determinant = (matrix: readonly number[]): number =>
  matrix3x3Cofactors(matrix).reduce(
    (sum, cofactor, index) => (index < 3 ? sum + cofactor * readNumber(matrix, index) : sum),
    0,
  );

function nearestPureRotationByInverseTransposeAveraging(covariance: readonly number[]): number[] {
  const scaleValue = Math.cbrt(Math.abs(matrix3x3Determinant(covariance)));
  const scale = scaleValue === 0 ? 1 : scaleValue;
  let rotation = covariance.map((value) => value / scale);
  for (let iteration = 0; iteration < POLAR_DECOMPOSITION_ITERATIONS; iteration++) {
    const determinant = matrix3x3Determinant(rotation);
    const cofactors = matrix3x3Cofactors(rotation);
    rotation = rotation.map((value, index) => 0.5 * (value + readNumber(cofactors, index) / determinant));
  }
  return rotation;
}

function computeVertexCentroid(positions: VertexPositions): number[] {
  return [0, 1, 2].map((axis) => {
    let sum = 0;
    for (let offset = axis; offset < positions.length; offset += 3) sum += readNumber(positions, offset);
    return (sum * 3) / positions.length;
  });
}

function removeGlobalRotationAndDrift(keyframes: readonly VertexPositions[]): void {
  let latestShape: VertexPositions | undefined;
  for (const currentShape of keyframes) {
    const previousShape = latestShape;
    latestShape = currentShape;
    if (!previousShape) {
      continue;
    }
    const [currentCentroid, previousCentroid] = [
      computeVertexCentroid(currentShape),
      computeVertexCentroid(previousShape),
    ];
    const covariance = Array.from({ length: 9 }, (_, cell) => {
      const [row, col] = [Math.floor(cell / 3), cell % 3];
      let sum = 0;
      for (let offset = 0; offset < currentShape.length; offset += 3) {
        sum +=
          (readNumber(previousShape, offset + row) - readNumber(previousCentroid, row)) *
          (readNumber(currentShape, offset + col) - readNumber(currentCentroid, col));
      }
      return sum;
    });
    const pureRotation = nearestPureRotationByInverseTransposeAveraging(covariance);
    if (matrix3x3Determinant(pureRotation) > 0 && pureRotation.every(Number.isFinite)) {
      for (let offset = 0; offset < currentShape.length; offset += 3) {
        const centered = currentCentroid.map(
          (centerCoord, axis) => readNumber(currentShape, offset + axis) - centerCoord,
        );
        for (let row = 0; row < 3; row++) {
          currentShape[offset + row] =
            readNumber(previousCentroid, row) * 0.94 +
            centered.reduce((sum, coord, col) => sum + coord * readNumber(pureRotation, row * 3 + col), 0);
        }
      }
    }
  }
}
