import type { Color, Point } from "./math.ts";
import { CENTERED_SIGN_QUAD_VERTEX_SHADER } from "./shaders/common.ts";
import { WORD_LETTERING_FRAGMENT_SHADER } from "./shaders/lettering.ts";
import { GLOW_PRESERVING_ALPHA_FINISH_SHADER, SOLID_OR_SOFT_WASH_SHADER } from "./shaders/pictures.ts";
import { INSTANCED_SPARK_VERTEX_SHADER, MULTI_SHAPE_SPARK_FRAGMENT_SHADER } from "./shaders/sparks.ts";
import { CachedWordTypesetter, MAX_SHADER_LETTERS, type PackedWordTexture, type Typeface } from "./word.ts";

type UniformValue = number | readonly number[] | Float32Array;
type UniformValues = Readonly<Record<string, UniformValue>>;
interface LinkedProgram {
  readonly program: WebGLProgram;
  readonly locations: Map<string, WebGLUniformLocation>;
}
type ShaderName = "lettering" | "finish" | "spark" | "wash";

const SPARK_SHAPE_IDS = { ember: 0, glint: 1, streak: 2, star: 3 };
const LETTERING_MODE_IDS = { voice: 0, title: 1, text: 2, plain: 3 };
const LETTERING_PASSES_SHADOW_GLOW_INK = [0, 1, 2] as const;

export interface AdditiveSpark {
  readonly at: Point;
  readonly size: number;
  readonly width?: number;
  readonly color: Color;
  readonly light: number;
  readonly shape?: keyof typeof SPARK_SHAPE_IDS;
  readonly turn?: number;
}

export interface InkPalette {
  readonly rest: Color;
  readonly lit: Color;
  readonly hot: Color;
  readonly glow: Color;
  readonly edge: Color;
}

export interface LetteringStyle {
  readonly at: Point;
  readonly mode: keyof typeof LETTERING_MODE_IDS;
  readonly ink: InkPalette;
  readonly outline: number;
  readonly secondsSinceSpoken: number;
  readonly spokenDurationSeconds: number;
  readonly alpha: number;
  readonly scale?: number;
  readonly key?: number;
  readonly calm?: number;
  readonly hop?: number;
  readonly seed?: number;
}

interface QuadPlacement {
  readonly at: Point;
  readonly size: Point;
  readonly alpha: number;
}

const UNIT_QUAD_VERTICES = new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]);

export class SignPress {
  readonly type: CachedWordTypesetter = new CachedWordTypesetter();
  elapsedFilmSeconds = 0;
  readonly #gl: WebGL2RenderingContext;
  readonly #programs: Record<ShaderName, LinkedProgram>;
  readonly #unitQuadBuffer: WebGLBuffer;
  readonly #sparkInstanceBuffer: WebGLBuffer;
  readonly #hdrOverlayTarget: { readonly texture: WebGLTexture; readonly framebuffer: WebGLFramebuffer };
  readonly #wordTextures = new Map<PackedWordTexture, WebGLTexture>();
  #portraitViewportTransform: Color;
  #queuedSparks: AdditiveSpark[] = [];

  constructor(canvas: HTMLCanvasElement) {
    const gl = canvas.getContext("webgl2", { alpha: true, preserveDrawingBuffer: true, antialias: false });
    if (!gl) throw new Error("Signs need WebGL 2");
    this.#gl = gl;
    this.#portraitViewportTransform = [0, 0, 1];
    this.#programs = {
      lettering: this.#linkProgram(CENTERED_SIGN_QUAD_VERTEX_SHADER, WORD_LETTERING_FRAGMENT_SHADER),
      finish: this.#linkProgram(CENTERED_SIGN_QUAD_VERTEX_SHADER, GLOW_PRESERVING_ALPHA_FINISH_SHADER),
      spark: this.#linkProgram(INSTANCED_SPARK_VERTEX_SHADER, MULTI_SHAPE_SPARK_FRAGMENT_SHADER),
      wash: this.#linkProgram(CENTERED_SIGN_QUAD_VERTEX_SHADER, SOLID_OR_SOFT_WASH_SHADER),
    };
    this.#unitQuadBuffer = gl.createBuffer();
    this.#sparkInstanceBuffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, this.#unitQuadBuffer);
    gl.bufferData(gl.ARRAY_BUFFER, UNIT_QUAD_VERTICES, gl.STATIC_DRAW);
    const hdrTexture = this.#createLinearClampedTexture();
    const { width, height } = canvas;
    if (!gl.getExtension("EXT_color_buffer_float")) throw new Error("Signs need float targets");
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, width, height, 0, gl.RGBA, gl.HALF_FLOAT, null);
    const framebuffer = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, hdrTexture, 0);
    this.#hdrOverlayTarget = { texture: hdrTexture, framebuffer };
    gl.viewport(0, 0, width, height);
    gl.enable(gl.BLEND);
  }

  #linkProgram(vertexSource: string, fragmentSource: string): LinkedProgram {
    const gl = this.#gl;
    const program = gl.createProgram();
    for (const [shaderType, source] of [
      [gl.VERTEX_SHADER, vertexSource],
      [gl.FRAGMENT_SHADER, fragmentSource],
    ] as const) {
      const shader = gl.createShader(shaderType);
      if (!shader) throw new Error("No shader");
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      if (gl.getShaderParameter(shader, gl.COMPILE_STATUS) !== true)
        throw new Error(gl.getShaderInfoLog(shader) ?? "Bad shader");
      gl.attachShader(program, shader);
    }
    gl.bindAttribLocation(program, 0, "a");
    gl.linkProgram(program);
    if (gl.getProgramParameter(program, gl.LINK_STATUS) !== true)
      throw new Error(gl.getProgramInfoLog(program) ?? "Bad program");
    const locations = new Map<string, WebGLUniformLocation>();
    const activeUniformCount = Number(gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS));
    for (let index = 0; index < activeUniformCount; index++) {
      const name = gl.getActiveUniform(program, index)?.name;
      const location = name === undefined ? null : gl.getUniformLocation(program, name);
      if (name !== undefined && location) locations.set(name.replace("[0]", ""), location);
    }
    return { program, locations };
  }

  #createLinearClampedTexture(): WebGLTexture {
    const gl = this.#gl;
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return texture;
  }

  #bindShader(name: ShaderName, values: UniformValues): void {
    const gl = this.#gl;
    const { program, locations } = this.#programs[name];
    gl.useProgram(program);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.#unitQuadBuffer);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    const canvasSize = [gl.drawingBufferWidth, gl.drawingBufferHeight];
    const allUniforms: UniformValues = {
      uPrint: canvasSize,
      uView: this.#portraitViewportTransform,
      uTime: this.elapsedFilmSeconds,
      ...values,
    };
    for (const [key, value] of Object.entries(allUniforms)) {
      const location = locations.get(key);
      if (!location) continue;
      if (typeof value === "number") gl.uniform1f(location, value);
      else if (value instanceof Float32Array) gl.uniform1fv(location, value);
      else if (value.length === 2) gl.uniform2fv(location, value);
      else if (value.length === 3) gl.uniform3fv(location, value);
      else gl.uniform4fv(location, value);
    }
  }

  #drawQuad(name: ShaderName, localBox: readonly number[], values: UniformValues, texture?: WebGLTexture): void {
    const gl = this.#gl;
    this.#bindShader(name, { uBox: localBox, uRot: 0, uScale: 1, ...values });
    if (texture) {
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, texture);
    }
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }

  setPortraitViewportTransform(offsetX: number, scale: number, offsetY = 0): void {
    this.flushQueuedSparks();
    this.#portraitViewportTransform = [offsetX, offsetY, scale];
  }

  beginFrame(elapsedFilmSeconds: number): void {
    const gl = this.#gl;
    this.elapsedFilmSeconds = elapsedFilmSeconds;
    this.#queuedSparks = [];
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.#hdrOverlayTarget.framebuffer);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  }

  finishFrame(): void {
    const gl = this.#gl;
    this.flushQueuedSparks();
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.blendFunc(gl.ONE, gl.ZERO);
    const fullCanvasBox = [0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight];
    this.#drawQuad("finish", fullCanvasBox, { uC: [0, 0], uView: [0, 0, 1] }, this.#hdrOverlayTarget.texture);
  }

  drawLetteringGroupInThreePasses(
    words: readonly { readonly text: string; readonly face: Typeface; readonly look: LetteringStyle }[],
  ): void {
    const gl = this.#gl;
    const seenWords = words.filter(({ look }) => look.alpha > 0);
    const preparedWords = seenWords.map(({ text, face, look }) => {
      const packedWord = this.type.rasterizeWord(text, face);
      let texture = this.#wordTextures.get(packedWord);
      if (!texture) {
        texture = this.#createLinearClampedTexture();
        const { width, height, rgbaTimingInkDistanceBytes } = packedWord;
        gl.texImage2D(
          gl.TEXTURE_2D,
          0,
          gl.RGBA,
          width,
          height,
          0,
          gl.RGBA,
          gl.UNSIGNED_BYTE,
          rgbaTimingInkDistanceBytes,
        );
        this.#wordTextures.set(packedWord, texture);
      }
      return { packedWord, texture, face, look };
    });
    for (const pass of LETTERING_PASSES_SHADOW_GLOW_INK) {
      for (const { packedWord, texture, face, look } of preparedWords) {
        const letterStarts = new Float32Array(MAX_SHADER_LETTERS);
        letterStarts.set(packedWord.letterStartFractions);
        const { ink } = look;
        this.#drawQuad(
          "lettering",
          [-packedWord.advance / 2 - packedWord.margin, -packedWord.baseline, packedWord.width, packedWord.height],
          {
            uC: look.at,
            uScale: look.scale ?? 1,
            uPx: [packedWord.width, packedWord.height],
            uAdv: packedWord.advance,
            uRange: packedWord.glowReachPx,
            uL: letterStarts,
            uN: packedWord.letterStartFractions.length,
            uH: face.size * 0.72,
            uPass: pass,
            uMode: LETTERING_MODE_IDS[look.mode],
            uRest: ink.rest,
            uLit: ink.lit,
            uHot: ink.hot,
            uGlow: ink.glow,
            uEdge: ink.edge,
            uOut: look.outline,
            uSince: look.secondsSinceSpoken,
            uDur: look.spokenDurationSeconds,
            uA: look.alpha,
            uKey: look.key ?? 0,
            uCalm: look.calm ?? 1,
            uHop: look.hop ?? 0,
            uSeed: look.seed ?? 0,
          },
          texture,
        );
      }
    }
  }

  drawInkOrSoftWash({ at, size, alpha }: QuadPlacement, inkRgb: Color, softRadialFalloff = false): void {
    const localBox = [-size[0] / 2, -size[1] / 2, ...size];
    this.#drawQuad("wash", localBox, { uC: at, uA: alpha, uInk: inkRgb, uSoft: softRadialFalloff ? 1 : 0 });
  }

  queueSparks(...sparks: readonly AdditiveSpark[]): void {
    this.#queuedSparks.push(...sparks);
  }

  flushQueuedSparks(): void {
    const gl = this.#gl;
    const visibleSparks = this.#queuedSparks.filter((spark) => spark.light > 0 && spark.size > 0);
    this.#queuedSparks = [];
    if (visibleSparks.length === 0) return;
    const instanceData = new Float32Array(visibleSparks.length * 12);
    for (const [index, spark] of visibleSparks.entries()) {
      instanceData.set(
        [
          ...spark.at,
          spark.width ?? spark.size,
          spark.size,
          ...spark.color,
          spark.light,
          SPARK_SHAPE_IDS[spark.shape ?? "ember"],
          spark.turn ?? 0,
        ],
        index * 12,
      );
    }
    this.#bindShader("spark", {});
    gl.bindBuffer(gl.ARRAY_BUFFER, this.#sparkInstanceBuffer);
    gl.bufferData(gl.ARRAY_BUFFER, instanceData, gl.DYNAMIC_DRAW);
    const attributeLocations = ["i0", "i1", "i2"].map((name) =>
      gl.getAttribLocation(this.#programs.spark.program, name),
    );
    for (const [slotIndex, location] of attributeLocations.entries()) {
      gl.enableVertexAttribArray(location);
      gl.vertexAttribPointer(location, 4, gl.FLOAT, false, 48, slotIndex * 16);
      gl.vertexAttribDivisor(location, 1);
    }
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, visibleSparks.length);
    for (const location of attributeLocations) {
      gl.vertexAttribDivisor(location, 0);
      gl.disableVertexAttribArray(location);
    }
  }
}
