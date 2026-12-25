import { CLOTH_COLS, CLOTH_ROWS, PaperCloth } from "./cloth.ts";
import { type CrumpleSequence, interpolateCrumpleAtProgress } from "./crumple.ts";
import {
  addAt,
  clamp,
  type ColumnMajorMat3,
  columnMajorRotationMat3,
  deterministicRandom,
  mix,
  type Point,
  readNumber,
  smooth,
  type Vec3,
} from "./math.ts";
import { FRAMES_PER_SECOND, PAGE_ASPECT_RATIO, PAGE_PIXEL_SIZE } from "./sets.ts";
import { type BurnSpreadMap, SPREAD_GRID_HEIGHT, SPREAD_GRID_WIDTH } from "./spread.ts";

export interface PagePose {
  readonly points: Float32Array;
  readonly rotationMatrix: ColumnMajorMat3;
  readonly worldTranslation: Vec3;
  readonly creaseFacetBlend: number;
  readonly cameraMagnification: number;
}

const RESTING_FLAT_SHEET = new PaperCloth(5).points;

function applyTwoHandedSheetBowWave(timeSeconds: number, waveAmplitude = 1): Float32Array {
  const points = RESTING_FLAT_SHEET.slice();
  for (let offset = 0; offset < points.length; offset += 3) {
    const [x, y] = [readNumber(points, offset), readNumber(points, offset + 1)];
    const slowBow = 0.055 * Math.cos(x * 2.6 + 0.4) * (1 + 0.25 * Math.sin(timeSeconds * 1.1));
    const ripple =
      slowBow + 0.03 * Math.sin(y * 3.1 + timeSeconds * 0.9) + 0.012 * Math.sin((x + y) * 7 + timeSeconds * 1.7) - 0.03;
    addAt(points, offset + 2, waveAmplitude * ripple);
  }
  return points;
}

const handSwayRadians = (timeSeconds: number): number => 0.1 * Math.sin(timeSeconds * 0.5 + 0.6);
const handLeanRadians = (timeSeconds: number): number => -0.035 + 0.012 * Math.sin(timeSeconds * 0.7);

export function computeHeldPagePose(timeSeconds: number, loweredBelowFrameFraction: number): PagePose {
  return {
    points: applyTwoHandedSheetBowWave(timeSeconds),
    rotationMatrix: columnMajorRotationMat3(
      -0.1 + 0.02 * Math.sin(timeSeconds * 0.8) + loweredBelowFrameFraction * 0.5,
      handSwayRadians(timeSeconds),
      handLeanRadians(timeSeconds),
    ),
    worldTranslation: [0, 0.02 - loweredBelowFrameFraction * 1.95, -0.15],
    creaseFacetBlend: 0,
    cameraMagnification: 1,
  };
}

export function curlPageAwayFromFire(
  pose: PagePose,
  { arrivalTimeGrid }: BurnSpreadMap,
  fireProgress: number,
): PagePose {
  const points = pose.points.slice();
  const sampleArrival = (gridX: number, gridY: number): number =>
    readNumber(
      arrivalTimeGrid,
      clamp(gridY, 0, SPREAD_GRID_HEIGHT - 1) * SPREAD_GRID_WIDTH + clamp(gridX, 0, SPREAD_GRID_WIDTH - 1),
    );
  for (let vertex = 0; vertex < points.length / 3; vertex++) {
    const [col, row] = [vertex % CLOTH_COLS, Math.floor(vertex / CLOTH_COLS)];
    const [gridX, gridY] = [
      Math.round((col / (CLOTH_COLS - 1)) * (SPREAD_GRID_WIDTH - 1)),
      Math.round((row / (CLOTH_ROWS - 1)) * (SPREAD_GRID_HEIGHT - 1)),
    ];
    const timeSinceBurn = fireProgress - sampleArrival(gridX, gridY);
    const gradientX = sampleArrival(gridX + 6, gridY) - sampleArrival(gridX - 6, gridY);
    const gradientY = sampleArrival(gridX, gridY + 6) - sampleArrival(gridX, gridY - 6);
    const gradientLength = Math.hypot(gradientX, gradientY) + 1e-5;
    const curlAmount = smooth((timeSinceBurn + 0.1) / 0.24) * (0.055 + 0.02 * deterministicRandom(vertex % 13));
    addAt(points, vertex * 3, (gradientX / gradientLength) * curlAmount * 0.75);
    addAt(
      points,
      vertex * 3 + 1,
      smooth((timeSinceBurn - 0.05) / 0.3) * 0.1 - (gradientY / gradientLength) * curlAmount * 0.75,
    );
    addAt(points, vertex * 3 + 2, curlAmount * 1.6 * (1 + 0.4 * Math.sin(col * 0.7 + row * 0.4)));
  }
  return { ...pose, points };
}

export function computeCrumpleAndTossPose(
  timeSeconds: number,
  elapsedSinceEndingStart: number,
  crumpleSequence: CrumpleSequence,
): PagePose {
  const endingFrames = elapsedSinceEndingStart * FRAMES_PER_SECOND;
  const calmingSheet = applyTwoHandedSheetBowWave(timeSeconds, 1 - smooth(endingFrames / 8));
  const crumpledBall = interpolateCrumpleAtProgress(
    crumpleSequence,
    0.75 * smooth(endingFrames / 38) + 0.25 * clamp(endingFrames / 38),
  );
  const crumpleBlend = smooth(endingFrames / 5);
  const fistGrip = smooth((endingFrames - 6) / 30);
  const tossFlightSeconds = Math.max(0, (endingFrames - 46) / FRAMES_PER_SECOND);
  const fistShake = endingFrames < 46 ? fistGrip : 0;
  return {
    points: calmingSheet.map((coord, offset) => mix(coord, readNumber(crumpledBall, offset), crumpleBlend)),
    rotationMatrix: columnMajorRotationMat3(
      -0.1 - fistGrip * 0.5 - tossFlightSeconds * 9,
      mix(handSwayRadians(timeSeconds), 0.7, fistGrip) + tossFlightSeconds * 5,
      mix(handLeanRadians(timeSeconds), 0.5, fistGrip) + tossFlightSeconds * 2,
    ),
    worldTranslation: [
      0.02 * Math.sin(endingFrames * 1.9) * (1 - fistGrip) +
        tossFlightSeconds * 0.35 +
        0.012 * Math.sin(endingFrames * 2.7) * fistShake,
      0.02 +
        fistGrip * 0.02 +
        tossFlightSeconds * 1.5 -
        tossFlightSeconds * tossFlightSeconds * 4.6 +
        0.01 * Math.cos(endingFrames * 3.1) * fistShake,
      -0.15 + fistGrip * 0.85 - tossFlightSeconds * 1.3,
    ],
    creaseFacetBlend: 0.75 * smooth((endingFrames - 4) / 24),
    cameraMagnification: 1,
  };
}

export const DIVE_FLIGHT_DURATION_SECONDS = 2.75;

const quinticZeroJoltEase = (value: number): number => {
  const clamped = clamp(value);
  return clamped ** 3 * (10 - 15 * clamped + 6 * clamped ** 2);
};

function sampleSheetSurfaceDepthOffset(points: Float32Array, [pageX, pageY]: Point): number {
  const [gridU, gridV] = [
    clamp(pageX / PAGE_PIXEL_SIZE.width) * (CLOTH_COLS - 1),
    clamp(pageY / PAGE_PIXEL_SIZE.height) * (CLOTH_ROWS - 1),
  ];
  const [col, row] = [Math.min(CLOTH_COLS - 2, Math.floor(gridU)), Math.min(CLOTH_ROWS - 2, Math.floor(gridV))];
  const depthAt = (dCol: number, dRow: number): number =>
    readNumber(points, ((row + dRow) * CLOTH_COLS + col + dCol) * 3 + 2);
  return mix(
    mix(depthAt(0, 0), depthAt(1, 0), gridU - col),
    mix(depthAt(0, 1), depthAt(1, 1), gridU - col),
    gridV - row,
  );
}

export function pagePixelToWorldPosition(
  { points, rotationMatrix, worldTranslation }: PagePose,
  pagePixel: Point,
): Vec3 {
  const localPoint = [
    pagePixel[0] / PAGE_PIXEL_SIZE.width - 0.5,
    (0.5 - pagePixel[1] / PAGE_PIXEL_SIZE.height) * PAGE_ASPECT_RATIO,
    sampleSheetSurfaceDepthOffset(points, pagePixel),
  ] as const;
  const rotateAxis = (row: 0 | 1 | 2): number =>
    rotationMatrix[row] * localPoint[0] +
    readNumber(rotationMatrix, row + 3) * localPoint[1] +
    readNumber(rotationMatrix, row + 6) * localPoint[2];
  return [
    rotateAxis(0) + worldTranslation[0],
    rotateAxis(1) + worldTranslation[1],
    rotateAxis(2) + worldTranslation[2],
  ];
}

function flattenAndTurnPageToFaceCamera(
  stillPose: PagePose,
  remainingTiltFraction: number,
  cameraMagnification: number,
): { readonly points: Float32Array; readonly scaledRotation: ColumnMajorMat3 } {
  const flattenedPoints = stillPose.points.map((coord, offset) =>
    offset % 3 === 2 ? coord * remainingTiltFraction : coord,
  );
  const [m00, , , m10, , , m20, m21, m22] = stillPose.rotationMatrix;
  const facingRotation = columnMajorRotationMat3(
    Math.atan2(-m21, m22) * remainingTiltFraction,
    Math.asin(m20) * remainingTiltFraction,
    Math.atan2(-m10, m00) * remainingTiltFraction,
  );
  const [a, b, c, d, e, f, g, h, i] = facingRotation;
  const m = cameraMagnification;
  const scaledRotation: ColumnMajorMat3 = [a * m, b * m, c * m, d * m, e * m, f * m, g * m, h * m, i * m];
  return { points: flattenedPoints, scaledRotation };
}

export function computeMonotonicCameraDivePose(
  stillPose: PagePose,
  elapsedSinceDiveStart: number,
  targetPagePixel: Point,
  targetMagnification: number,
): PagePose {
  const flightProgress = clamp(elapsedSinceDiveStart / DIVE_FLIGHT_DURATION_SECONDS);
  const remainingTiltFraction = 1 - quinticZeroJoltEase(flightProgress / 0.5);
  const cameraMagnification = Math.exp(
    flightProgress ** 2 * (1.5 - 0.5 * flightProgress) * Math.log(targetMagnification),
  );
  const { points, scaledRotation } = flattenAndTurnPageToFaceCamera(
    stillPose,
    remainingTiltFraction,
    cameraMagnification,
  );
  const startWorldPos = pagePixelToWorldPosition(stillPose, targetPagePixel);
  const centeredWorldPos = pagePixelToWorldPosition(
    { ...stillPose, points, rotationMatrix: scaledRotation, worldTranslation: [0, 0, 0] },
    targetPagePixel,
  );
  const remainingOffCenterAim = 1 - quinticZeroJoltEase(flightProgress / 0.62);
  return {
    points,
    rotationMatrix: scaledRotation,
    worldTranslation: [
      startWorldPos[0] * remainingOffCenterAim - centeredWorldPos[0],
      startWorldPos[1] * remainingOffCenterAim - centeredWorldPos[1],
      startWorldPos[2] * remainingOffCenterAim - centeredWorldPos[2],
    ],
    creaseFacetBlend: 0,
    cameraMagnification,
  };
}
