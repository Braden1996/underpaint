import {
  Color,
  HalfFloatType,
  LinearFilter,
  type PerspectiveCamera,
  type Scene,
  ShaderMaterial,
  Vector2,
  WebGLRenderTarget,
  type WebGLRenderer,
} from "three";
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

/**
 * Corners get a little less light, bright light rolls off to white, and the file stores it as a screen wants it. A screen
 * has few dark colours, so the light of a lamp would end in rings on a smooth wall, each a little too green or too red.
 * Noise smaller than one step of a colour hides them.
 */
const DEVELOP = `
varying vec2 at;
uniform sampler2D light, glow;
uniform float corners;${LET_OUT}
float speck(vec2 pixel) { return fract(52.9829189 * fract(dot(pixel, vec2(0.06711056, 0.00583715)))) - 0.5; }
void main() {
  vec2 place = at * 2.0 - 1.0;
  vec3 seen = letOut(texture2D(light, at).rgb) * (1.0 - corners * dot(place, place)) + texture2D(glow, at).rgb * 0.5;
  seen = clamp((seen * (2.51 * seen + 0.03)) / (seen * (2.43 * seen + 0.59) + 0.14), 0.0, 1.0);
  vec3 stored = mix(1.055 * pow(seen, vec3(1.0 / 2.4)) - 0.055, seen * 12.92, step(seen, vec3(0.0031308)));
  gl_FragColor = vec4(stored + speck(gl_FragCoord.xy) / 255.0, 1.0);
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
export interface Picture {
  wide: number;
  high: number;
  corners: number;
}

/** Takes a picture as the film does: all the light first, then the glow round what is bright, then the curve. */
export class Lens {
  readonly #light = new WebGLRenderTarget(1, 1, { type: HalfFloatType, samples: 4 });
  readonly #small = [soft(), soft()] as const;
  readonly #uniforms = {
    light: { value: this.#light.texture },
    glow: { value: this.#small[0].texture },
    cell: { value: new Vector2() },
    way: { value: new Vector2() },
    reach: { value: 1 },
    corners: { value: 0 },
  };
  readonly #passes = [BRIGHT, SPREAD, DEVELOP].map((code) => pass(code, this.#uniforms));

  /** Draws into the part of the canvas that the renderer is set to. */
  take(renderer: WebGLRenderer, graph: Scene, camera: PerspectiveCamera, how: Picture): void {
    const [bright, spread, develop] = this.#passes;
    const { light, cell, way, reach, corners } = this.#uniforms;
    const [one, other] = this.#small;
    const [w, h] = [GLOW, Math.max(1, Math.round((GLOW * how.high) / how.wide))];
    this.#light.setSize(Math.max(1, Math.round(how.wide)), Math.max(1, Math.round(how.high)));
    for (const small of this.#small) small.setSize(w, h);
    corners.value = how.corners;
    renderer.setRenderTarget(this.#light);
    renderer.render(graph, camera);

    light.value = this.#light.texture;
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
    light.value = this.#light.texture;
    renderer.setRenderTarget(null);
    develop?.render(renderer);
  }

  end(): void {
    for (const target of [this.#light, ...this.#small]) target.dispose();
    for (const one of this.#passes) {
      (one.material as ShaderMaterial).dispose();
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
