import {
  Color,
  DepthTexture,
  HalfFloatType,
  LinearFilter,
  type PerspectiveCamera,
  type Scene,
  ShaderMaterial,
  type Texture,
  Vector2,
  WebGLRenderTarget,
  type WebGLRenderer,
} from "three";
import type { Focus } from "./focus.ts";
import { FullScreenQuad } from "three/addons/postprocessing/Pass.js";

/**
 * Where a bright thing ends before a dark one, the middle of their light is still white, and the edge has steps. So light
 * is squeezed below one before the edges are made soft, and let out again after that.
 */
export const SQUEEZE = `
uniform float exposure;
vec3 squeeze(vec3 light) {
  light = max(light, 0.0) * exposure;
  return light / (1.0 + max(light.r, max(light.g, light.b)));
}`;

const LET_OUT = `
vec3 letOut(vec3 light) { return light / max(1.0 - max(light.r, max(light.g, light.b)), 0.004); }`;

const VERTEX = `
varying vec2 at;
void main() {
  at = uv;
  gl_Position = vec4(position.xy, 0.0, 1.0);
}`;

/** One large pixel for many small ones, with only the light that is too bright for the picture. */
const BRIGHT = `
varying vec2 at;
uniform sampler2D light;
uniform vec2 cell;${LET_OUT}
void main() {
  vec3 sum = vec3(0.0);
  for (int row = 0; row < 4; row++) for (int column = 0; column < 4; column++) {
    vec3 one = letOut(texture2D(light, at + (vec2(float(column), float(row)) - 1.5) / 4.0 * cell).rgb);
    sum += clamp(one - 1.6, 0.0, 4.0);
  }
  gl_FragColor = vec4(sum / 16.0, 1.0);
}`;

const SPREAD = `
varying vec2 at;
uniform sampler2D light;
uniform vec2 way;
uniform int reach;
void main() {
  vec3 sum = vec3(0.0);
  for (int one = -reach; one <= reach; one++) sum += texture2D(light, at + way * float(one)).rgb;
  gl_FragColor = vec4(sum / float(2 * reach + 1), 1.0);
}`;

/** Samples on each side of a pixel that is out of focus. */
const TAPS = 16;

/** A picture out of focus, one way at a time. What is empty has no colour, so nothing dark comes in from it. */
const SOFTEN = `
varying vec2 at;
uniform sampler2D light;
uniform vec2 way;
void main() {
  vec4 sum = vec4(0.0);
  float all = 0.0;
  for (int one = -${TAPS}; one <= ${TAPS}; one++) {
    float away = float(one) * 3.0 / float(${TAPS});
    float weight = exp(-0.5 * away * away);
    sum += texture2D(light, at + way * away) * weight;
    all += weight;
  }
  gl_FragColor = sum / all;
}`;

/** Lays a soft group over the picture without it. What stands in front of the whole group keeps its own edge. */
const LAY = `
varying vec2 at;
uniform sampler2D light, layer, deep;
uniform float close, end, near;
void main() {
  float depth = texture2D(deep, at).r;
  float far = close * end / (end - depth * (end - close));
  vec4 over = texture2D(layer, at) * step(near, far);
  gl_FragColor = vec4(over.rgb + texture2D(light, at).rgb * (1.0 - over.a), 1.0);
}`;

/** Corners get a little less light, bright light rolls off to white, and the file stores it as a screen wants it. */
const DEVELOP = `
varying vec2 at;
uniform sampler2D light, glow;
uniform float corners;${LET_OUT}
void main() {
  vec2 place = at * 2.0 - 1.0;
  vec3 seen = letOut(texture2D(light, at).rgb) * (1.0 - corners * dot(place, place)) + texture2D(glow, at).rgb * 0.5;
  seen = clamp((seen * (2.51 * seen + 0.03)) / (seen * (2.43 * seen + 0.59) + 0.14), 0.0, 1.0);
  gl_FragColor = vec4(mix(1.055 * pow(seen, vec3(1.0 / 2.4)) - 0.055, seen * 12.92, step(seen, vec3(0.0031308))), 1.0);
}`;

const pass = (fragmentShader: string, uniforms: ShaderMaterial["uniforms"]): FullScreenQuad =>
  new FullScreenQuad(
    new ShaderMaterial({ vertexShader: VERTEX, fragmentShader, uniforms, depthTest: false, depthWrite: false }),
  );

/** The film is this wide when its glow is worked out, and one large pixel of the glow is eight of its pixels. */
const GLOW = 1280 / 8;

const soft = (): WebGLRenderTarget =>
  new WebGLRenderTarget(1, 1, { type: HalfFloatType, depthBuffer: false, magFilter: LinearFilter });

/** How large the picture is in pixels, and how much darker the corners are. */
interface Picture {
  wide: number;
  high: number;
  corners: number;
  /** What is out of focus. */
  focus?: Focus | undefined;
}

/** Takes a picture as the film does: all the light first, then the glow round what is bright, then the curve. */
export class Lens {
  /** How far away everything is. */
  readonly #deep = new DepthTexture(1, 1);
  readonly #light = new WebGLRenderTarget(1, 1, { type: HalfFloatType, samples: 4, depthTexture: this.#deep });
  readonly #small = [soft(), soft()] as const;
  /** One group alone, and the pictures between two passes. They are as large as the picture, and only made for a soft one. */
  readonly #alone = new WebGLRenderTarget(1, 1, { type: HalfFloatType, samples: 4 });
  readonly #flat = [soft(), soft(), soft(), soft()] as const;
  readonly #uniforms = {
    light: { value: this.#light.texture },
    glow: { value: this.#small[0].texture },
    cell: { value: new Vector2() },
    way: { value: new Vector2() },
    reach: { value: 1 },
    corners: { value: 0 },
    layer: { value: this.#flat[0].texture },
    deep: { value: this.#deep },
    close: { value: 0.05 },
    end: { value: 200 },
    near: { value: 0 },
  };
  readonly #passes = [BRIGHT, SPREAD, DEVELOP, SOFTEN, LAY].map((code) => pass(code, this.#uniforms));

  /** Draws into the part of the canvas that the renderer is set to. */
  take(renderer: WebGLRenderer, graph: Scene, camera: PerspectiveCamera, how: Picture): void {
    const [bright, spread, develop] = this.#passes;
    const { light, cell, way, reach, corners } = this.#uniforms;
    const [one, other] = this.#small;
    const [w, h] = [GLOW, Math.max(1, Math.round((GLOW * how.high) / how.wide))];
    this.#light.setSize(Math.max(1, Math.round(how.wide)), Math.max(1, Math.round(how.high)));
    for (const small of this.#small) small.setSize(w, h);
    corners.value = how.corners;
    const seen = how.focus ? this.#soft(renderer, graph, camera, how.focus) : this.#sharp(renderer, graph, camera);

    light.value = seen;
    cell.value.set(1 / w, 1 / h);
    renderer.setRenderTarget(one);
    bright?.render(renderer);
    for (reach.value = 1; reach.value <= 3; reach.value += 1) {
      for (const [from, to, across] of [
        [one, other, true],
        [other, one, false],
      ] as const) {
        light.value = from.texture;
        way.value.set(across ? 1 / w : 0, across ? 0 : 1 / h);
        renderer.setRenderTarget(to);
        spread?.render(renderer);
      }
    }
    light.value = seen;
    renderer.setRenderTarget(null);
    develop?.render(renderer);
  }

  #sharp(renderer: WebGLRenderer, graph: Scene, camera: PerspectiveCamera): Texture {
    renderer.setRenderTarget(this.#light);
    renderer.render(graph, camera);
    return this.#light.texture;
  }

  /** Blurs `from` into `to`, by this share of its width. */
  #blur(renderer: WebGLRenderer, from: Texture, to: WebGLRenderTarget, reach: number): void {
    const soften = this.#passes.at(3);
    const { light, way } = this.#uniforms;
    const [between] = this.#flat;
    const { width, height } = this.#light;
    light.value = from;
    way.value.set(reach, 0);
    renderer.setRenderTarget(between);
    soften?.render(renderer);
    light.value = between.texture;
    way.value.set(0, (reach * width) / height);
    renderer.setRenderTarget(to);
    soften?.render(renderer);
  }

  /** Draws what is sharp, then each soft group by itself, and lays them over each other. */
  #soft(renderer: WebGLRenderer, graph: Scene, camera: PerspectiveCamera, focus: Focus): Texture {
    const { width, height } = this.#light;
    for (const target of [this.#alone, ...this.#flat]) target.setSize(width, height);
    const { light, layer, close, end, near } = this.#uniforms;
    const [, blurry, one, other] = this.#flat;
    [close.value, end.value] = [camera.near, camera.far];
    const lay = this.#passes.at(4);
    const { autoUpdate } = renderer.shadowMap;
    const clear = { colour: renderer.getClearColor(new Color()), alpha: renderer.getClearAlpha() };
    // Every pass throws the same shadows, so they are drawn once.
    focus.rest();
    let seen = this.#sharp(renderer, graph, camera);
    renderer.shadowMap.autoUpdate = false;
    let [to, spare] = [one, other];
    for (const group of focus.layers) {
      group.only();
      renderer.setClearColor(0x000000, 0);
      renderer.setRenderTarget(this.#alone);
      renderer.render(graph, camera);
      renderer.setClearColor(clear.colour, clear.alpha);
      this.#blur(renderer, this.#alone.texture, blurry, group.reach);
      [light.value, layer.value, near.value] = [seen, blurry.texture, group.near];
      renderer.setRenderTarget(to);
      lay?.render(renderer);
      seen = to.texture;
      [to, spare] = [spare, to];
    }
    focus.all();
    renderer.shadowMap.autoUpdate = autoUpdate;
    if (focus.whole === 0) return seen;
    this.#blur(renderer, seen, to, focus.whole);
    return to.texture;
  }

  end(): void {
    for (const target of [this.#light, this.#alone, ...this.#flat, ...this.#small]) target.dispose();
    this.#deep.dispose();
    for (const one of this.#passes) {
      one.material.dispose();
      one.dispose();
    }
  }
}

/** The light that the curve turns into this share of white. */
const before = (seen: number): number => {
  const share = Math.min(0.95, seen);
  const [square, line, rest] = [2.51 - 2.43 * share, 0.03 - 0.59 * share, -0.14 * share];
  return (-line + Math.sqrt(line * line - 4 * square * rest)) / (2 * square);
};

/** What to write for a colour that the curve must not change: for lines and grounds that are not part of the film. */
export const undeveloped = (colour: string): Color => {
  const { r, g, b } = new Color(colour);
  const light = new Color(before(r), before(g), before(b));
  return light.multiplyScalar(1 / (1 + Math.max(light.r, light.g, light.b)));
};
