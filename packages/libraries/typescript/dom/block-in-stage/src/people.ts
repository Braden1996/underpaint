import { BackSide, BufferGeometry, Float32BufferAttribute, Group, Mesh, Quaternion, type Scene, Vector3 } from "three";

import type { Performer } from "./scene.ts";
import { Blob } from "./blob.ts";
import type { Block } from "./melt.ts";
import type { Around } from "./around.ts";
import { cap, cloth, limb } from "./forms.ts";
import { Surface } from "./surface.ts";

const UP = new Vector3(0, 0, 1);
/** Numbers for each part of a body, and for each ring of a skirt. */
const [PART, HOOP] = [8, 5];
const ROUND = 48;
/** What a body has without its clothes and its face. */
const LIMBS: ReadonlySet<string> = new Set([
  "trunk",
  "neck",
  "head",
  "nose",
  "shoulder",
  "upperArm",
  "forearm",
  "hand",
  "thigh",
  "shin",
  "foot",
]);

const three = (values: number[], at: number): Vector3 => new Vector3(values[at], values[at + 1], values[at + 2]);

interface Part {
  mesh: Mesh<BufferGeometry, Surface>;
  /** Its length and its radius when it was made. */
  long: number;
  thick: number;
  /** Whether it is a part of the body, and not of the face or the clothes. */
  limb: boolean;
  color: string;
}

/** One person on the stage: body, face, hair and clothes. */
export class Body {
  readonly group: Group = new Group();
  /** The body as it is, and the solid that stands in for it in the guide film. */
  readonly #detailed: Group = new Group();
  readonly #blob: Blob;
  readonly #around: Around;
  readonly #parts: Part[];
  readonly #skirt: Mesh<BufferGeometry, Surface> | undefined;
  readonly #head: number;
  readonly #guide: string;
  #isPlain = false;
  #isBare = false;
  /** Where they stand, and the top of their head. */
  readonly place: Vector3 = new Vector3();
  readonly crown: Vector3 = new Vector3();

  constructor(
    person: Performer,
    names: string[],
    first: number[],
    skirt: number[],
    paint: { top: string; guide: string; around: Around },
  ) {
    const { top, guide, around } = paint;
    this.#around = around;
    this.#guide = guide;
    this.group.name = person.id;
    this.#blob = new Blob(person, names, first, new Surface(around, { color: guide }));
    this.group.add(this.#detailed, this.#blob.group);
    this.#head = names.indexOf("head") * PART;
    this.#parts = names.map((name, index) => {
      const at = index * PART;
      const long = three(first, at).distanceTo(three(first, at + 4));
      const thick = Math.max(0.0001, first[at + 3] ?? 0);
      const shape = name === "cap" ? cap(thick) : limb(long, thick, first[at + 7] ?? 0);
      const metal = person.wears?.head === "helmet" && (name === "cap" || name === "hair");
      const color = cloth(person, name, top);
      const mesh = this.#add(shape, color, metal);
      return { mesh, long: Math.max(0.0001, long), thick, limb: LIMBS.has(name), color };
    });
    if (skirt.length === 0) return;
    this.#skirt = this.#add(cloths((skirt.length - 2) / HOOP), cloth(person, "top", top), false);
    this.#skirt.frustumCulled = false;
  }

  #add(shape: BufferGeometry, color: string, metal: boolean): Part["mesh"] {
    const material = new Surface(this.#around, { color, shine: metal ? 0.5 : 0 });
    material.shadowSide = BackSide;
    const mesh = new Mesh(shape, material);
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    this.#detailed.add(mesh);
    return mesh;
  }

  addTo(scene: Scene): void {
    scene.add(this.group);
  }

  /** Shows what the guide film shows instead of the body. */
  set plain(on: boolean) {
    this.#isPlain = on;
    this.#see();
  }

  /** Whether the guide film shows the body itself, in the colour of the solid and without clothes. */
  set bare(on: boolean) {
    this.#isBare = on;
    this.#see();
  }

  #see(): void {
    const [plain, bare] = [this.#isPlain, this.#isPlain && this.#isBare];
    this.#detailed.visible = !plain || bare;
    this.#blob.group.visible = plain && !bare;
    for (const { mesh, limb: isLimb, color } of this.#parts) {
      mesh.visible = !bare || isLimb;
      mesh.material.color.set(bare ? this.#guide : color);
    }
    if (this.#skirt) this.#skirt.visible = !bare;
  }

  /** What is painted in the guide film. */
  get coats(): Surface[] {
    return this.#isBare ? this.#parts.map(({ mesh }) => mesh.material) : [this.#blob.material];
  }

  pose(numbers: number[], skirt: number[], chosen: boolean, block?: Block): void {
    this.#blob.pose(numbers, block);
    const turn = new Quaternion();
    for (const [index, { mesh, long, thick }] of this.#parts.entries()) {
      const at = index * PART;
      const from = three(numbers, at);
      const way = three(numbers, at + 4).sub(from);
      const now = way.length();
      mesh.position.copy(from);
      mesh.quaternion.copy(turn.setFromUnitVectors(UP, way.normalize()));
      const wide = (numbers[at + 3] ?? thick) / thick;
      mesh.scale.set(wide, wide, now / long);
      this.#light(mesh, chosen);
    }
    this.place.copy(three(numbers, 0));
    const [head, big] = [three(numbers, this.#head + 4), numbers[this.#head + 7] ?? 0];
    this.crown.copy(head).setZ(head.z + big);
    if (!this.#skirt) return;
    this.#drape(this.#skirt.geometry, skirt);
    this.#light(this.#skirt, chosen);
  }

  #light(mesh: Part["mesh"], chosen: boolean): void {
    mesh.material.emissive.set(chosen ? "#ffffff" : "#000000");
    mesh.material.emissiveIntensity = 0.05;
  }

  /** The cloth between the rings of a skirt, from the top down. */
  #drape(shape: BufferGeometry, skirt: number[]): void {
    const [right = 1, away = 0] = skirt;
    const places = shape.getAttribute("position");
    for (let at = 0; at < places.count; at += 1) {
      const [x = 0, y = 0, z = 0, wide = 0, deep = 0] = skirt.slice(2 + Math.floor(at / ROUND) * HOOP);
      const angle = ((at % ROUND) / ROUND) * Math.PI * 2;
      const [across, along] = [Math.cos(angle) * wide, Math.sin(angle) * deep];
      places.setXYZ(at, x + right * across - away * along, y + away * across + right * along, z);
    }
    places.needsUpdate = true;
    shape.computeVertexNormals();
  }
}

/** The faces of a skirt with this many rings. Its corners have no places yet. */
const cloths = (hoops: number): BufferGeometry => {
  const shape = new BufferGeometry();
  shape.setAttribute("position", new Float32BufferAttribute(new Float32Array(hoops * ROUND * 3), 3));
  const index: number[] = [];
  for (let at = ROUND; at < hoops * ROUND; at += 1) {
    const next = at % ROUND === ROUND - 1 ? at + 1 - ROUND : at + 1;
    index.push(at - ROUND, at, next - ROUND, next - ROUND, at, next);
  }
  return shape.setIndex(index);
};
