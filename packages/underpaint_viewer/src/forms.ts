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

import type { Performer, Prop } from "./desk.ts";

/** The usual colour of each material, as in the grey film. */
const USUAL: Record<string, string> = {
  plaster: "#b8aa94",
  stone: "#8a857c",
  brick: "#8d5a45",
  wood: "#7a5a3c",
  cobbles: "#77736c",
  earth: "#6f5b45",
  grass: "#5e7240",
  snow: "#e4e8ec",
  sand: "#c2a878",
  water: "#3f5c6b",
  leaves: "#4c6236",
  tiles: "#7c4a3a",
  metal: "#8c8f94",
  cloth: "#8a7a66",
};

export const usual = (material = "plaster", colour?: string): Color => new Color(colour ?? USUAL[material] ?? "#999");

/** A round limb with a ball at each end, along the third axis, from 0 to its length. */
export const limb = (long: number, from: number, to: number): BufferGeometry => {
  const points: Vector2[] = [];
  const steps = 6;
  for (let step = 0; step <= steps; step += 1) {
    const turn = (step / steps - 1) * (Math.PI / 2);
    points.push(new Vector2(Math.cos(turn) * from, Math.sin(turn) * from));
  }
  for (let step = 0; step <= steps; step += 1) {
    const turn = (step / steps) * (Math.PI / 2);
    points.push(new Vector2(Math.cos(turn) * to, long + Math.sin(turn) * to));
  }
  return new LatheGeometry(points, 20).rotateX(Math.PI / 2);
};

const roof = ([wide, deep, high]: Prop["size"]): BufferGeometry => {
  const [x, y, z] = [wide / 2, deep / 2, high / 2];
  const [a, b, c, d] = [
    [-x, -y, -z],
    [x, -y, -z],
    [x, y, -z],
    [-x, y, -z],
  ] as const;
  const [e, f] = [
    [-x, 0, z],
    [x, 0, z],
  ] as const;
  const faces = [a, b, f, a, f, e, c, d, e, c, e, f, d, a, e, b, c, f, a, d, c, a, c, b];
  const shape = new BufferGeometry();
  shape.setAttribute("position", new Float32BufferAttribute(faces.flat(), 3));
  shape.computeVertexNormals();
  return shape;
};

/** A prop round its middle: its width along x, its depth along y and its height along z. */
export const form = (prop: Prop): BufferGeometry => {
  const [wide, deep, high] = prop.size;
  switch (prop.shape) {
    case "cylinder":
      return new CylinderGeometry(0.5, 0.5, high, 32).rotateX(Math.PI / 2).scale(wide, deep, 1);
    case "cone":
      return new ConeGeometry(0.5, high, 32).rotateX(Math.PI / 2).scale(wide, deep, 1);
    case "ball":
      return new SphereGeometry(0.5, 32, 20).scale(wide, deep, high);
    case "roof":
      return roof(prop.size);
    default:
      return new BoxGeometry(wide, deep, high);
  }
};

const SKIN = "#c29274";

/** What a part of the body wears. */
export const cloth = (person: Performer, part: string, top: string): string => {
  const wears = person.wears ?? {};
  switch (part) {
    case "trunk":
    case "shoulder":
    case "upperArm":
    case "forearm":
      return wears.top ?? top;
    case "thigh":
    case "shin":
      return wears.legs ?? "#3d3835";
    case "foot":
      return "#2a221c";
    default:
      return wears.skin ?? SKIN;
  }
};
