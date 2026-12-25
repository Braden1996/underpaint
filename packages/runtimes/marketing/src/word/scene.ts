import {
  BufferAttribute,
  BufferGeometry,
  GLSL3,
  HalfFloatType,
  type IUniform,
  LinearFilter,
  LinearMipmapLinearFilter,
  Mesh,
  OrthographicCamera,
  PerspectiveCamera,
  PlaneGeometry,
  RawShaderMaterial,
  RepeatWrapping,
  Scene,
  Texture,
  Vector2,
  WebGLRenderer,
  WebGLRenderTarget,
} from "three";

import wave from "../assets/line/wave.png?url";
import ao from "../assets/word3d/clay-ao.webp?url";
import tone from "../assets/word3d/clay-colour.webp?url";
import marks from "../assets/word3d/clay-normal.webp?url";
import rough from "../assets/word3d/clay-rough.webp?url";
import waveOne from "../assets/word3d/glass-wave-1.webp?url";
import waveTwo from "../assets/word3d/glass-wave-2.webp?url";
import flowOne from "../assets/word3d/paint-flow-1.webp?url";
import flowTwo from "../assets/word3d/paint-flow-2.webp?url";
import streaks from "../assets/word3d/paint-streak.webp?url";
import shape from "../assets/word3d/shape.webp?url";
import model from "../assets/word3d/word.bin?url";
import { loadPicture } from "../lib/pane.ts";
import { mix } from "../lib/share.ts";
import { hang, ON_CLAY, ON_GLASS } from "./lights.ts";
import { CLAY, FILM, GLASS, PLACE } from "./shaders.ts";
import { type Solid, unpack } from "./unpack.ts";

/** What the camera must hold: the word with a little room beside it. */
const WIDE = 4.42;
const FAR = 9.37;

/** How one frame of it looks. */
export interface Frame {
  readonly time: number;
  /** From 0, where the camera comes from below, to 1, where the word faces us. */
  readonly risen: number;
  readonly front: number;
  readonly lit: number;
  /** How much of the word is glass. */
  readonly turned: number;
  readonly here: number;
  /** Where the pointer is, from -1 to 1 across and up. */
  readonly look: readonly [number, number];
}

async function pictureOf(address: string): Promise<Texture> {
  const texture = new Texture(await loadPicture(address));
  texture.wrapS = RepeatWrapping;
  texture.wrapT = RepeatWrapping;
  texture.minFilter = LinearMipmapLinearFilter;
  texture.anisotropy = 4;
  texture.needsUpdate = true;
  return texture;
}

async function solids(): Promise<readonly Solid[]> {
  const answer = await fetch(model);
  if (answer.body === null) {
    throw new Error("The model of the word is empty");
  }
  const plain = new Response(answer.body.pipeThrough(new DecompressionStream("gzip")));
  return unpack(new Uint8Array(await plain.arrayBuffer()));
}

function meshOf({ places, normals, corners }: Solid): BufferGeometry {
  const mesh = new BufferGeometry();
  mesh.setAttribute("position", new BufferAttribute(places, 3));
  mesh.setAttribute("normal", new BufferAttribute(normals, 3));
  mesh.setIndex(new BufferAttribute(corners, 1));
  return mesh;
}

type Uniforms = Record<string, IUniform<unknown>>;

/** The letters and their table in one material. */
function setOf(letters: BufferGeometry, look: string, uniforms: Uniforms): Scene {
  const scene = new Scene();
  const paint = (isTable: number): RawShaderMaterial =>
    new RawShaderMaterial({
      glslVersion: GLSL3,
      vertexShader: PLACE,
      fragmentShader: look,
      uniforms: Object.assign({ isTable: { value: isTable } }, uniforms),
    });
  const word = new Mesh(letters, paint(0));
  const table = new Mesh(new PlaneGeometry(7, 4), paint(1));
  table.renderOrder = 1;
  scene.add(word, table);
  return scene;
}

/** The word as a real thing, in clay and in glass. */
export class Word {
  readonly #renderer: WebGLRenderer;
  readonly #clay: Scene;
  readonly #glass: Scene;
  readonly #film = new Scene();
  readonly #flat = new OrthographicCamera(-1, 1, 1, -1, 0, 1);
  readonly #camera = new PerspectiveCamera(26, 2, 1, 20);
  readonly #seen = [this.#target(), this.#target()] as const;
  readonly #time = { value: 0 };
  readonly #key = { value: new Vector2() };
  readonly #uniforms: Record<"front" | "here" | "high" | "lit" | "past_", IUniform<number>> = {
    front: { value: 0 },
    here: { value: 0 },
    high: { value: 0.5 },
    lit: { value: 0 },
    past_: { value: 0 },
  };

  private constructor(renderer: WebGLRenderer, [clay, glass]: readonly BufferGeometry[], maps: readonly Texture[]) {
    if (clay === undefined || glass === undefined) {
      throw new Error("The model of the word lacks a mesh");
    }
    this.#renderer = renderer;
    const map = (index: number): IUniform<unknown> => ({ value: maps[index] });
    const both: Uniforms = { shape: map(0), time: this.#time, key: this.#key };
    this.#clay = setOf(
      clay,
      CLAY,
      Object.assign({ marks: map(1), tone: map(2), rough: map(3), sky: map(4) }, both, hang(ON_CLAY)),
    );
    const paint: Uniforms = { flowOne: map(5), flowTwo: map(6), streaks: map(7), waveOne: map(8), waveTwo: map(9) };
    this.#glass = setOf(glass, GLASS, Object.assign(paint, both, hang(ON_GLASS)));
    const [first, second] = this.#seen;
    const film = new RawShaderMaterial({
      glslVersion: GLSL3,
      vertexShader:
        "in vec3 position;out vec2 at;void main(){at=vec2(position.x,-position.y)*.5+.5;gl_Position=vec4(position.xy,0.,1.);}",
      fragmentShader: FILM,
      uniforms: Object.assign(
        { clay: { value: first.texture }, glass: { value: second.texture }, wave: map(10), time: this.#time },
        this.#uniforms,
      ),
      depthTest: false,
    });
    this.#film.add(new Mesh(new PlaneGeometry(2, 2), film));
  }

  /** Nothing where the browser can't draw it. */
  static async open(canvas: HTMLCanvasElement): Promise<Word> {
    const renderer = new WebGLRenderer({ canvas, alpha: true, powerPreference: "high-performance" });
    const [meshes, ...maps] = await Promise.all([
      solids(),
      ...[shape, marks, tone, rough, ao, flowOne, flowTwo, streaks, waveOne, waveTwo, wave].map(pictureOf),
    ]);
    const word = new Word(renderer, meshes.map(meshOf), maps);
    // The programs are ready before anybody sees the first frame.
    await renderer.compileAsync(word.#clay, word.#camera);
    await renderer.compileAsync(word.#glass, word.#camera);
    return word;
  }

  #target(): WebGLRenderTarget {
    return new WebGLRenderTarget(4, 4, {
      type: HalfFloatType,
      samples: 4,
      magFilter: LinearFilter,
      minFilter: LinearMipmapLinearFilter,
      generateMipmaps: true,
    });
  }

  resize(width: number, height: number): void {
    this.#renderer.setSize(width, height, false);
    for (const target of this.#seen) {
      target.setSize(width, height);
    }
    this.#uniforms.high.value = height / width;
    this.#camera.aspect = width / height;
    this.#camera.fov = (Math.atan((WIDE / 2 / (FAR - 0.15)) * (height / width)) * 360) / Math.PI;
    this.#camera.updateProjectionMatrix();
  }

  draw({ time, risen, front, lit, turned, here, look: [x, y] }: Frame): void {
    const sway = [0.16 * Math.sin(time * 0.31), 0.1 * Math.sin(time * 0.23 + 1)] as const;
    this.#camera.position.set(
      mix(-0.7, 0, risen) + x * 0.7 + sway[0],
      mix(-4.4, -0.35, risen) + y * 0.4 + sway[1],
      mix(8.1, FAR, risen),
    );
    this.#camera.lookAt(0, mix(-0.12, -0.02, risen), 0.1);
    this.#time.value = time;
    this.#key.value.set(x * 0.9 + 0.35 * Math.sin(time * 0.4), y * 0.25);
    const [clay, glass] = this.#seen;
    if (turned < 1) {
      this.#renderer.setRenderTarget(clay);
      this.#renderer.render(this.#clay, this.#camera);
    }
    if (turned > 0) {
      this.#renderer.setRenderTarget(glass);
      this.#renderer.render(this.#glass, this.#camera);
    }
    Object.assign(this.#uniforms.front, { value: front });
    this.#uniforms.lit.value = lit;
    this.#uniforms.here.value = here;
    this.#uniforms.past_.value = turned;
    this.#renderer.setRenderTarget(null);
    this.#renderer.render(this.#film, this.#flat);
  }
}
