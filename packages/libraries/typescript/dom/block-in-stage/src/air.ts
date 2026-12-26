import {
  BackSide,
  Color,
  DirectionalLight,
  HemisphereLight,
  Mesh,
  type PerspectiveCamera,
  type Scene,
  ShaderMaterial,
  SphereGeometry,
  Vector3,
} from "three";

import type { Air, Triple } from "./scene.ts";
import { AIR, type Around, FULL } from "./around.ts";

const linear = (light: Triple): Color => new Color().setRGB(...light);

const VERTEX = `
varying vec3 way;
void main() {
  way = position;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}`;

/** The sky ends where the film says that it does, so lamps make as much of its air bright. */
const FRAGMENT = `
varying vec3 way;
${AIR}
void main() {
  vec3 to = normalize(way);
  gl_FragColor = vec4(squeeze(skyOf(to) + glowOf(to, 60.0)), 1.0);
}`;

/** The sky and the sun of a scene. */
export class Weather {
  readonly #sky: Mesh<SphereGeometry, ShaderMaterial>;
  readonly #sun: DirectionalLight;
  readonly #way: Vector3;

  constructor(scene: Scene, air: Air, around: Around) {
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
        uniforms: around.uniforms(),
      }),
    );
    this.#sky.renderOrder = -1;
    scene.add(all, this.#sun, this.#sun.target, this.#sky);
  }

  /** Whether there is a sky. The light stays. */
  set shown(shown: boolean) {
    this.#sky.visible = shown;
  }

  /** What the sky is painted with. */
  get coat(): ShaderMaterial {
    return this.#sky.material;
  }

  /** The sky goes with whoever looks, and the sun throws its shadows where they look. */
  follow(camera: PerspectiveCamera, middle: Vector3): void {
    this.#sky.position.setFromMatrixPosition(camera.matrixWorld);
    this.#sun.target.position.copy(middle).setZ(0);
    this.#sun.position.copy(this.#sun.target.position).addScaledVector(this.#way, 80);
  }
}
