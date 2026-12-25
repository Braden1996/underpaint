import type { LetterGpu, LinkedProgram, RenderTarget } from "./gpu.ts";
import { clamp, deterministicRandom, readNumber } from "./math.ts";
import { FRAMES_PER_SECOND, PAGE_ASPECT_RATIO } from "./sets.ts";
import {
  FLUID_ADVECT_SHADER,
  FLUID_BUOYANCY_AND_CURL_FORCE_SHADER,
  FLUID_DIVERGENCE_SHADER,
  FLUID_GAS_COOL_AND_FEED_SHADER,
  FLUID_PRESSURE_GRADIENT_SUBTRACT_SHADER,
  FLUID_PRESSURE_JACOBI_SHADER,
  INSTANCED_FLAKE_FRAGMENT_SHADER,
  INSTANCED_FLAKE_VERTEX_SHADER,
} from "./shaders/fire.ts";
import { type BurnSpreadMap, SPREAD_GRID_HEIGHT, SPREAD_GRID_WIDTH } from "./spread.ts";

const FLUID_SUBSTEPS_PER_FRAME = 3;
const PRESSURE_JACOBI_ITERATIONS = 26;

interface RisingFlake {
  readonly id: number;
  readonly isAsh: boolean;
  readonly size: number;
  readonly spinPerFrame: number;
  readonly lifetimeSeconds: number;
  portraitCenterOffsetX: number;
  portraitCenterOffsetY: number;
  velocityX: number;
  velocityY: number;
  angleRadians: number;
  remainingLife: number;
}

interface SimulationViewport {
  readonly width: number;
  readonly height: number;
  readonly scale: number;
  readonly pageWidthPx: number;
}

export class FlameFluidSimulation {
  readonly burningEdgeFuelTarget: RenderTarget;
  readonly #gpu: LetterGpu;
  readonly #viewport: SimulationViewport;
  readonly #programs: Record<
    "advect" | "gas" | "force" | "divergence" | "pressure" | "balance" | "flake",
    LinkedProgram
  >;
  readonly #divergenceTarget: RenderTarget;
  readonly #flakeInstanceBuffer: WebGLBuffer;
  #velocityTargets: [RenderTarget, RenderTarget];
  #gasTargets: [RenderTarget, RenderTarget];
  #pressureTargets: [RenderTarget, RenderTarget];
  #flakes: RisingFlake[] = [];

  constructor(gpu: LetterGpu, viewport: SimulationViewport) {
    this.#gpu = gpu;
    this.#viewport = viewport;
    this.#programs = {
      advect: gpu.linkFullscreenProgram(FLUID_ADVECT_SHADER),
      gas: gpu.linkFullscreenProgram(FLUID_GAS_COOL_AND_FEED_SHADER),
      force: gpu.linkFullscreenProgram(FLUID_BUOYANCY_AND_CURL_FORCE_SHADER),
      divergence: gpu.linkFullscreenProgram(FLUID_DIVERGENCE_SHADER),
      pressure: gpu.linkFullscreenProgram(FLUID_PRESSURE_JACOBI_SHADER),
      balance: gpu.linkFullscreenProgram(FLUID_PRESSURE_GRADIENT_SUBTRACT_SHADER),
      flake: gpu.linkProgram(INSTANCED_FLAKE_VERTEX_SHADER, INSTANCED_FLAKE_FRAGMENT_SHADER),
    };
    const allocateScaledTarget = (scaleRatio: number, withDepth = false): RenderTarget =>
      gpu.createFloatTarget(
        Math.round(viewport.width * scaleRatio),
        Math.round(viewport.height * scaleRatio),
        withDepth,
      );
    const scaleInvariantCoarseRatio = 0.4 / viewport.scale;
    const scaleInvariantFineRatio = 2 / 3 / viewport.scale;
    this.#velocityTargets = [
      allocateScaledTarget(scaleInvariantCoarseRatio),
      allocateScaledTarget(scaleInvariantCoarseRatio),
    ];
    this.#pressureTargets = [
      allocateScaledTarget(scaleInvariantCoarseRatio),
      allocateScaledTarget(scaleInvariantCoarseRatio),
    ];
    this.#divergenceTarget = allocateScaledTarget(scaleInvariantCoarseRatio);
    this.#gasTargets = [allocateScaledTarget(scaleInvariantFineRatio), allocateScaledTarget(scaleInvariantFineRatio)];
    this.burningEdgeFuelTarget = allocateScaledTarget(scaleInvariantFineRatio, true);
    this.#flakeInstanceBuffer = gpu.createBuffer();
    this.reset();
  }

  get gasTexture(): WebGLTexture {
    return this.#gasTargets[0].texture;
  }

  reset(): void {
    this.#flakes = [];
    for (const target of [
      ...this.#velocityTargets,
      ...this.#gasTargets,
      ...this.#pressureTargets,
      this.#divergenceTarget,
      this.burningEdgeFuelTarget,
    ]) {
      this.#gpu.clearTarget(target);
    }
  }

  advanceFluidOneFrame(frameIndex: number, portraitNormalizedSpan: readonly number[]): void {
    const gpu = this.#gpu;
    for (let substep = 0; substep < FLUID_SUBSTEPS_PER_FRAME; substep++) {
      const commonUniforms = {
        uSpan: portraitNormalizedSpan,
        uStep: 1 / FRAMES_PER_SECOND / FLUID_SUBSTEPS_PER_FRAME,
        uTime: (frameIndex + substep / FLUID_SUBSTEPS_PER_FRAME) / FRAMES_PER_SECOND,
      };
      const updateVelocity = (program: LinkedProgram, extraTextures: Record<string, WebGLTexture>): void => {
        const [current, next] = this.#velocityTargets;
        gpu.drawFullscreenPass(program, next, { ...commonUniforms, uFlow: current.texture, ...extraTextures });
        this.#velocityTargets = [next, current];
      };
      updateVelocity(this.#programs.advect, { uFrom: this.#velocityTargets[0].texture });
      const [currentGas, nextGas] = this.#gasTargets;
      const [currentVelocity] = this.#velocityTargets;
      gpu.drawFullscreenPass(this.#programs.gas, nextGas, {
        ...commonUniforms,
        uFlow: currentVelocity.texture,
        uFrom: currentGas.texture,
        uFuel: this.burningEdgeFuelTarget.texture,
      });
      this.#gasTargets = [nextGas, currentGas];
      updateVelocity(this.#programs.force, { uGas: nextGas.texture });
      gpu.drawFullscreenPass(this.#programs.divergence, this.#divergenceTarget, {
        ...commonUniforms,
        uFlow: this.#velocityTargets[0].texture,
      });
      for (let iteration = 0; iteration < PRESSURE_JACOBI_ITERATIONS; iteration++) {
        const [currentPressure, nextPressure] = this.#pressureTargets;
        gpu.drawFullscreenPass(this.#programs.pressure, nextPressure, {
          ...commonUniforms,
          uPressure: currentPressure.texture,
          uSpreading: this.#divergenceTarget.texture,
        });
        this.#pressureTargets = [nextPressure, currentPressure];
      }
      updateVelocity(this.#programs.balance, { uPressure: this.#pressureTargets[0].texture });
    }
  }

  advanceAndSpawnEmberFlakes(frameIndex: number, { arrivalTimeGrid }: BurnSpreadMap, fireProgress: number): void {
    for (const flake of this.#flakes) {
      const lateralTurbulence = flake.isAsh ? 46 : 70;
      const upwardLift = flake.isAsh ? 5 : 9;
      flake.velocityX =
        (flake.velocityX + (deterministicRandom(flake.id + frameIndex * 0.37) - 0.5) * lateralTurbulence) * 0.95;
      flake.velocityY = (flake.velocityY - upwardLift) * 0.97;
      flake.portraitCenterOffsetX += flake.velocityX / FRAMES_PER_SECOND;
      flake.portraitCenterOffsetY += flake.velocityY / FRAMES_PER_SECOND;
      flake.angleRadians += flake.spinPerFrame;
      flake.remainingLife -= 1 / FRAMES_PER_SECOND / flake.lifetimeSeconds;
    }
    this.#flakes = this.#flakes.filter((flake) => flake.remainingLife > 0);
    const { pageWidthPx, scale } = this.#viewport;
    for (let candidate = 0, spawned = 0; candidate < 900 && spawned < 9; candidate++) {
      const [pageU, pageV] = [
        deterministicRandom(frameIndex * 31 + candidate * 7.1),
        deterministicRandom(frameIndex * 17 + candidate * 3.3),
      ];
      const arrivalTime = readNumber(
        arrivalTimeGrid,
        Math.floor(pageV * SPREAD_GRID_HEIGHT) * SPREAD_GRID_WIDTH + Math.floor(pageU * SPREAD_GRID_WIDTH),
      );
      const timeSinceBurn = fireProgress - arrivalTime;
      if (timeSinceBurn < 0 || timeSinceBurn > 0.05) continue;
      spawned++;
      const isAsh = deterministicRandom(frameIndex + candidate * 5) > 0.72;
      this.#flakes.push({
        id: frameIndex * 50 + candidate,
        isAsh,
        portraitCenterOffsetX: ((pageU - 0.5) * pageWidthPx) / scale,
        portraitCenterOffsetY: ((pageV - 0.5) * PAGE_ASPECT_RATIO * pageWidthPx) / scale,
        velocityX: (deterministicRandom(candidate + frameIndex) - 0.5) * 160,
        velocityY: -160 - 320 * deterministicRandom(candidate * 3 + frameIndex),
        size: isAsh ? 5 + 8 * deterministicRandom(candidate) : 2.2 + 3.2 * deterministicRandom(candidate * 9),
        angleRadians: deterministicRandom(candidate) * 6,
        spinPerFrame: (deterministicRandom(candidate * 2) - 0.5) * 0.5,
        remainingLife: 1,
        lifetimeSeconds: 0.7 + 1.3 * deterministicRandom(candidate * 11),
      });
    }
  }

  renderEmberAndAshFlakes(target: RenderTarget, frameIndex: number): void {
    if (this.#flakes.length === 0) return;
    const { width, height, scale } = this.#viewport;
    const instanceData = this.#flakes.flatMap((flake) => {
      const { isAsh, portraitCenterOffsetX, portraitCenterOffsetY, size, angleRadians, remainingLife, id } = flake;
      const emberHeat = isAsh ? 0 : clamp(remainingLife * 1.4) * (0.6 + 0.6 * deterministicRandom(id * 3 + frameIndex));
      const colorAndCover = isAsh
        ? [0.03, 0.03, 0.03, 0.85 * clamp(remainingLife * 2)]
        : [7 * emberHeat, 2.4 * emberHeat, 0.45 * emberHeat, 0];
      return [
        width / 2 + portraitCenterOffsetX * scale,
        height / 2 + portraitCenterOffsetY * scale,
        size * scale,
        angleRadians,
        ...colorAndCover,
      ];
    });
    this.#gpu.uploadBuffer(this.#flakeInstanceBuffer, new Float32Array(instanceData));
    const baseStream = { buffer: this.#flakeInstanceBuffer, size: 4, stride: 8 };
    const instanceStreams = {
      aPlace: { ...baseStream, offset: 0 },
      aLook: { ...baseStream, offset: 4 },
    };
    this.#gpu.drawInstancedQuads(
      this.#programs.flake,
      target,
      { uPrint: [width, height] },
      instanceStreams,
      instanceData.length / 8,
    );
  }
}
