import { packWordDistanceAndTimingField } from "./field.ts";

export interface Typeface {
  readonly font: string;
  readonly size: number;
  readonly bold?: number;
  readonly track?: number;
  readonly glowReachPx?: number;
}

export interface PackedWordTexture {
  readonly width: number;
  readonly height: number;
  readonly margin: number;
  readonly baseline: number;
  readonly advance: number;
  readonly glowReachPx: number;
  readonly letterStartFractions: Float32Array;
  readonly rgbaTimingInkDistanceBytes: Uint8Array;
}

export const MAX_SHADER_LETTERS = 24;
const DEFAULT_GLOW_REACH_PX = 64;

const readByte = (bytes: ArrayLike<number>, index: number): number => bytes[index] ?? 0;

export class CachedWordTypesetter {
  readonly #scratchCanvas = document.createElement("canvas");
  readonly #cachedWords = new Map<string, PackedWordTexture>();

  #configureContext(face: Typeface): CanvasRenderingContext2D {
    const context = this.#scratchCanvas.getContext("2d", { willReadFrequently: true });
    if (!context) throw new Error("No canvas");
    context.font = `${face.size}px "${face.font}"`;
    context.letterSpacing = `${face.track ?? 0}px`;
    return context;
  }

  #resizeCanvasClearingSettings(width: number, height: number, face: Typeface): CanvasRenderingContext2D {
    this.#scratchCanvas.width = width;
    this.#scratchCanvas.height = height;
    return this.#configureContext(face);
  }

  measure(text: string, face: Typeface): number {
    return this.#configureContext(face).measureText(text).width;
  }

  fitToMaxWidth(text: string, face: Typeface, maxWidthPx: number): Typeface {
    const measuredWidth = this.measure(text, face);
    return measuredWidth <= maxWidthPx ? face : { ...face, size: Math.floor((face.size * maxWidthPx) / measuredWidth) };
  }

  rasterizeWord(text: string, face: Typeface): PackedWordTexture {
    const cacheKey = JSON.stringify([text, face]);
    const cached = this.#cachedWords.get(cacheKey);
    if (cached) return cached;
    const { size, bold = 0, glowReachPx = DEFAULT_GLOW_REACH_PX } = face;
    const advance = this.measure(text, face);
    const margin = glowReachPx + 6;
    const [width, height] = [Math.ceil(advance + margin * 2), Math.ceil(size * 1.35 + margin * 2)];
    const baseline = margin + size * 0.98;
    const context = this.#resizeCanvasClearingSettings(width, height, face);
    context.fillText(text, margin, baseline);
    if (bold > 0) {
      context.lineJoin = "round";
      context.lineWidth = bold;
      context.strokeText(text, margin, baseline);
    }
    const pixels = context.getImageData(0, 0, width, height).data;
    const inkAlpha = Uint8Array.from({ length: width * height }, (_, pixelIndex) =>
      readByte(pixels, pixelIndex * 4 + 3),
    );
    const letterStartFractions = Float32Array.from(
      { length: Math.min(MAX_SHADER_LETTERS, text.length) },
      (_, letterIndex) => this.measure(text.slice(0, letterIndex), face) / advance,
    );
    const rgbaTimingInkDistanceBytes = packWordDistanceAndTimingField(inkAlpha, width, height, {
      margin,
      advance,
      glowReachPx,
    });
    const packed: PackedWordTexture = {
      width,
      height,
      margin,
      baseline,
      advance,
      glowReachPx,
      letterStartFractions,
      rgbaTimingInkDistanceBytes,
    };
    this.#cachedWords.set(cacheKey, packed);
    return packed;
  }
}
