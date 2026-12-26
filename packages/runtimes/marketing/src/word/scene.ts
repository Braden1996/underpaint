import {
  BoxGeometry,
  BufferAttribute,
  BufferGeometry,
  GLSL3,
  HalfFloatType,
  InstancedBufferGeometry,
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
  Vector4,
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
import pieces from "../assets/word3d/pieces.webp?url";
import shape from "../assets/word3d/shape.webp?url";
import model from "../assets/word3d/word.bin?url";
import { inTurn } from "../lib/rest.ts";
import { clamp, mix } from "../lib/share.ts";
import { hang, ON_CLAY, ON_GLASS } from "./lights.ts";
import { LUMP, LUMP_PLACE, LUMP_TABLE } from "./lumps.ts";
import { MADE, noLumps, PIECES, throwLumps } from "./pieces.ts";
import { CLAY, FILM, GLASS, PLACE } from "./shaders.ts";
import { type Solid, unpack } from "./unpack.ts";

/** What the camera must hold: the word with a little room beside it. */
const WIDE = 4.42;
const FAR = 9.37;
/** How far on either side of the line of light, as a share of the width, the clay and the glass can still be seen or shine. */
const BEFORE = 0.4;
const BEHIND = 0.25;

/** How one frame of it looks. */
export interface Frame {
  readonly time: number;
  /** Seconds since the first lump of clay was thrown. */
  readonly made: number;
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
  const answer = await fetch(address);
  // The browser unpacks a bitmap beside the page. An image it would unpack while the page waits.
  const texture = new Texture(
    await createImageBitmap(await answer.blob(), {
      imageOrientation: "flipY",
      premultiplyAlpha: "none",
      colorSpaceConversion: "none",
    }),
  );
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

/** The lumps that the letters are made of, and the table that they land on. */
function lumpsOn(uniforms: Uniforms): Scene {
  const box = new BoxGeometry();
  const boxes = new InstancedBufferGeometry();
  boxes.setAttribute("position", box.getAttribute("position"));
  boxes.setIndex(box.getIndex());
  boxes.instanceCount = PIECES.length;
  const lumps = new Mesh(
    boxes,
    new RawShaderMaterial({
      glslVersion: GLSL3,
      vertexShader: LUMP_PLACE,
      fragmentShader: LUMP,
      uniforms: Object.assign({ isTable: { value: 0 } }, uniforms),
      alphaToCoverage: true,
    }),
  );
  // The program puts the boxes where they are, so nobody else knows where that is.
  lumps.frustumCulled = false;
  const table = new Mesh(
    new PlaneGeometry(7, 4),
    new RawShaderMaterial({
      glslVersion: GLSL3,
      vertexShader: PLACE,
      fragmentShader: LUMP_TABLE,
      uniforms: Object.assign({ isTable: { value: 1 } }, uniforms),
    }),
  );
  table.renderOrder = 1;
  const scene = new Scene();
  scene.add(lumps, table);
  return scene;
}

/** The word as a real thing, in clay and in glass. */
export class Word {
  readonly #renderer: WebGLRenderer;
  readonly #lumps: Scene;
  readonly #clay: Scene;
  readonly #glass: Scene;
  readonly #film = new Scene();
  readonly #flat = new OrthographicCamera(-1, 1, 1, -1, 0, 1);
  readonly #camera = new PerspectiveCamera(26, 2, 1, 20);
  readonly #seen = [this.#target(), this.#target()] as const;
  readonly #time = { value: 0 };
  /** How wide a dot of the screen is at a distance of 1. */
  readonly #fine = { value: 0.001 };
  readonly #thrown = noLumps();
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
    const skin: Uniforms = Object.assign(
      { marks: map(1), tone: map(2), rough: map(3), sky: map(4) },
      both,
      hang(ON_CLAY),
    );
    this.#clay = setOf(clay, CLAY, skin);
    const letters = PIECES.map(([x, y, , wide, high]) => new Vector4(x, y, wide, high));
    const { balls, forms } = this.#thrown;
    this.#lumps = lumpsOn(
      Object.assign(
        {
          pieces: map(11),
          fine: this.#fine,
          letters: { value: letters },
          balls: { value: balls },
          forms: { value: forms },
        },
        skin,
      ),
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
      ...[shape, marks, tone, rough, ao, flowOne, flowTwo, streaks, waveOne, waveTwo, wave, pieces].map(pictureOf),
    ]);
    const word = new Word(renderer, meshes.map(meshOf), maps);
    await word.#warm(maps);
    return word;
  }

  /**
   * Does everything that the first use of a thing costs, one after the other and between two frames of the page: programs,
   * pictures and meshes. The targets are still tiny here, so what is drawn costs nothing.
   */
  async #warm(maps: readonly Texture[]): Promise<void> {
    const [renderer, [clay, glass]] = [this.#renderer, this.#seen];
    await renderer.compileAsync(this.#lumps, this.#camera);
    await renderer.compileAsync(this.#clay, this.#camera);
    await renderer.compileAsync(this.#glass, this.#camera);
    await renderer.compileAsync(this.#film, this.#flat);
    await inTurn([
      ...maps.map((map) => () => {
        renderer.initTexture(map);
      }),
      () => {
        this.#look(this.#lumps, clay, 0, 1);
      },
      () => {
        this.#look(this.#clay, clay, 0, 1);
      },
      () => {
        this.#look(this.#glass, glass, 0, 1);
      },
      () => {
        renderer.setRenderTarget(null);
        renderer.render(this.#film, this.#flat);
      },
    ]);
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
    this.#fine.value = WIDE / (FAR - 0.15) / width;
  }

  /** Draws one of the two, from one share of the width to another. The rest of its picture stays empty. */
  #look(scene: Scene, target: WebGLRenderTarget, from: number, to: number): void {
    const renderer = this.#renderer;
    const left = Math.floor(clamp(from) * target.width);
    target.scissorTest = false;
    renderer.setRenderTarget(target);
    renderer.clear();
    target.scissor.set(left, 0, Math.ceil(clamp(to) * target.width) - left, target.height);
    target.scissorTest = true;
    renderer.setRenderTarget(target);
    renderer.autoClear = false;
    renderer.render(scene, this.#camera);
    renderer.autoClear = true;
  }

  draw({ time, made, risen, front, lit, turned, here, look: [x, y] }: Frame): void {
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
      throwLumps(this.#thrown, made);
      this.#look(made < MADE ? this.#lumps : this.#clay, clay, turned > 0 ? front - BEFORE : 0, 1);
    }
    if (turned > 0) {
      this.#look(this.#glass, glass, 0, turned < 1 ? front + BEHIND : 1);
    }
    Object.assign(this.#uniforms.front, { value: front });
    this.#uniforms.lit.value = lit;
    this.#uniforms.here.value = here;
    this.#uniforms.past_.value = turned;
    this.#renderer.setRenderTarget(null);
    this.#renderer.render(this.#film, this.#flat);
  }
}
