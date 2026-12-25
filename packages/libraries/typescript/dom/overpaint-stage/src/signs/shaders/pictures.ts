import { SIGN_FRAGMENT_HEADER_GLSL } from "./common.ts";

export const GLOW_PRESERVING_ALPHA_FINISH_SHADER: string = `${SIGN_FRAGMENT_HEADER_GLSL}
uniform sampler2D uT;
void main() {
  vec4 c = min(texture(uT, vec2(vUv.x, 1. - vUv.y)), 1.);
  float additiveGlowAlpha = max(c.a, max(c.r, max(c.g, c.b)));
  o = vec4(c.rgb, additiveGlowAlpha);
}`;

export const SOLID_OR_SOFT_WASH_SHADER: string = `${SIGN_FRAGMENT_HEADER_GLSL}
uniform vec3 uInk;
uniform float uA, uSoft;
void main() {
  float radialDist = length(vUv * 2. - 1.);
  float a = uA * mix(1., pow(1. - smoothstep(0., 1., radialDist), 1.5), uSoft);
  o = vec4(uInk * a, a);
}`;
