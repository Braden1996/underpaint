import { Vector2, Vector3, Vector4 } from "three";

import { SQUEEZE } from "./lens.ts";
import type { Air, Triple } from "./scene.ts";

/** The film counts light that falls straight on a surface as one. three spreads it over half a ball. */
export const FULL: number = Math.PI;

/** Lamps whose light shows in the air, and things that darken the ground beside them. */
const LAMPS = 8;
export const NEAR = 48;
export const PEOPLE = 24;

const some = <T>(count: number, make: () => T): T[] => Array.from({ length: count }, make);

/** What every surface of a scene has to know. All of them hold the same values, so one change reaches all. */
export class Around {
  readonly top: { value: Vector3 };
  readonly low: { value: Vector3 };
  readonly beam: { value: Vector3 };
  readonly sun: { value: Vector3 };
  readonly haze: { value: number };
  /** How much of the light the film takes in. */
  readonly exposure: { value: number };
  /** The width of a pixel one metre away. A pattern finer than that would only flicker. */
  readonly grain: { value: number } = { value: 0.001 };
  readonly lampAt: { value: Vector3[] } = { value: some(LAMPS, () => new Vector3()) };
  readonly lampLight: { value: Vector3[] } = { value: some(LAMPS, () => new Vector3()) };
  /** Where people stand, and what stands near the ground: its middle and its way to the right, its half size and its reach. */
  readonly feet: { value: Vector2[] } = { value: some(PEOPLE, () => new Vector2(1e4, 1e4)) };
  readonly middles: { value: Vector4[] } = { value: some(NEAR, () => new Vector4(1e4, 1e4, 1, 0)) };
  readonly halves: { value: Vector3[] } = { value: some(NEAR, () => new Vector3(0, 0, 1)) };

  constructor(air: Air) {
    this.top = { value: new Vector3(...air.top) };
    this.low = { value: new Vector3(...air.low) };
    this.beam = { value: new Vector3(...air.beam) };
    this.sun = { value: new Vector3(...air.sun) };
    this.haze = { value: air.haze };
    this.exposure = { value: air.exposure };
  }

  /** All of them by the names that a shader knows them by. */
  uniforms(): Record<string, { value: unknown }> {
    const { top, low, beam, sun, haze, exposure, grain, lampAt, lampLight, feet, middles, halves } = this;
    return { top, low, beam, sun, haze, exposure, grain, lampAt, lampLight, feet, middles, halves };
  }

  /** The lamps that shine now, with the light that each gives one metre away. */
  lit(lamps: readonly { at: Vector3; light: Vector3 }[]): void {
    const strong = lamps.toSorted((one, other) => other.light.length() - one.light.length());
    for (const [index, light] of this.lampLight.value.entries()) {
      const lamp = strong.at(index);
      light.set(0, 0, 0);
      if (index >= strong.length || !lamp) continue;
      light.copy(lamp.light);
      this.lampAt.value.at(index)?.copy(lamp.at);
    }
  }

  /** What stands on the ground keeps some of the sky from it. The largest things count. */
  stand(people: readonly Vector3[], props: readonly { at: number[]; size: Triple }[]): void {
    for (const [index, foot] of this.feet.value.entries()) {
      const place = index < people.length ? people.at(index) : undefined;
      foot.set(place?.x ?? 1e4, place?.y ?? 1e4);
    }
    const low = props.filter(({ at, size }) => (at[2] ?? 0) - size[2] / 2 < 0.3);
    const large = low.toSorted((one, other) => Math.max(...other.size) - Math.max(...one.size));
    for (const [index, middle] of this.middles.value.entries()) {
      const one = index < large.length ? large.at(index) : undefined;
      if (!one) {
        middle.set(1e4, 1e4, 1, 0);
        continue;
      }
      const { at, size } = one;
      middle.set(at[0] ?? 0, at[1] ?? 0, at[3] ?? 1, at[4] ?? 0);
      this.halves.value.at(index)?.set(size[0] / 2, size[1] / 2, Math.min(0.9, Math.max(0.1, size[2])));
    }
  }
}

/** The sky and the glow round lamps, as `sky.rs` and `lamp.rs` work them out for the film. */
export const AIR: string = `${SQUEEZE}
uniform vec3 top, low, sun, beam;
uniform float haze;
uniform vec3 lampAt[${LAMPS}], lampLight[${LAMPS}];
vec3 skyOf(vec3 way) {
  float up = clamp(way.z, 0.0, 1.0);
  float share = 1.0 - pow(1.0 - up, 3.0);
  float clear = 1.0 - min(haze * 9.0, 1.0);
  float near = pow(max(dot(way, sun), 0.0), 4.0);
  return mix(low, top, share * clear) + beam * (0.1 * near + 0.5 * pow(near, 32.0) * clear);
}
vec3 glowOf(vec3 way, float far) {
  vec3 light = vec3(0.0);
  for (int one = 0; one < ${LAMPS}; one++) {
    if (dot(lampLight[one], vec3(1.0)) == 0.0) continue;
    vec3 to = lampAt[one] - cameraPosition;
    float along = dot(to, way);
    float aside = sqrt(max(dot(to, to) - along * along, 0.0004));
    light += lampLight[one] * ((atan((far - along) / aside) + atan(along / aside)) / aside);
  }
  return light * haze * 0.16;
}`;

/** The light that a lamp gives one metre away, for the air round it. */
export const lightOf = (color: { r: number; g: number; b: number }, intensity: number): Vector3 =>
  new Vector3(color.r, color.g, color.b).multiplyScalar(intensity / FULL);
