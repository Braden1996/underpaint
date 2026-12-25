const VERTEX = `#version 300 es
out vec2 at;
void main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);at=vec2(p.x,1.-p.y);gl_Position=vec4(p*2.-1.,0.,1.);}`;

/** Anything that a picture on the card can be made from. */
export type Source = HTMLCanvasElement | HTMLImageElement | HTMLVideoElement;

/** A canvas that one program fills. In the program `at` goes from the upper left corner to the lower right one. */
export class Pane {
  readonly canvas: HTMLCanvasElement;
  readonly #gl: WebGL2RenderingContext;
  readonly #program: WebGLProgram;
  readonly #places = new Map<string, WebGLUniformLocation | null>();
  readonly #pictures = new Map<string, { readonly unit: number; readonly texture: WebGLTexture }>();

  private constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext, program: WebGLProgram) {
    this.canvas = canvas;
    this.#gl = gl;
    this.#program = program;
    gl.useProgram(program);
    gl.bindVertexArray(gl.createVertexArray());
  }

  /** Nothing where the browser has no WebGL 2. */
  static open(canvas: HTMLCanvasElement, fragment: string, hasAlpha = false): Pane | undefined {
    const gl = canvas.getContext("webgl2", {
      alpha: hasAlpha,
      antialias: false,
      depth: false,
      powerPreference: "high-performance",
    });
    if (gl === null) {
      return undefined;
    }
    const program = gl.createProgram();
    for (const [kind, text] of [
      [gl.VERTEX_SHADER, VERTEX],
      [gl.FRAGMENT_SHADER, `#version 300 es\nprecision highp float;\nin vec2 at;\nout vec4 paint;\n${fragment}`],
    ] as const) {
      const shader = gl.createShader(kind);
      if (shader === null) {
        return undefined;
      }
      gl.shaderSource(shader, text);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (gl.getProgramParameter(program, gl.LINK_STATUS) !== true) {
      reportError(new Error(`The program of a pane does not link: ${gl.getProgramInfoLog(program) ?? ""}`));
      return undefined;
    }
    return new Pane(canvas, gl, program);
  }

  #place(name: string): WebGLUniformLocation | null {
    const known = this.#places.get(name);
    if (known !== undefined) {
      return known;
    }
    const place = this.#gl.getUniformLocation(this.#program, name);
    this.#places.set(name, place);
    return place;
  }

  /** One number, or up to four that belong together. */
  set(name: string, ...[x, y, z, w]: readonly [number, number?, number?, number?]): void {
    const [gl, place] = [this.#gl, this.#place(name)];
    if (y === undefined) {
      gl.uniform1f(place, x);
    } else if (z === undefined) {
      gl.uniform2f(place, x, y);
    } else if (w === undefined) {
      gl.uniform3f(place, x, y, z);
    } else {
      gl.uniform4f(place, x, y, z, w);
    }
  }

  /** A list of fours. */
  list(name: string, values: Float32Array): void {
    this.#gl.uniform4fv(this.#place(name), values);
  }

  /** Puts a picture, or the frame that a film shows now, under a name of the program. A soft one can be read blurred. */
  picture(name: string, source: Source, isSoft = false): void {
    const gl = this.#gl;
    const known = this.#pictures.get(name);
    const unit = known?.unit ?? this.#pictures.size;
    gl.activeTexture(gl.TEXTURE0 + unit);
    if (known === undefined) {
      const texture = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, isSoft ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR);
      this.#pictures.set(name, { unit, texture });
      gl.uniform1i(this.#place(name), unit);
    }
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source);
    if (isSoft) {
      gl.generateMipmap(gl.TEXTURE_2D);
    }
  }

  /** Fills the canvas, or a part of it that starts at the upper left corner. */
  draw(width: number = this.canvas.width, height: number = this.canvas.height): void {
    this.#gl.viewport(0, this.canvas.height - height, width, height);
    this.#gl.drawArrays(this.#gl.TRIANGLES, 0, 3);
  }
}

/** Loads a picture and waits until it can be drawn. */
export async function loadPicture(address: string): Promise<HTMLImageElement> {
  const picture = new Image();
  picture.src = address;
  await picture.decode();
  return picture;
}
