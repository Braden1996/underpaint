import { FILM, GLASS, SHEET, VERTEX } from "./shaders.ts";

/** Colour that starts at one point of a piece, in pixels from its middle, and runs through its glass. */
export interface Wave {
  readonly from: readonly [x: number, y: number];
  readonly since: number;
  /** Red, green and blue, each from 0 to 1. */
  readonly tint: readonly [number, number, number];
}

/** One piece of glass at one moment, in pixels of the film. */
export interface Pane {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
  readonly corner: number;
  readonly seen: number;
  /** The last two waves, the older one first. */
  readonly waves: readonly Wave[];
}

export interface Ink {
  readonly texture: WebGLTexture;
  readonly width: number;
  readonly height: number;
}

type Uniform = (name: string) => WebGLUniformLocation | null;

function broken(what: string | null): Error {
  return new Error(`the glass cannot be drawn: ${what ?? "no reason given"}`);
}

function programOf(gl: WebGL2RenderingContext, fragment: string): WebGLProgram {
  const program = gl.createProgram();
  for (const [kind, text] of [
    [gl.VERTEX_SHADER, VERTEX],
    [gl.FRAGMENT_SHADER, fragment],
  ] as const) {
    const shader = gl.createShader(kind);
    if (shader === null) {
      throw broken("no shader");
    }
    gl.shaderSource(shader, text);
    gl.compileShader(shader);
    if (gl.getShaderParameter(shader, gl.COMPILE_STATUS) !== true) {
      throw broken(gl.getShaderInfoLog(shader));
    }
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  return program;
}

/** Draws a film and pieces of glass over it. */
export class Glass {
  readonly #gl: WebGL2RenderingContext;
  readonly #width: number;
  readonly #height: number;
  readonly #film: WebGLTexture;
  readonly #behind: WebGLProgram;
  readonly #pane: WebGLProgram;
  readonly #sheet: WebGLProgram;
  readonly #sheetInk: WebGLTexture;

  constructor(gl: WebGL2RenderingContext, width: number, height: number) {
    this.#gl = gl;
    this.#width = width;
    this.#height = height;
    this.#behind = programOf(gl, FILM);
    this.#pane = programOf(gl, GLASS);
    this.#sheet = programOf(gl, SHEET);
    this.#sheetInk = this.#texture(gl.LINEAR);
    this.#film = this.#texture(gl.LINEAR_MIPMAP_LINEAR);
    gl.bindVertexArray(gl.createVertexArray());
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  }

  #texture(small: number): WebGLTexture {
    const gl = this.#gl;
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.MIRRORED_REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.MIRRORED_REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, small);
    return texture;
  }

  /** Room for what is written on a piece. */
  ink(width: number, height: number): Ink {
    const gl = this.#gl;
    const texture = this.#texture(gl.LINEAR);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    return { texture, width, height };
  }

  /** Takes the element as it looks now. A page may only call this while its canvas paints. */
  write({ texture }: Ink, element: Element): void {
    const gl = this.#gl;
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.texElementSubImage2D(gl.TEXTURE_2D, 0, 0, 0, element);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
  }

  /** Draws the film alone, out of focus by some pixels. Everything else goes over it, one after the other. */
  begin(pixels: Uint8Array, soft: number): void {
    const gl = this.#gl;
    const [width, height] = [this.#width, this.#height];
    gl.viewport(0, 0, width, height);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.#film);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.disable(gl.BLEND);
    gl.useProgram(this.#behind);
    gl.uniform2f(gl.getUniformLocation(this.#behind, "size"), width, height);
    gl.uniform1f(gl.getUniformLocation(this.#behind, "soft"), soft);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.enable(gl.BLEND);
  }

  /** Lays a canvas over everything that is there. */
  lay(canvas: HTMLCanvasElement): void {
    const gl = this.#gl;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.#sheetInk);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, canvas);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.useProgram(this.#sheet);
    gl.uniform2f(gl.getUniformLocation(this.#sheet, "size"), this.#width, this.#height);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  draw(pane: Pane, ink: Ink, time: number): void {
    const gl = this.#gl;
    const at: Uniform = (name) => gl.getUniformLocation(this.#pane, name);
    gl.useProgram(this.#pane);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, ink.texture);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.#film);
    gl.uniform1i(at("film"), 0);
    gl.uniform1i(at("ink"), 1);
    gl.uniform2f(at("size"), this.#width, this.#height);
    gl.uniform2f(at("sheet"), ink.width, ink.height);
    const [across, down] = [pane.width / 2, pane.height / 2];
    gl.uniform4f(at("place"), pane.left + across, pane.top + down, across, down);
    gl.uniform1f(at("corner"), pane.corner);
    gl.uniform1f(at("seen"), pane.seen);
    gl.uniform1f(at("time"), time);
    for (const index of [0, 1]) {
      const wave = pane.waves[index];
      gl.uniform4f(at(`wave[${index}]`), ...(wave?.from ?? [0, 0]), wave?.since ?? 0, wave === undefined ? 0 : 1);
      gl.uniform3f(at(`tint[${index}]`), ...(wave?.tint ?? [0, 0, 0]));
    }
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
}
