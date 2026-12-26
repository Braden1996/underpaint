import { Matrix4, Quaternion, type Scene, Vector3 } from "three";

import type { Around } from "./around.ts";
import type { Form, Prop } from "./scene.ts";
import { Thing } from "./things.ts";
import { form } from "./forms.ts";
import type { Surface } from "./surface.ts";

const RAD = Math.PI / 180;
/** Darker than people, so that a rider does not melt into the mount. */
const GREY = "#8c8c8c";

/** Where a form is, seen from the middle of the base of its prop. */
const placed = ({ at, lift, size, tilt = [0, 0] }: Form): Matrix4 => {
  const turn = new Quaternion()
    .setFromAxisAngle(new Vector3(1, 0, 0), -tilt[0] * RAD)
    .multiply(new Quaternion().setFromAxisAngle(new Vector3(0, 1, 0), tilt[1] * RAD));
  const foot = new Vector3(at[0], at[1], lift);
  const middle = new Vector3(0, 0, size[2] / 2).applyQuaternion(turn).add(foot);
  return new Matrix4().compose(middle, turn, new Vector3(...size));
};

/** What the guide film shows for one thing with many parts: an animal without its legs. */
export class StandIn {
  readonly id: string;
  readonly #forms: readonly { mesh: Thing["mesh"]; own: Matrix4 }[];

  constructor(prop: Prop, forms: readonly Form[], around: Around) {
    this.id = prop.id;
    this.#forms = forms.map((one) => {
      const plain: Prop = { id: prop.id, size: one.size, shape: one.shape, colour: one.colour ?? GREY };
      return { mesh: new Thing(plain, form(one.shape), around).mesh, own: placed(one) };
    });
  }

  addTo(scene: Scene): void {
    for (const { mesh } of this.#forms) scene.add(mesh);
  }

  set visible(does: boolean) {
    for (const { mesh } of this.#forms) mesh.visible = does;
  }

  /** What each of its forms is painted with. */
  get coats(): Surface[] {
    return this.#forms.map(({ mesh }) => mesh.material);
  }

  /** Goes where its prop is in this frame. */
  pose(at: number[], high: number): void {
    const three = (from: number): Vector3 => new Vector3(at[from], at[from + 1], at[from + 2]);
    const [across, along, up] = [three(3), three(6), three(9)];
    const base = three(0).addScaledVector(up, -(at[14] ?? high) / 2);
    const frame = new Matrix4().makeBasis(across, along, up).setPosition(base);
    for (const { mesh, own } of this.#forms) mesh.matrix.multiplyMatrices(frame, own);
  }
}
