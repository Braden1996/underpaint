import { FULLSCREEN_QUAD_VERTEX_SHADER } from "./shaders/common.ts";

type UniformValue = number | readonly number[] | WebGLTexture;
type UniformValues = Readonly<Record<string, UniformValue>>;

export interface RenderTarget {
  readonly texture: WebGLTexture;
  readonly framebuffer: WebGLFramebuffer;
  readonly width: number;
  readonly height: number;
}

export interface VertexStream {
  readonly buffer: WebGLBuffer;
  readonly size: number;
  readonly stride: number;
  readonly offset: number;
}

interface UniformDescriptor {
  readonly location: WebGLUniformLocation;
  readonly glType: number;
}
export interface LinkedProgram {
  readonly program: WebGLProgram;
  readonly uniforms: ReadonlyMap<string, UniformDescriptor>;
}

const UNIT_QUAD_CORNERS = new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]);

export class LetterGpu {
  readonly gl: WebGL2RenderingContext;
  readonly width: number;
  readonly height: number;
  readonly #unitQuadBuffer: WebGLBuffer;

  constructor(canvas: HTMLCanvasElement) {
    const gl = canvas.getContext("webgl2", { alpha: true, preserveDrawingBuffer: true, antialias: false });
    if (!gl) throw new Error("Letters need WebGL 2");
    if (!gl.getExtension("EXT_color_buffer_float")) throw new Error("Letters need float targets");
    gl.getExtension("OES_texture_float_linear");
    this.gl = gl;
    this.width = canvas.width;
    this.height = canvas.height;
    this.#unitQuadBuffer = this.createBuffer(UNIT_QUAD_CORNERS);
  }

  linkProgram(vertexSource: string, fragmentSource: string): LinkedProgram {
    const { gl } = this;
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
    gl.linkProgram(program);
    if (gl.getProgramParameter(program, gl.LINK_STATUS) !== true)
      throw new Error(gl.getProgramInfoLog(program) ?? "Bad program");
    const uniforms = new Map<string, UniformDescriptor>();
    const activeUniformCount = Number(gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS));
    for (let index = 0; index < activeUniformCount; index++) {
      const info = gl.getActiveUniform(program, index);
      const location = info && gl.getUniformLocation(program, info.name);
      if (info && location) uniforms.set(info.name.replace("[0]", ""), { location, glType: info.type });
    }
    return { program, uniforms };
  }

  linkFullscreenProgram(fragmentSource: string): LinkedProgram {
    return this.linkProgram(FULLSCREEN_QUAD_VERTEX_SHADER, fragmentSource);
  }

  createBuffer(initialData?: Float32Array): WebGLBuffer {
    const { gl } = this;
    const buffer = gl.createBuffer();
    if (initialData) this.uploadBuffer(buffer, initialData);
    return buffer;
  }

  uploadBuffer(buffer: WebGLBuffer, data: Float32Array): void {
    const { gl } = this;
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
  }

  #createClampedTexture(magFilter: number, minFilter: number = magFilter): WebGLTexture {
    const { gl } = this;
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, minFilter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, magFilter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return texture;
  }

  uploadImageTexture(source: TexImageSource, generateMipmaps = false): WebGLTexture {
    const { gl } = this;
    const texture = this.#createClampedTexture(gl.LINEAR, generateMipmaps ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source);
    if (generateMipmaps) gl.generateMipmap(gl.TEXTURE_2D);
    return texture;
  }

  uploadSingleChannelFloatTexture(
    data: Float32Array,
    width: number,
    height: number,
    linearFilter: boolean,
  ): WebGLTexture {
    const { gl } = this;
    const texture = this.#createClampedTexture(linearFilter ? gl.LINEAR : gl.NEAREST);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.R32F, width, height, 0, gl.RED, gl.FLOAT, data);
    return texture;
  }

  createFloatTarget(width: number, height: number, withDepthBuffer = false): RenderTarget {
    const { gl } = this;
    const texture = this.#createClampedTexture(gl.LINEAR);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA16F, width, height);
    const framebuffer = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
    if (withDepthBuffer) {
      const depthRenderbuffer = gl.createRenderbuffer();
      gl.bindRenderbuffer(gl.RENDERBUFFER, depthRenderbuffer);
      gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, width, height);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depthRenderbuffer);
    }
    return { texture, framebuffer, width, height };
  }

  clearTarget(target: RenderTarget, fillValue = 0): void {
    const { gl } = this;
    gl.bindFramebuffer(gl.FRAMEBUFFER, target.framebuffer);
    gl.clearColor(fillValue, fillValue, fillValue, fillValue);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  }

  #bindProgramAndUniforms(
    { program, uniforms }: LinkedProgram,
    target: RenderTarget | null,
    values: UniformValues,
  ): void {
    const { gl } = this;
    gl.bindFramebuffer(gl.FRAMEBUFFER, target?.framebuffer ?? null);
    gl.viewport(0, 0, target?.width ?? this.width, target?.height ?? this.height);
    gl.useProgram(program);
    let textureUnit = 0;
    for (const [name, value] of Object.entries(values)) {
      const uniform = uniforms.get(name);
      if (!uniform) continue;
      const { location, glType } = uniform;
      if (typeof value === "number") gl.uniform1f(location, value);
      else if (value instanceof WebGLTexture) {
        gl.activeTexture(gl.TEXTURE0 + textureUnit);
        gl.bindTexture(gl.TEXTURE_2D, value);
        gl.uniform1i(location, textureUnit++);
      } else if (glType === gl.FLOAT_MAT3) gl.uniformMatrix3fv(location, false, value);
      else if (glType === gl.FLOAT_VEC2) gl.uniform2fv(location, value);
      else if (glType === gl.FLOAT) gl.uniform1fv(location, value);
      else gl.uniform3fv(location, value);
    }
  }

  #attachVertexStreams(
    { program }: LinkedProgram,
    streams: Readonly<Record<string, VertexStream>>,
    instanceDivisor: number,
  ): () => void {
    const { gl } = this;
    const enabledLocations: number[] = [];
    for (const [name, { buffer, size, stride, offset }] of Object.entries(streams)) {
      const location = gl.getAttribLocation(program, name);
      if (location < 0) continue;
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.enableVertexAttribArray(location);
      gl.vertexAttribPointer(location, size, gl.FLOAT, false, stride * 4, offset * 4);
      gl.vertexAttribDivisor(location, instanceDivisor);
      enabledLocations.push(location);
    }
    return () => {
      for (const location of enabledLocations) {
        gl.vertexAttribDivisor(location, 0);
        gl.disableVertexAttribArray(location);
      }
    };
  }

  drawFullscreenPass(program: LinkedProgram, targetOrCanvas: RenderTarget | null, values: UniformValues): void {
    const { gl } = this;
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    const [width, height] = [targetOrCanvas?.width ?? this.width, targetOrCanvas?.height ?? this.height];
    this.#bindProgramAndUniforms(program, targetOrCanvas, { uPx: [1 / width, 1 / height], ...values });
    const detach = this.#attachVertexStreams(
      program,
      { a: { buffer: this.#unitQuadBuffer, size: 2, stride: 2, offset: 0 } },
      0,
    );
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    detach();
  }

  drawDepthTestedMesh(
    program: LinkedProgram,
    target: RenderTarget,
    values: UniformValues,
    streams: Readonly<Record<string, VertexStream>>,
    vertexCount: number,
  ): void {
    const { gl } = this;
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    this.#bindProgramAndUniforms(program, target, values);
    const detach = this.#attachVertexStreams(program, streams, 0);
    gl.drawArrays(gl.TRIANGLES, 0, vertexCount);
    detach();
  }

  drawInstancedQuads(
    program: LinkedProgram,
    target: RenderTarget,
    values: UniformValues,
    instanceStreams: Readonly<Record<string, VertexStream>>,
    instanceCount: number,
  ): void {
    const { gl } = this;
    gl.disable(gl.DEPTH_TEST);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    this.#bindProgramAndUniforms(program, target, values);
    const detachQuad = this.#attachVertexStreams(
      program,
      { a: { buffer: this.#unitQuadBuffer, size: 2, stride: 2, offset: 0 } },
      0,
    );
    const detachInstances = this.#attachVertexStreams(program, instanceStreams, 1);
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, instanceCount);
    detachInstances();
    detachQuad();
  }

  deleteTextures(...textures: readonly WebGLTexture[]): void {
    for (const texture of textures) this.gl.deleteTexture(texture);
  }
}
