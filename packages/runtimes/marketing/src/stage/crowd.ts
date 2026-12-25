import {
  Color,
  Fog,
  HemisphereLight,
  InstancedMesh,
  Matrix4,
  MeshStandardMaterial,
  PCFShadowMap,
  PerspectiveCamera,
  Quaternion,
  Scene,
  Vector3,
  WebGLRenderer,
} from "three";

import { isStill } from "../lib/films.ts";
import { clamp } from "../lib/share.ts";
import { BLUE, keyLight, RED, tube } from "./lights.ts";
import { cloth, floorOf } from "./set.ts";
import { solid } from "./stand-in.ts";
import { WetFloor } from "./wet-floor.ts";

const UP = new Vector3(0, 0, 1);
const ACROSS = new Vector3(1, 0, 0);
const GROUND = "#0b0c0e";
const ROWS = 6;
const COLUMNS = 9;

interface Extra {
  readonly x: number;
  readonly y: number;
  readonly tall: number;
  /** How fast they notice. */
  readonly pace: number;
  readonly phase: number;
  yaw: number;
  pitch: number;
}

/** The same numbers every time, so that the crowd stands the same on every visit. */
function dice(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state * 16_807) % 2_147_483_647;
    return state / 2_147_483_647;
  };
}

function gather(): Extra[] {
  const roll = dice(41);
  const extras: Extra[] = [];
  for (let row = 0; row < ROWS; row += 1) {
    for (let column = -COLUMNS; column <= COLUMNS; column += 1) {
      extras.push({
        x: column * 0.98 + (row % 2) * 0.49 + (roll() - 0.5) * 0.34,
        y: row * 1.05 + (roll() - 0.5) * 0.36,
        tall: 0.93 + roll() * 0.16,
        pace: 0.6 + roll() * 3,
        phase: roll() * 6,
        yaw: roll() - 0.5,
        pitch: 0,
      });
    }
  }
  return extras;
}

const nearest = (extras: readonly Extra[], x: number, y: number): Extra | undefined =>
  extras.toSorted((a, b) => Math.hypot(a.x - x, a.y - y) - Math.hypot(b.x - x, b.y - y))[0];

/** A floor that is gone before its far edge, so that the letters behind it are not cut. */
function farAway(colour: string): MeshStandardMaterial {
  const material = new MeshStandardMaterial({ color: colour, roughness: 0.92, transparent: true });
  material.onBeforeCompile = (shader) => {
    shader.fragmentShader = shader.fragmentShader.replace(
      "#include <dithering_fragment>",
      "gl_FragColor.a*=smoothstep(15.,8.5,vViewPosition.z);",
    );
  };
  return material;
}

/** Everybody of one colour, with a mesh for each part of a body. */
class Group {
  readonly meshes: readonly InstancedMesh[];
  readonly #who: readonly Extra[];

  constructor(who: readonly Extra[], colour: string, own: number) {
    this.#who = who;
    const parts = [
      solid(1.32, 0.135, 0.17, 28),
      solid(0.13, 0.062, 0.062, 20),
      solid(0.115, 0.078, 0.098, 28),
      solid(0.055, 0.011, 0.017, 12),
    ];
    this.meshes = parts.map((part) => {
      const mesh = new InstancedMesh(part, cloth(colour, own), who.length);
      mesh.castShadow = true;
      mesh.receiveShadow = true;
      mesh.frustumCulled = false;
      return mesh;
    });
  }

  pose(time: number, passed: number, look: readonly [number, number]): void {
    const matrix = new Matrix4();
    const turn = new Quaternion();
    const tip = new Quaternion();
    const size = new Vector3();
    const put = (part: number, index: number, place: Vector3): void => {
      this.meshes[part]?.setMatrixAt(index, matrix.compose(place, turn, size));
    };
    for (const [index, one] of this.#who.entries()) {
      const { x, y, tall } = one;
      const share = Math.min(1, passed * one.pace);
      one.yaw += (Math.atan2(look[0] - x, y + 4.2) - one.yaw) * share;
      one.pitch += (clamp((look[1] - 1.5 * tall) / 6, -0.4, 0.45) - one.pitch) * share;
      size.setScalar(tall);
      turn.setFromAxisAngle(ACROSS, Math.sin(time * 0.9 + one.phase) * 0.012);
      put(0, index, new Vector3(x, y, 0.14 * tall));
      put(1, index, new Vector3(x, y, 1.5 * tall));
      turn.setFromAxisAngle(UP, one.yaw).multiply(tip.setFromAxisAngle(ACROSS, -one.pitch));
      const head = new Vector3(x, y, 1.665 * tall);
      put(2, index, head);
      const nose = new Vector3(0, -0.093, 0.085).applyQuaternion(turn).multiplyScalar(tall).add(head);
      turn.multiply(tip.setFromAxisAngle(ACROSS, -0.32));
      put(3, index, nose);
    }
    for (const mesh of this.meshes) {
      mesh.instanceMatrix.needsUpdate = true;
    }
  }
}

/** A house full of stand-ins, who all look at the pointer. */
export function openCrowd(canvas: HTMLCanvasElement, box: HTMLElement): void {
  const renderer = new WebGLRenderer({ canvas, alpha: true, antialias: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 1.5));
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;
  const scene = new Scene();
  scene.fog = new Fog(GROUND, 9, 20);
  const camera = new PerspectiveCamera(30, 1, 0.1, 60);
  camera.up.set(0, 0, 1);
  const floor = floorOf("#2c2c2f");
  floor.renderOrder = -1;
  floor.material = farAway("#2c2c2f");
  const water = new WetFloor(0.6);
  scene.add(
    floor,
    water.mesh,
    new HemisphereLight(new Color("#cfd6e6"), new Color("#1b1b1e"), 0.8),
    keyLight([-5, -8, 8], 1.7, 13),
    tube({ place: [-5.6, 3.4], tall: 2.6, colour: BLUE, power: 80 }),
    tube({ place: [5.6, 3.2], tall: 2.6, colour: RED, power: 70 }),
  );
  const extras = gather();
  const red = nearest(extras, 1.1, 1);
  const blue = nearest(extras, -1.3, 2);
  const groups = [
    new Group(
      extras.filter((one) => one !== red && one !== blue),
      "#a9a9a8",
      0,
    ),
    new Group(
      extras.filter((one) => one === red),
      "#ec3429",
      0.25,
    ),
    new Group(
      extras.filter((one) => one === blue),
      "#2c60ee",
      0.3,
    ),
  ];
  scene.add(...groups.flatMap(({ meshes }) => meshes));

  const still = isStill();
  const pointer = { x: 0.2, y: -0.1 };
  addEventListener("pointermove", ({ clientX, clientY }) => {
    const { left, top, width, height } = box.getBoundingClientRect();
    pointer.x = ((clientX - left) / width) * 2 - 1;
    pointer.y = clamp(((clientY - top) / height) * 2 - 1, -1, 1);
  });
  let last = 0;
  const draw = (now: number): void => {
    const passed = still ? 9 : Math.min(0.05, (now - last) / 1000);
    last = now;
    for (const group of groups) {
      group.pose(still ? 0 : now / 1000, passed, [pointer.x * 6.5, 1.5 - pointer.y * 2.6]);
    }
    water.reflect(renderer, scene, camera, [floor], still ? 0 : now / 1000);
    renderer.render(scene, camera);
  };
  const resize = (): void => {
    const { clientWidth: width, clientHeight: height } = box;
    const isNarrow = width < 700;
    renderer.setSize(width, height, false);
    water.resize(canvas.width, canvas.height);
    camera.aspect = width / height;
    camera.fov = isNarrow ? 44 : 30;
    camera.position.set(0, -9.5, 3.1);
    camera.lookAt(0, 1.5, isNarrow ? 0.9 : 1.05);
    camera.updateProjectionMatrix();
    camera.updateMatrixWorld();
    draw(performance.now());
  };
  new ResizeObserver(resize).observe(box);

  let next = 0;
  const run = (now: number): void => {
    draw(now);
    next = requestAnimationFrame(run);
  };
  new IntersectionObserver(([entry]) => {
    cancelAnimationFrame(next);
    if (entry?.isIntersecting === true && !still) {
      last = performance.now();
      next = requestAnimationFrame(run);
    }
  }).observe(box);
}
