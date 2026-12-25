import {
  type ColorRepresentation,
  DoubleSide,
  MeshLambertMaterial,
  Vector3,
  type WebGLProgramParametersWithUniforms,
} from "three";

import type { Prop } from "./scene.ts";
import { AIR, type Around, NEAR, PEOPLE } from "./around.ts";

/** The number of each pattern in the code below. */
const PATTERNS: ReadonlyMap<string, readonly [pattern: number, shine: number]> = new Map([
  ["plaster", [1, 0]],
  ["stone", [2, 0.05]],
  ["brick", [3, 0.02]],
  ["tiles", [4, 0.08]],
  ["wood", [5, 0.08]],
  ["cobbles", [6, 0.22]],
  ["earth", [7, 0]],
  ["grass", [8, 0]],
  ["snow", [9, 0.1]],
  ["sand", [10, 0]],
  ["water", [11, 0.9]],
  ["leaves", [12, 0.05]],
  ["metal", [13, 0.7]],
  ["cloth", [14, 0]],
]);

/** What surfaces are made of, as `material.rs` paints them for the film. Every pattern has its real size. */
const PAINT = `
varying vec3 vSpot, vSide, vWorld;
uniform vec3 size;
uniform int pattern, turned;
uniform float shine, grain;
float chance(vec2 cell) {
  uint bits = uint(int(cell.x)) * 0x9e3779b1u ^ uint(int(cell.y)) * 0x85ebca77u;
  bits = (bits ^ (bits >> 15u)) * 0x2c1b3c6du;
  bits = (bits ^ (bits >> 12u)) * 0x297a2d39u;
  bits ^= bits >> 15u;
  return float(bits >> 16u) / 65535.0;
}
float hills(vec2 at) {
  vec2 home = floor(at), part = at - home, soft = part * part * (3.0 - 2.0 * part);
  return mix(
    mix(chance(home), chance(home + vec2(1.0, 0.0)), soft.x),
    mix(chance(home + vec2(0.0, 1.0)), chance(home + vec2(1.0, 1.0)), soft.x), soft.y);
}
float clearOf(float wide, float pixel) { return clamp(1.0 - pixel / (wide * 0.4), 0.0, 1.0); }
float fine(vec2 at, float wide, float amount, float pixel) {
  return 1.0 + (hills(at / wide) - 0.5) * amount * clearOf(wide, pixel);
}
float rowsOf(vec2 at, vec2 block, float gap, float dark, float clear) {
  float row = floor(at.y / block.y);
  float along = at.x / block.x + (mod(row, 2.0) < 1.0 ? 0.0 : 0.5);
  float home = floor(along);
  float fromSide = (0.5 - abs(along - home - 0.5)) * block.x;
  float fromRow = (0.5 - abs(at.y / block.y - row - 0.5)) * block.y;
  float tone = 0.82 + 0.34 * chance(vec2(home, row));
  float joint = 1.0 - min(min(fromSide, fromRow) / gap, 1.0);
  return 1.0 + (mix(tone, dark, joint) - 1.0) * clear;
}
vec2 stoneOf(vec2 at) {
  vec2 home = floor(at);
  float first = 1e9, second = 1e9, stone = 0.0;
  for (int row = -1; row <= 1; row++) for (int column = -1; column <= 1; column++) {
    vec2 corner = home + vec2(float(column), float(row));
    float own = chance(corner);
    vec2 away = corner + vec2(0.2 + 0.6 * own, 0.2 + 0.6 * chance(vec2(corner.y, corner.x + 31.0))) - at;
    float far = dot(away, away);
    if (far < first) { second = first; first = far; stone = own; } else if (far < second) second = far;
  }
  return vec2(sqrt(second) - sqrt(first), stone);
}
float toneOf(vec2 at, float pixel) {
  switch (pattern) {
    case 1: return fine(at, 0.6, 0.12, pixel) * fine(at, 0.05, 0.06, pixel);
    case 2: return rowsOf(at, vec2(0.55, 0.3), 0.014, 0.42, clearOf(0.09, pixel)) * fine(at, 0.05, 0.22, pixel) * fine(at, 0.9, 0.14, pixel);
    case 3: return rowsOf(at, vec2(0.23, 0.075), 0.006, 1.25, clearOf(0.05, pixel)) * fine(at, 0.03, 0.1, pixel);
    case 4: return rowsOf(at, vec2(0.2, 0.17), 0.012, 0.4, clearOf(0.06, pixel)) * fine(at, 0.04, 0.12, pixel);
    case 5: {
      float plank = floor(at.x / 0.17);
      float edge = abs(at.x / 0.17 - plank - 0.5) * 2.0;
      // The film draws the gap with a hard edge. Here it is as soft as a pixel is wide.
      float gap = 1.0 - 0.6 * clearOf(0.04, pixel) * smoothstep(0.93 - pixel / 0.17, 0.93 + pixel / 0.17, edge);
      float grains = hills(vec2(at.x / 0.012, at.y / 0.5 + plank * 7.0));
      return (0.8 + 0.4 * chance(vec2(plank, 3.0))) * gap * (1.0 + (grains - 0.5) * 0.34 * clearOf(0.03, pixel));
    }
    case 6: {
      vec2 stone = stoneOf(at / 0.17);
      float tone = (0.72 + 0.5 * stone.y) * (0.34 + 0.66 * min(stone.x * 5.0, 1.0));
      return mix(0.86, tone, clearOf(0.1, pixel));
    }
    case 7: return fine(at, 1.7, 0.36, pixel) * fine(at, 0.16, 0.22, pixel) * fine(at, 0.03, 0.2, pixel);
    case 8: return fine(at, 2.4, 0.4, pixel) * fine(at, 0.12, 0.42, pixel) * fine(at, 0.02, 0.5, pixel);
    case 9: return fine(at, 1.2, 0.08, pixel) * fine(at, 0.1, 0.04, pixel);
    case 10: return fine(at, 1.4, 0.12, pixel) * (1.0 + 0.06 * sin((at.y + hills(at / 0.7) * 0.4) * 38.0) * clearOf(0.16, pixel));
    case 11: return fine(at, 0.5, 0.3, pixel) * fine(at, 0.14, 0.2, pixel);
    case 12: return fine(at, 0.3, 0.7, pixel) * fine(at, 0.07, 0.9, pixel);
    case 13: return fine(at, 0.2, 0.12, pixel);
    case 14: return fine(at, 0.2, 0.14, pixel);
    default: return 1.0;
  }
}
/** Round things are unrolled, and the sides of a block are flat. */
vec2 spotOf() {
  vec3 side = abs(normalize(vSide));
  if (turned == 2) return vWorld.xy;
  if (side.z > 0.75) return vSpot.xy;
  if (turned != 0) return vec2(atan(vSpot.y, vSpot.x) * size.x * 0.5, vSpot.z);
  return side.x > side.y ? vSpot.yz : vSpot.xz;
}
uniform vec2 feet[${PEOPLE}];
uniform vec4 middles[${NEAR}];
uniform vec3 halves[${NEAR}];
/** The share of the sky that a place on the ground sees: less beside a wall or under a person. */
float roomOf(vec2 at) {
  float open = 1.0;
  for (int one = 0; one < ${PEOPLE}; one++) {
    vec2 away = feet[one] - at;
    float far = dot(away, away) / 0.16;
    open *= 1.0 - 0.45 / (1.0 + far * far);
  }
  for (int one = 0; one < ${NEAR}; one++) {
    vec2 away = at - middles[one].xy, right = normalize(middles[one].zw);
    vec2 local = abs(vec2(dot(away, right), dot(away, vec2(-right.y, right.x))));
    float gap = max(1.0 - length(max(local - halves[one].xy, 0.0)) / halves[one].z, 0.0);
    open *= 1.0 - 0.5 * gap * gap;
  }
  return open;
}`;

/** A lamp and the sun give a bright spot on what shines. three gives them a wide, weak one on everything. */
const LIT = `
void RE_Direct_Film(const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal,
    const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in LambertMaterial material,
    inout ReflectedLight reflectedLight) {
  vec3 lit = saturate(dot(geometryNormal, directLight.direction)) * directLight.color * RECIPROCAL_PI;
  reflectedLight.directDiffuse += lit * material.diffuseColor;
  if (shine == 0.0) return;
  float to = max(dot(reflect(-geometryViewDir, geometryNormal), directLight.direction), 0.0);
  bool isSun = dot(inverseTransformDirection(directLight.direction, viewMatrix), sun) > 0.99999;
  reflectedLight.directDiffuse += lit * shine * (isSun ? pow(to, 32.0) : 2.0 * pow(to, 16.0));
}
#undef RE_Direct
#define RE_Direct RE_Direct_Film`;

const swap = (code: string, parts: readonly (readonly [line: string, to: string])[]): string => {
  let made = code;
  for (const [line, to] of parts) {
    if (!made.includes(line)) throw new Error(`three has no ${line} in this surface now`);
    made = made.replace(line, () => to);
  }
  return made;
};

/** What a surface is: a thing with a pattern, somebody's clothes, or the ground. */
interface Look {
  material?: string | undefined;
  shape?: Prop["shape"] | "ground" | undefined;
  color: ColorRepresentation;
  /** How much of a mirror it is, from 0 to 1. The material says it when nothing else does. */
  shine?: number;
}

const ROUND: ReadonlySet<string> = new Set(["cylinder", "cone", "ball"]);

/** A surface with the pattern, the shine and the air of the film. */
export class Surface extends MeshLambertMaterial {
  /** Metres. The form of a thing is one metre large, and its matrix gives it this size. A ring has its own already. */
  readonly size: Vector3 = new Vector3(1, 1, 1);
  readonly #around: Around;
  readonly #pattern: { value: number };
  readonly #shine: { value: number };
  readonly #own: readonly [pattern: number, shine: number];
  readonly #turned: number;

  constructor(around: Around, { material, shape, color, shine }: Look) {
    super({ color, side: DoubleSide, fog: false });
    this.#around = around;
    const [pattern, usual] = PATTERNS.get(material ?? "") ?? [0, 0];
    this.#own = [pattern, shine ?? usual];
    [this.#pattern, this.#shine] = [{ value: this.#own[0] }, { value: this.#own[1] }];
    this.#turned = shape === "ground" ? 2 : shape === "ring" ? 3 : ROUND.has(shape ?? "") ? 1 : 0;
  }

  /** Without pattern and shine, as in the guide film. */
  set plain(on: boolean) {
    [this.#pattern.value, this.#shine.value] = on ? [0, 0] : this.#own;
  }

  override customProgramCacheKey(): string {
    return "film";
  }

  override onBeforeCompile(shader: WebGLProgramParametersWithUniforms): void {
    const own = {
      size: { value: this.size },
      pattern: this.#pattern,
      shine: this.#shine,
      turned: { value: this.#turned },
    };
    Object.assign(shader.uniforms, own, this.#around);
    shader.vertexShader = swap(shader.vertexShader, [
      [
        "#include <common>",
        "#include <common>\nvarying vec3 vSpot, vSide, vWorld;\nuniform vec3 size;\nuniform int turned;",
      ],
      [
        "#include <begin_vertex>",
        `#include <begin_vertex>
        vec3 grown = turned == 3 ? vec3(1.0) : size;
        vSpot = position * grown + vec3(0.0, 0.0, size.z * 0.5);
        vSide = normal / grown;
        vWorld = (modelMatrix * vec4(position, 1.0)).xyz;`,
      ],
    ]);
    shader.fragmentShader = swap(shader.fragmentShader, [
      ["#include <common>", `#include <common>\n${AIR}\n${PAINT}`],
      [
        "#include <color_fragment>",
        `#include <color_fragment>
        vec3 seenWay = vWorld - cameraPosition;
        float seenFar = length(seenWay);
        seenWay /= seenFar;
        // Four samples for each pixel, as in a still of the film, keep a finer pattern calm.
        float pixel = grain * 0.6 * seenFar / (turned == 2 ? clamp(abs(seenWay.z), 0.2, 1.0) : 1.0);
        diffuseColor.rgb *= pattern == 0 ? 1.0 : toneOf(spotOf(), pixel);`,
      ],
      // A lit glass is brightest where it is looked straight into.
      [
        "#include <emissivemap_fragment>",
        "totalEmissiveRadiance *= 0.35 + 0.65 * abs(dot(normal, normalize(vViewPosition)));",
      ],
      ["#include <lights_lambert_pars_fragment>", `#include <lights_lambert_pars_fragment>\n${LIT}`],
      [
        "#include <lights_fragment_end>",
        `#include <lights_fragment_end>
        if (turned == 2) reflectedLight.indirectDiffuse *= roomOf(vWorld.xy);`,
      ],
      [
        "#include <opaque_fragment>",
        `if (shine > 0.0) {
          vec3 facing = inverseTransformDirection(normal, viewMatrix);
          vec3 mirror = reflect(seenWay, facing);
          float grazing = pow(1.0 - clamp(-dot(seenWay, facing), 0.0, 1.0), 4.0);
          outgoingLight += skyOf(vec3(mirror.xy, abs(mirror.z))) * shine * (0.12 + 0.7 * grazing);
        }
        outgoingLight = mix(skyOf(vec3(seenWay.xy, max(seenWay.z, 0.02))), outgoingLight, exp(-seenFar * haze));
        outgoingLight = squeeze(outgoingLight + glowOf(seenWay, seenFar));
        #include <opaque_fragment>`,
      ],
    ]);
  }
}
