import { Spherical, Vector3 } from "three";

/** The place of the eye, and what it looks at. */
export type Stand = readonly [Vector3, Vector3];

const LONG = 520;

const round = ([eye, target]: Stand): Spherical => {
  // Spherical has its pole along Y, and here Z points up.
  const { x, y, z } = eye.clone().sub(target);
  return new Spherical().setFromVector3(new Vector3(x, z, -y));
};

/** The way from one view to another. It goes round what is looked at, never through it. */
export class Glide {
  readonly #from: Spherical;
  readonly #to: Spherical;
  readonly #targets: readonly [Vector3, Vector3];
  readonly #start: number;

  constructor(from: Stand, to: Stand, now: number) {
    [this.#from, this.#to] = [round(from), round(to)];
    const turn = this.#to.theta - this.#from.theta;
    this.#to.theta = this.#from.theta + Math.atan2(Math.sin(turn), Math.cos(turn));
    this.#targets = [from[1].clone(), to[1].clone()];
    this.#start = now;
  }

  /** The view at this time, in milliseconds, and whether it has come to its end. */
  at(now: number): { stand: Stand; isOver: boolean } {
    const share = Math.min(1, Math.max(0, (now - this.#start) / LONG));
    const by = 1 - (1 - share) ** 3;
    const mix = (one: number, other: number): number => one + (other - one) * by;
    const [from, to] = [this.#from, this.#to];
    const way = new Spherical(mix(from.radius, to.radius), mix(from.phi, to.phi), mix(from.theta, to.theta));
    const { x, y, z } = new Vector3().setFromSpherical(way);
    const target = this.#targets[0].clone().lerp(this.#targets[1], by);
    return { stand: [new Vector3(x, -z, y).add(target), target], isOver: share === 1 };
  }
}
