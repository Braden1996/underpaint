import {
  BackSide,
  Color,
  DirectionalLight,
  FogExp2,
  HemisphereLight,
  Mesh,
  type PerspectiveCamera,
  type Scene,
  ShaderChunk,
  ShaderMaterial,
  SphereGeometry,
  Vector3,
} from "three";

import type { Air, Triple } from "./desk.ts";

/** The film counts light that falls straight on a surface as one. Here it is spread over half a ball. */
export const FULL: number = Math.PI;

const linear = (light: Triple): Color => new Color().setRGB(...light);

type Chunk = "tonemapping_pars_fragment" | "opaque_fragment" | "emissivemap_fragment" | "fog_fragment";

/** What the film does with light and three does in another way: where, before which line, or in place of it. */
const FILM: { chunk: Chunk; line: string; to: string }[] = [
  {
    chunk: "tonemapping_pars_fragment",
    line: "vec3 CustomToneMapping( vec3 color ) { return color; }",
    to: `vec3 CustomToneMapping( vec3 color ) {
      vec3 light = color * toneMappingExposure;
      return saturate( ( light * ( 2.51 * light + 0.03 ) ) / ( light * ( 2.43 * light + 0.59 ) + 0.14 ) );
    }`,
  },
  // Each metre of air hides the same share of what is behind it, and it does so before the light is developed.
  {
    chunk: "opaque_fragment",
    line: "gl_FragColor = vec4( outgoingLight, diffuseColor.a );",
    to: `gl_FragColor = vec4( outgoingLight, diffuseColor.a );
    #ifdef USE_FOG
      gl_FragColor.rgb = mix( fogColor, gl_FragColor.rgb, exp( - fogDensity * vFogDepth ) );
    #endif`,
  },
  { chunk: "fog_fragment", line: "gl_FragColor.rgb = mix( gl_FragColor.rgb, fogColor, fogFactor );", to: "" },
  // A lit glass is brightest where it is looked straight into.
  {
    chunk: "emissivemap_fragment",
    line: "#ifdef USE_EMISSIVEMAP",
    to: `totalEmissiveRadiance *= 0.35 + 0.65 * abs( dot( normal, normalize( vViewPosition ) ) );
    #ifdef USE_EMISSIVEMAP`,
  },
];

/** Makes three develop light as the film does. The first stage of a page calls it, before it draws anything. */
export const developAsFilm = (): void => {
  for (const { chunk, line, to } of FILM) {
    const code = ShaderChunk[chunk];
    if (to !== "" && code.includes(to)) return;
    if (!code.includes(line)) throw new Error(`three draws ${chunk} in another way now`);
    ShaderChunk[chunk] = code.replace(line, () => to);
  }
};

const VERTEX = `
varying vec3 way;
void main() {
  way = position;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}`;

/** The same sky as in the film: `sky` in the crate that draws it. */
const FRAGMENT = `
uniform vec3 top, low, sun, beam;
uniform float haze;
varying vec3 way;
void main() {
  vec3 to = normalize(way);
  float up = clamp(to.z, 0.0, 1.0);
  float share = 1.0 - pow(1.0 - up, 3.0);
  float clear = 1.0 - min(haze * 9.0, 1.0);
  float near = pow(max(dot(to, sun), 0.0), 4.0);
  gl_FragColor = vec4(mix(low, top, share * clear) + beam * (0.1 * near + 0.5 * pow(near, 32.0) * clear), 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`;

/** The sky, the sun and the haze of a scene. */
export class Weather {
  readonly #sky: Mesh;
  readonly #sun: DirectionalLight;
  readonly #way: Vector3;

  constructor(scene: Scene, air: Air) {
    this.#way = new Vector3(...air.sun);
    const all = new HemisphereLight(linear(air.above), linear(air.below), FULL);
    all.position.set(0, 0, 1);
    this.#sun = new DirectionalLight(linear(air.beam), FULL);
    this.#sun.castShadow = Math.max(...air.beam) > 0;
    this.#sun.shadow.mapSize.set(4096, 4096);
    this.#sun.shadow.normalBias = 0.04;
    const reach = 26;
    const { camera } = this.#sun.shadow;
    [camera.left, camera.right, camera.bottom, camera.top] = [-reach, reach, -reach, reach];
    [camera.near, camera.far] = [1, 160];
    this.#sky = new Mesh(
      new SphereGeometry(150, 32, 24),
      new ShaderMaterial({
        vertexShader: VERTEX,
        fragmentShader: FRAGMENT,
        side: BackSide,
        depthWrite: false,
        uniforms: {
          top: { value: linear(air.top) },
          low: { value: linear(air.low) },
          beam: { value: linear(air.beam) },
          sun: { value: this.#way },
          haze: { value: air.haze },
        },
      }),
    );
    this.#sky.renderOrder = -1;
    // The page stores the colour of the haze as a file does, and the haze is mixed in as light.
    scene.fog = new FogExp2(linear(air.low).convertSRGBToLinear(), air.haze);
    scene.add(all, this.#sun, this.#sun.target, this.#sky);
  }

  /** Whether there is a sky. The light stays. */
  set shown(shown: boolean) {
    this.#sky.visible = shown;
  }

  /** The sky goes with whoever looks, and the sun throws its shadows where they look. */
  follow(camera: PerspectiveCamera, middle: Vector3): void {
    this.#sky.position.setFromMatrixPosition(camera.matrixWorld);
    this.#sun.target.position.copy(middle).setZ(0);
    this.#sun.position.copy(this.#sun.target.position).addScaledVector(this.#way, 80);
  }
}
