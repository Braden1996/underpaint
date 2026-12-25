import {
  LatheGeometry,
  type Material,
  Mesh,
  MeshPhysicalMaterial,
  MeshStandardMaterial,
  PlaneGeometry,
  Vector2,
} from "three";

/** Steps in each round end of a solid. */
const ROUND = 14;

/** A solid with round ends that stands on the ground and is `long` metres high. */
export function solid(long: number, below: number, above: number, sides = 48): LatheGeometry {
  const outline: Vector2[] = [];
  for (let step = 0; step <= ROUND; step += 1) {
    const turn = ((step / ROUND - 1) * Math.PI) / 2;
    outline.push(new Vector2(Math.max(1e-4, Math.cos(turn) * below), Math.sin(turn) * below));
  }
  for (let step = 0; step <= ROUND; step += 1) {
    const turn = ((step / ROUND) * Math.PI) / 2;
    outline.push(new Vector2(Math.max(1e-4, Math.cos(turn) * above), long + Math.sin(turn) * above));
  }
  return new LatheGeometry(outline, sides).rotateX(Math.PI / 2);
}

/** What anybody in one colour is made of. */
export const cloth = (colour: string, own = 0): Material =>
  new MeshPhysicalMaterial({
    color: colour,
    roughness: 0.42,
    clearcoat: 0.35,
    clearcoatRoughness: 0.4,
    emissive: colour,
    emissiveIntensity: own,
  });

/** A floor that is gone before its far edge, so that what stands behind it is not cut. */
export function floorOf(colour: string): Mesh {
  const material = new MeshStandardMaterial({ color: colour, roughness: 0.92, transparent: true });
  material.onBeforeCompile = (shader) => {
    shader.fragmentShader = shader.fragmentShader.replace(
      "#include <dithering_fragment>",
      "gl_FragColor.a*=smoothstep(15.,8.5,vViewPosition.z);",
    );
  };
  const floor = new Mesh(new PlaneGeometry(60, 60), material);
  floor.receiveShadow = true;
  floor.renderOrder = -1;
  return floor;
}
