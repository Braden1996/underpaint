import {
  Color,
  Fog,
  HemisphereLight,
  InstancedMesh,
  Matrix4,
  PCFShadowMap,
  PerspectiveCamera,
  Quaternion,
  Scene,
  Vector3,
  WebGLRenderer,
} from "three";

import { isStill } from "../lib/films.ts";
import { rest } from "../lib/rest.ts";
import { clamp, mix } from "../lib/share.ts";
import { cloth, floorOf, solid } from "./forms.ts";
import { BLUE, keyLight, RED, tube } from "./lights.ts";
import { dice, type Extra, gather, stroll } from "./people.ts";
import { WetFloor } from "./wet-floor.ts";

const UP = new Vector3(0, 0, 1);
const ACROSS = new Vector3(1, 0, 0);
const ALONG = new Vector3(0, 1, 0);
const GROUND = "#0b0c0e";

/** Who stands nearest to a place when the crowd gathers. */
const nearest = (extras: readonly Extra[], x: number, y: number): Extra | undefined =>
  extras.toSorted((a, b) => Math.hypot(a.x - x, a.y - y) - Math.hypot(b.x - x, b.y - y))[0];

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
      const { x, y, tall, across, along } = one;
      const speed = Math.hypot(across, along);
      // Somebody who walks looks where they go. Everybody else looks at the pointer.
      const goes = Math.min(1, speed / 0.3);
      const [toX, toY] = [look[0] - x, -(y + 4.2)];
      const way = Math.atan2(mix(toX / 5, across / (speed + 0.01), goes), -mix(toY / 5, along / (speed + 0.01), goes));
      const share = Math.min(1, passed * (0.8 + one.pace * 3));
      one.yaw += Math.atan2(Math.sin(way - one.yaw), Math.cos(way - one.yaw)) * share;
      one.pitch += (clamp((look[1] - 1.5 * tall) / 6, -0.4, 0.45) * (1 - goes) - one.pitch) * share;
      size.setScalar(tall);
      // A solid has no legs, so it rocks a little from side to side with each step, and leans into its walk.
      const rocks =
        Math.sin(time * (4 + one.pace * 5) + one.phase) * 0.045 * goes + Math.sin(time * 0.9 + one.phase) * 0.01;
      turn.setFromAxisAngle(ACROSS, -along * 0.1).multiply(tip.setFromAxisAngle(ALONG, across * 0.1 + rocks));
      const at = (high: number): Vector3 => new Vector3(0, 0, high * tall).applyQuaternion(lean).add(foot);
      const foot = new Vector3(x, y, 0);
      const lean = turn.clone();
      put(0, index, at(0.14));
      put(1, index, at(1.5));
      turn.setFromAxisAngle(UP, one.yaw).multiply(tip.setFromAxisAngle(ACROSS, -one.pitch));
      const head = at(1.665);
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

/** A stage full of stand-ins, who stroll about. Whoever stands still looks at the pointer. They only move while `isShown`. */
export async function openCrowd(canvas: HTMLCanvasElement, box: HTMLElement, isShown: () => boolean): Promise<void> {
  const renderer = new WebGLRenderer({ canvas, alpha: true, antialias: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 1.5));
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;
  const scene = new Scene();
  scene.fog = new Fog(GROUND, 9, 20);
  const camera = new PerspectiveCamera(30, 1, 0.1, 60);
  camera.up.set(0, 0, 1);
  const floor = floorOf("#2c2c2f");
  const water = new WetFloor(0.6);
  scene.add(
    floor,
    water.mesh,
    new HemisphereLight(new Color("#cfd6e6"), new Color("#1b1b1e"), 0.8),
    keyLight([-5, -8, 8], 1.7, 13),
    tube({ place: [-5.6, 3.4], tall: 2.6, colour: BLUE, power: 80 }),
    tube({ place: [5.6, 3.2], tall: 2.6, colour: RED, power: 70 }),
  );
  const roll = dice(41);
  const extras = gather(roll);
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
  await water.compile(renderer, scene, camera);
  await renderer.compileAsync(scene, camera);
  await rest();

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
    if (!still) {
      stroll(extras, passed, roll);
    }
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
    camera.lookAt(0, 1.5, isNarrow ? 1.5 : 1.55);
    camera.updateProjectionMatrix();
    camera.updateMatrixWorld();
    draw(performance.now());
  };
  new ResizeObserver(resize).observe(box);

  let next = 0;
  const run = (now: number): void => {
    if (isShown()) {
      draw(now);
    }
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
