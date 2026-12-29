import {
  BoxGeometry,
  BufferGeometry,
  Color,
  ConeGeometry,
  CylinderGeometry,
  Float32BufferAttribute,
  LatheGeometry,
  SphereGeometry,
  Vector2,
} from "three";

import { paintOf } from "./paint.ts";
import type { Performer, Prop, Triple } from "./scene.ts";

/** The colour that a thing is drawn in. */
export const usual = (material?: string, colour?: string): Color => {
  return new Color(paintOf(material, colour));
};

/**
 * A round limb with a ball at each end, along the third axis, from 0 to its length. One that melts needs more `rows` of
 * corners between the two balls.
 */
export const limb = (long: number, from: number, to: number, rows = 1): BufferGeometry => {
  const points: Vector2[] = [];
  const steps = 6;
  for (let step = 0; step <= steps; step += 1) {
    const turn = (step / steps - 1) * (Math.PI / 2);
    points.push(new Vector2(Math.cos(turn) * from, Math.sin(turn) * from));
  }
  for (let row = 1; row < rows; row += 1) {
    const share = row / rows;
    points.push(new Vector2(from + (to - from) * share, long * share));
  }
  for (let step = 0; step <= steps; step += 1) {
    const turn = (step / steps) * (Math.PI / 2);
    points.push(new Vector2(Math.cos(turn) * to, long + Math.sin(turn) * to));
  }
  return new LatheGeometry(points, rows > 1 ? 40 : 20).rotateX(Math.PI / 2);
};

/** Half a ball that is open at the bottom: hair, a hood or a helmet. */
export const cap = (big: number): BufferGeometry =>
  new SphereGeometry(big, 24, 14, 0, Math.PI * 2, 0, Math.PI / 2 + 0.15).rotateX(Math.PI / 2);

const surface = (places: number[], normals?: number[], index?: number[]): BufferGeometry => {
  const shape = new BufferGeometry();
  shape.setAttribute("position", new Float32BufferAttribute(places, 3));
  if (index) shape.setIndex(index);
  if (normals) shape.setAttribute("normal", new Float32BufferAttribute(normals, 3));
  else shape.computeVertexNormals();
  return shape;
};

const roof = (): BufferGeometry => {
  const [a, b, c, d] = [
    [-0.5, -0.5, -0.5],
    [0.5, -0.5, -0.5],
    [0.5, 0.5, -0.5],
    [-0.5, 0.5, -0.5],
  ] as const;
  const [e, f] = [
    [-0.5, 0, 0.5],
    [0.5, 0, 0.5],
  ] as const;
  return surface([a, b, f, a, f, e, c, d, e, c, e, f, d, a, e, b, c, f, a, d, c, a, c, b].flat());
};

/** A tube that lies flat and goes round, as thick as it is high. */
export const ring = ([wide, deep, high]: Triple): BufferGeometry => {
  const [round, about] = [48, 16];
  const thick = high / 2;
  const [half, far] = [Math.max(0, wide / 2 - thick), Math.max(0, deep / 2 - thick)];
  const [places, normals, index]: [number[], number[], number[]] = [[], [], []];
  for (let along = 0; along <= round; along += 1) {
    const turn = (along / round) * Math.PI * 2;
    const [x, y] = [Math.cos(turn), Math.sin(turn)];
    for (let step = 0; step <= about; step += 1) {
      const lean = (step / about) * Math.PI * 2;
      const [out, up] = [Math.cos(lean), Math.sin(lean)];
      places.push(x * (half + out * thick), y * (far + out * thick), up * thick);
      normals.push(x * out, y * out, up);
      if (along === round || step === about) continue;
      const at = along * (about + 1) + step;
      index.push(at, at + about + 1, at + 1, at + 1, at + about + 1, at + about + 2);
    }
  }
  return surface(places, normals, index);
};

/** A prop round its middle, one metre in each way. The stage gives it its size. */
export const form = (shape: Prop["shape"]): BufferGeometry => {
  switch (shape) {
    case "cylinder":
      return new CylinderGeometry(0.5, 0.5, 1, 32).rotateX(Math.PI / 2);
    case "cone":
      return new ConeGeometry(0.5, 1, 32).rotateX(Math.PI / 2);
    case "ball":
      return new SphereGeometry(0.5, 32, 20);
    case "roof":
      return roof();
    // A ring has a form of its own, because its width is not a share of its size.
    case "ring":
    case "block":
    case undefined:
      return new BoxGeometry(1, 1, 1);
    default:
      throw new Error("Unknown prop shape");
  }
};

const SKIN = "#c29274";

/** What a part of the body wears. */
export const cloth = (person: Performer, part: string, top: string): string => {
  const wears = person.wears ?? {};
  const hat = wears.head === "hood" ? (wears.top ?? top) : wears.head === "helmet" ? paintOf("metal") : undefined;
  switch (part) {
    case "trunk":
    case "shoulder":
    case "upperArm":
    case "forearm":
    case "top":
      return wears.top ?? top;
    case "thigh":
    case "shin":
    case "legs":
      return wears.legs ?? "#3d3835";
    case "cap":
    case "hair":
      return wears.hair ?? hat ?? "#3a2a20";
    case "eyes":
      return "#14100e";
    case "shoes":
    case "foot":
      return "#2a221c";
    default:
      return wears.skin ?? SKIN;
  }
};
