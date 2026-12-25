import { expect, test } from "bun:test";
import { interpolateCrumpleAtProgress, simulatePaperCrumple } from "./crumple.ts";
import {
  computeHeldPagePose,
  computeMonotonicCameraDivePose,
  DIVE_FLIGHT_DURATION_SECONDS,
  pagePixelToWorldPosition,
} from "./pose.ts";
import { computeFireSpreadGrid, SPREAD_GRID_HEIGHT, SPREAD_GRID_WIDTH } from "./spread.ts";

const MAX_CONTINUOUS_KEYFRAME_TRAVEL_DELTA = 0.12;
const MAX_AIM_REVERSAL_TOLERANCE = 4e-4;
const MAX_AIM_ACCELERATION_WITHOUT_JOLT = 0.0012;
const MAX_ZOOM_ACCELERATION_WITHOUT_JOLT = 0.006;

const boundingRadius = (points: Float32Array): number => {
  let maxRadius = 0;
  for (let offset = 0; offset < points.length; offset += 3) {
    maxRadius = Math.max(maxRadius, Math.hypot(points[offset] ?? 0, points[offset + 1] ?? 0, points[offset + 2] ?? 0));
  }
  return maxRadius;
};

test("a crumpled sheet is a ball that a fist can hold, and does not tear", () => {
  const sequence = simulatePaperCrumple(9);
  const finalBall = interpolateCrumpleAtProgress(sequence, 1);
  expect(finalBall.every(Number.isFinite)).toBe(true);
  expect(boundingRadius(interpolateCrumpleAtProgress(sequence, 0))).toBeGreaterThan(0.8);
  expect(boundingRadius(finalBall)).toBeLessThan(0.4);
  for (const [index, cumulativeTravel] of sequence.cumulativeVertexTravel.entries()) {
    const stepTravel = cumulativeTravel - (sequence.cumulativeVertexTravel[index - 1] ?? cumulativeTravel);
    expect(stepTravel).toBeLessThan(MAX_CONTINUOUS_KEYFRAME_TRAVEL_DELTA);
  }
}, 60_000);

test("fire reaches the whole page and climbs faster than it falls", () => {
  const { arrivalTimeGrid, finalArrivalTime } = computeFireSpreadGrid([[0.5, 0.5, 0]], 4);
  expect(finalArrivalTime).toBeLessThan(10);
  const meanArrivalAtRowFraction = (yFraction: number): number => {
    const row = Math.round(yFraction * SPREAD_GRID_HEIGHT);
    const slice = arrivalTimeGrid.slice(row * SPREAD_GRID_WIDTH, (row + 1) * SPREAD_GRID_WIDTH);
    return slice.reduce((sum, value) => sum + value, 0) / SPREAD_GRID_WIDTH;
  };
  expect(meanArrivalAtRowFraction(0.2)).toBeLessThan(meanArrivalAtRowFraction(0.8));
});

test("a dive is one move: no jump at the start, and the word never turns back", () => {
  const targetPagePixel = [420, 1300] as const;
  const startSecond = 14;
  const initialWorldPos = pagePixelToWorldPosition(computeHeldPagePose(startSecond, 0), targetPagePixel);
  const samples = Array.from({ length: Math.ceil(DIVE_FLIGHT_DURATION_SECONDS * 24) + 1 }, (_, frameOffset) => {
    const pose = computeMonotonicCameraDivePose(
      computeHeldPagePose(startSecond + frameOffset / 24, 0),
      frameOffset / 24,
      targetPagePixel,
      80,
    );
    const [worldX, worldY, worldZ] = pagePixelToWorldPosition(pose, targetPagePixel);
    return {
      screenAimDistance: Math.hypot(worldX, worldY) / (3 - worldZ),
      logMagnification: Math.log(pose.cameraMagnification),
    };
  });
  expect(samples[0]?.screenAimDistance).toBeCloseTo(
    Math.hypot(initialWorldPos[0], initialWorldPos[1]) / (3 - initialWorldPos[2]),
    4,
  );
  expect(samples.at(-1)?.screenAimDistance).toBeLessThan(1e-6);
  expect(samples.at(-1)?.logMagnification).toBeCloseTo(Math.log(80), 4);
  for (const [index, current] of samples.entries()) {
    const [previous, next] = [samples[index - 1], samples[index + 1]];
    if (!previous || !next) continue;
    expect(next.screenAimDistance).toBeLessThanOrEqual(current.screenAimDistance + MAX_AIM_REVERSAL_TOLERANCE);
    expect(Math.abs(next.screenAimDistance - 2 * current.screenAimDistance + previous.screenAimDistance)).toBeLessThan(
      MAX_AIM_ACCELERATION_WITHOUT_JOLT,
    );
    expect(Math.abs(next.logMagnification - 2 * current.logMagnification + previous.logMagnification)).toBeLessThan(
      MAX_ZOOM_ACCELERATION_WITHOUT_JOLT,
    );
  }
});
