import { type CrumpleSequence, simulatePaperCrumple } from "./crumple.ts";
import { FEELING_SHADER_PALETTE_UNIFORMS } from "./feelings.ts";
import { FlameFluidSimulation } from "./flames.ts";
import type { Letter } from "./frame.ts";
import { LetterGpu, type RenderTarget } from "./gpu.ts";
import { findDiveWordOrFallbackToLast, type PlacedWord } from "./layout.ts";
import { clamp, type Point, smooth } from "./math.ts";
import { type Pictures, type PreparedPage, renderLetterPageTextures } from "./page.ts";
import {
  computeCrumpleAndTossPose,
  computeHeldPagePose,
  computeMonotonicCameraDivePose,
  curlPageAwayFromFire,
  DIVE_FLIGHT_DURATION_SECONDS,
  type PagePose,
  pagePixelToWorldPosition,
} from "./pose.ts";
import { endingFrameCounts, FRAMES_PER_SECOND, PAGE_PIXEL_SIZE, paperPresets } from "./sets.ts";
import { COMPOSITE_FLAMES_AND_SMOKE_SHADER } from "./shaders/fire.ts";
import {
  BURNING_EDGE_FUEL_AND_SMOKE_SHADER,
  CAMERA_DISTANCE_IN_PAGE_WIDTHS,
  LIT_SCORCHED_PAGE_SHADER,
  PAGE_MESH_VERTEX_SHADER,
  PAGE_SHADOW_DEPTH_SHADER,
} from "./shaders/paper.ts";
import {
  BACKGROUND_DIM_VEIL_SHADER,
  BLOOM_BRIGHT_EXTRACT_SHADER,
  DIVE_WORD_CUTOUT_WINDOW_SHADER,
  SEPARABLE_GAUSSIAN_BLUR_SHADER,
  TONEMAP_AND_GLOW_ALPHA_FINISH_SHADER,
} from "./shaders/screen.ts";
import { LitSheetMesh } from "./sheet.ts";
import {
  buildKeyWordIgnitionPoints,
  type BurnSpreadMap,
  computeFireSpreadGrid,
  type IgnitionPoint,
  SPREAD_GRID_HEIGHT,
  SPREAD_GRID_WIDTH,
} from "./spread.ts";
import { findWidestInkOpeningForCamera, SharpWordMaskCanvas } from "./window.ts";

const PORTRAIT_CAMERA_FOCAL_LENGTH_PX = 2700;
const POST_VOICE_REST_SECONDS = 0.15;
const FULL_BURN_DURATION_SECONDS = 3.1;
const MAX_BACKGROUND_VEIL_DIM = 0.42;

const EDGE_FIRE_IGNITION_POINTS: readonly IgnitionPoint[] = [
  [1, 0.8, 0],
  [0.35, 1, 0.1],
  [0.8, 1, 0.16],
];

interface CachedLetterState {
  readonly staticContentKey: string;
  readonly page: PreparedPage;
  readonly fire?: { readonly spreadMap: BurnSpreadMap; readonly arrivalTexture: WebGLTexture };
  readonly diveTarget?: {
    readonly word: PlacedWord;
    readonly centerPagePixel: Point;
    readonly targetMagnification: number;
  };
  lastSimulatedBurnFrame: number;
}

export function open(canvas: HTMLCanvasElement, pictures: Pictures): (letter: Letter) => void {
  const gpu = new LetterGpu(canvas);
  const { width, height } = gpu;
  const viewportScale = width > height ? height / 1350 : width / 1080;
  const portraitNormalizedSpan = [width / 1080 / viewportScale, height / 1920 / viewportScale];
  const restingPageWidthPx =
    (PORTRAIT_CAMERA_FOCAL_LENGTH_PX * viewportScale) / (CAMERA_DISTANCE_IN_PAGE_WIDTHS + 0.15);
  const flames = new FlameFluidSimulation(gpu, {
    width,
    height,
    scale: viewportScale,
    pageWidthPx: restingPageWidthPx,
  });
  const sheetMesh = new LitSheetMesh(gpu);
  const sharpWordMask = new SharpWordMaskCanvas(width, height);
  const programs = {
    paper: gpu.linkProgram(PAGE_MESH_VERTEX_SHADER, LIT_SCORCHED_PAGE_SHADER),
    shadow: gpu.linkProgram(PAGE_MESH_VERTEX_SHADER, PAGE_SHADOW_DEPTH_SHADER),
    fuel: gpu.linkProgram(PAGE_MESH_VERTEX_SHADER, BURNING_EDGE_FUEL_AND_SMOKE_SHADER),
    veil: gpu.linkFullscreenProgram(BACKGROUND_DIM_VEIL_SHADER),
    flames: gpu.linkFullscreenProgram(COMPOSITE_FLAMES_AND_SMOKE_SHADER),
    window: gpu.linkFullscreenProgram(DIVE_WORD_CUTOUT_WINDOW_SHADER),
    bright: gpu.linkFullscreenProgram(BLOOM_BRIGHT_EXTRACT_SHADER),
    blur: gpu.linkFullscreenProgram(SEPARABLE_GAUSSIAN_BLUR_SHADER),
    finish: gpu.linkFullscreenProgram(TONEMAP_AND_GLOW_ALPHA_FINISH_SHADER),
  };
  const allocateScaledTarget = (scaleFactor: number): RenderTarget =>
    gpu.createFloatTarget(Math.ceil(width * scaleFactor), Math.ceil(height * scaleFactor));
  const [sceneTarget, compositeTarget, shadowTarget] = [
    gpu.createFloatTarget(width, height, true),
    allocateScaledTarget(1),
    gpu.createFloatTarget(1536, 1536, true),
  ];
  const [quarterBloomPair, eighthBloomPair] = [
    [allocateScaledTarget(1 / 4), allocateScaledTarget(1 / 4)] as const,
    [allocateScaledTarget(1 / 8), allocateScaledTarget(1 / 8)] as const,
  ];
  const emptyReachTexture = gpu.uploadSingleChannelFloatTexture(new Float32Array(1), 1, 1, false);
  let cachedCrumple: CrumpleSequence | undefined;
  let cachedLetter: CachedLetterState | undefined;

  const blurSeparably = (
    sourceTexture: WebGLTexture,
    [horizontalTarget, verticalTarget]: readonly [RenderTarget, RenderTarget],
    radiusPx: number,
  ): WebGLTexture => {
    gpu.drawFullscreenPass(programs.blur, horizontalTarget, {
      uFrom: sourceTexture,
      uAlong: [radiusPx / horizontalTarget.width, 0],
    });
    gpu.drawFullscreenPass(programs.blur, verticalTarget, {
      uFrom: horizontalTarget.texture,
      uAlong: [0, radiusPx / verticalTarget.height],
    });
    return verticalTarget.texture;
  };

  const prepareLetterState = (letter: Letter): CachedLetterState => {
    const { age: _age, left: _left, behind: _behind, ...staticProps } = letter;
    const staticContentKey = JSON.stringify(staticProps);
    if (cachedLetter?.staticContentKey === staticContentKey) return cachedLetter;
    if (cachedLetter) {
      const { page, fire } = cachedLetter;
      gpu.deleteTextures(
        page.stainedPaperTexture,
        page.inkFeelingAndHaloTexture,
        page.wordReadSecondTexture,
        ...(fire ? [fire.arrivalTexture] : []),
      );
    }
    const page = renderLetterPageTextures(gpu, letter, pictures);
    cachedLetter = { staticContentKey, page, lastSimulatedBurnFrame: -1 };
    if (letter.ending === "burn") {
      const ignitionPoints =
        letter.spark === "words" ? buildKeyWordIgnitionPoints(page.words, page.fontSize) : EDGE_FIRE_IGNITION_POINTS;
      const spreadMap = computeFireSpreadGrid(ignitionPoints, 4);
      cachedLetter = {
        ...cachedLetter,
        fire: {
          spreadMap,
          arrivalTexture: gpu.uploadSingleChannelFloatTexture(
            spreadMap.arrivalTimeGrid,
            SPREAD_GRID_WIDTH,
            SPREAD_GRID_HEIGHT,
            true,
          ),
        },
      };
      flames.reset();
    }
    if (letter.ending === "throw") cachedCrumple ??= simulatePaperCrumple(9);
    if (letter.ending === "dive") {
      const word = findDiveWordOrFallbackToLast(page.words, letter.through);
      const { centerPagePixel, clearanceRadiusPx } = findWidestInkOpeningForCamera(
        word,
        page.fontSize,
        page.fontFamily,
      );
      const cornerRadiusPx = Math.hypot(width, height) / 2;
      cachedLetter = {
        ...cachedLetter,
        diveTarget: {
          word,
          centerPagePixel,
          targetMagnification: (1.15 * cornerRadiusPx * PAGE_PIXEL_SIZE.width) / restingPageWidthPx / clearanceRadiusPx,
        },
      };
    }
    return cachedLetter;
  };

  const computePoseAtFrame = (
    letter: Letter,
    { page, fire, diveTarget }: CachedLetterState,
    frameAge: number,
  ): PagePose => {
    const timeSeconds = frameAge / FRAMES_PER_SECOND;
    const elapsedSinceEndingStart = timeSeconds - page.voiceFinishedSecond - POST_VOICE_REST_SECONDS;
    const loweredFraction = letter.ending === "lower" ? smooth(1 - letter.left / endingFrameCounts.lower) : 0;
    const heldPose = computeHeldPagePose(
      timeSeconds,
      Math.max(1 - smooth((timeSeconds + 0.05) / 0.5), loweredFraction),
    );
    if (elapsedSinceEndingStart <= 0) return heldPose;
    if (fire)
      return curlPageAwayFromFire(heldPose, fire.spreadMap, fireProgressAt(fire.spreadMap, elapsedSinceEndingStart));
    if (letter.ending === "throw" && cachedCrumple) {
      return computeCrumpleAndTossPose(timeSeconds, elapsedSinceEndingStart, cachedCrumple);
    }
    return diveTarget
      ? computeMonotonicCameraDivePose(
          heldPose,
          elapsedSinceEndingStart,
          diveTarget.centerPagePixel,
          diveTarget.targetMagnification,
        )
      : heldPose;
  };

  const cameraUniforms = (pose: PagePose, renderFromLight: number): Record<string, number | readonly number[]> => ({
    uTurn: pose.rotationMatrix,
    uShift: pose.worldTranslation,
    uLens: [
      (PORTRAIT_CAMERA_FOCAL_LENGTH_PX * viewportScale * 2) / width,
      (PORTRAIT_CAMERA_FOCAL_LENGTH_PX * viewportScale * 2) / height,
    ],
    uFromLight: renderFromLight,
  });

  const advanceBurnSimulationThroughFrame = (
    letter: Letter,
    state: CachedLetterState,
    fire: NonNullable<CachedLetterState["fire"]>,
  ): void => {
    if (letter.age <= state.lastSimulatedBurnFrame) {
      flames.reset();
      state.lastSimulatedBurnFrame = -1;
    }
    const firstBurnFrame = Math.ceil((state.page.voiceFinishedSecond + POST_VOICE_REST_SECONDS) * FRAMES_PER_SECOND);
    for (
      let frameAge = Math.max(firstBurnFrame, state.lastSimulatedBurnFrame + 1);
      frameAge <= letter.age;
      frameAge++
    ) {
      const pose = computePoseAtFrame(letter, state, frameAge);
      const burnProgress = fireProgressAt(
        fire.spreadMap,
        frameAge / FRAMES_PER_SECOND - state.page.voiceFinishedSecond - POST_VOICE_REST_SECONDS,
      );
      sheetMesh.uploadLitVertices(pose.points, pose.creaseFacetBlend);
      gpu.clearTarget(flames.burningEdgeFuelTarget);
      const burnUniforms = {
        uPaper: state.page.stainedPaperTexture,
        uReach: fire.arrivalTexture,
        uTime: frameAge / FRAMES_PER_SECOND,
        uFire: burnProgress,
        uBurning: 1,
      };
      gpu.drawDepthTestedMesh(
        programs.fuel,
        flames.burningEdgeFuelTarget,
        { ...burnUniforms, ...cameraUniforms(pose, 0) },
        sheetMesh.streams,
        sheetMesh.vertexCount,
      );
      flames.advanceFluidOneFrame(frameAge, portraitNormalizedSpan);
      flames.advanceAndSpawnEmberFlakes(frameAge, fire.spreadMap, burnProgress);
    }
    state.lastSimulatedBurnFrame = letter.age;
  };

  const applyBloomAndTonemapToCanvas = (sourceTarget: RenderTarget, timeSeconds: number): void => {
    gpu.drawFullscreenPass(programs.bright, quarterBloomPair[1], { uFrom: sourceTarget.texture });
    const nearBloom = blurSeparably(quarterBloomPair[1].texture, [quarterBloomPair[0], quarterBloomPair[1]], 1.2);
    const wideBloom = blurSeparably(nearBloom, eighthBloomPair, 1.6);
    gpu.drawFullscreenPass(programs.finish, null, {
      uFrom: sourceTarget.texture,
      uGlow: nearBloom,
      uWide: wideBloom,
      uTime: timeSeconds,
    });
  };

  return (letter) => {
    const state = prepareLetterState(letter);
    const { page, fire, diveTarget } = state;
    const timeSeconds = letter.age / FRAMES_PER_SECOND;
    const elapsedSinceEndingStart = timeSeconds - page.voiceFinishedSecond - POST_VOICE_REST_SECONDS;
    if (fire) advanceBurnSimulationThroughFrame(letter, state, fire);
    const pose = computePoseAtFrame(letter, state, letter.age);
    const lampFlicker =
      1 +
      0.05 * Math.sin(timeSeconds * 9.1) +
      0.04 * Math.sin(timeSeconds * 23.7 + 1) +
      0.03 * Math.sin(timeSeconds * 5.3);
    const surfaceUniforms = {
      uPaper: page.stainedPaperTexture,
      uReach: fire?.arrivalTexture ?? emptyReachTexture,
      uTime: timeSeconds,
      uFire: fire ? fireProgressAt(fire.spreadMap, elapsedSinceEndingStart) : 0,
      uBurning: fire && elapsedSinceEndingStart > 0 ? 1 : 0,
    };
    sheetMesh.uploadLitVertices(pose.points, pose.creaseFacetBlend);
    gpu.clearTarget(shadowTarget, 1);
    gpu.drawDepthTestedMesh(
      programs.shadow,
      shadowTarget,
      { ...surfaceUniforms, ...cameraUniforms(pose, 1) },
      sheetMesh.streams,
      sheetMesh.vertexCount,
    );
    gpu.clearTarget(sceneTarget);
    gpu.drawFullscreenPass(programs.veil, sceneTarget, { uDim: MAX_BACKGROUND_VEIL_DIM * letter.behind });
    gpu.drawDepthTestedMesh(
      programs.paper,
      sceneTarget,
      {
        ...surfaceUniforms,
        ...cameraUniforms(pose, 0),
        ...FEELING_SHADER_PALETTE_UNIFORMS,
        uInk: page.inkFeelingAndHaloTexture,
        uWhen: page.wordReadSecondTexture,
        uShadow: shadowTarget.texture,
        uKey: paperPresets[letter.paper].light,
        uClose: smooth((pose.cameraMagnification - 3) / 20),
        uFlicker: lampFlicker,
      },
      sheetMesh.streams,
      sheetMesh.vertexCount,
    );
    if (fire && elapsedSinceEndingStart > 0) {
      const flameSpillGlow = blurSeparably(flames.gasTexture, eighthBloomPair, 2.6);
      gpu.drawFullscreenPass(programs.flames, compositeTarget, {
        uFrom: sceneTarget.texture,
        uGas: flames.gasTexture,
        uGlow: flameSpillGlow,
        uSpan: portraitNormalizedSpan,
      });
      flames.renderEmberAndAshFlakes(compositeTarget, letter.age);
      applyBloomAndTonemapToCanvas(compositeTarget, timeSeconds);
      return;
    }
    if (!diveTarget || elapsedSinceEndingStart < 0) {
      applyBloomAndTonemapToCanvas(sceneTarget, timeSeconds);
      return;
    }
    const projectPagePixelToScreen = (pagePixel: Point): Point => {
      const [worldX, worldY, worldZ] = pagePixelToWorldPosition(pose, pagePixel);
      const perspectiveZoom =
        (PORTRAIT_CAMERA_FOCAL_LENGTH_PX * viewportScale) / (CAMERA_DISTANCE_IN_PAGE_WIDTHS - worldZ);
      return [width / 2 + worldX * perspectiveZoom, height / 2 - worldY * perspectiveZoom];
    };
    sharpWordMask.renderProjectedWord(diveTarget.word, page, projectPagePixelToScreen, pose.cameraMagnification);
    const wordMaskTexture = gpu.uploadImageTexture(sharpWordMask.canvas);
    gpu.drawFullscreenPass(programs.window, compositeTarget, {
      uFrom: sceneTarget.texture,
      uWord: wordMaskTexture,
      uOpen: smooth((elapsedSinceEndingStart - 0.15) / 1.1),
      uNear:
        1.1 *
        smooth((elapsedSinceEndingStart - 0.1) / 0.7) *
        (1 - smooth((elapsedSinceEndingStart - DIVE_FLIGHT_DURATION_SECONDS + 0.7) / 0.5)),
      uTime: timeSeconds,
      uSpan: portraitNormalizedSpan,
    });
    gpu.deleteTextures(wordMaskTexture);
    applyBloomAndTonemapToCanvas(compositeTarget, timeSeconds);
  };
}

const fireProgressAt = ({ finalArrivalTime }: BurnSpreadMap, elapsedSeconds: number): number =>
  (clamp(elapsedSeconds, 0, 60) * finalArrivalTime) / FULL_BURN_DURATION_SECONDS;
