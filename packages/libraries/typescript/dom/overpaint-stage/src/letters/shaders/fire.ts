import { FRAGMENT_HEADER_GLSL, FULLSCREEN_PASS_HEADER_GLSL, NOISE_GLSL } from "./common.ts";

const PORTRAIT_FRAME_ASPECT_RATIO = 16 / 9;

export const FLUID_ADVECT_SHADER: string = `${FULLSCREEN_PASS_HEADER_GLSL}
uniform sampler2D uFlow, uFrom;
uniform float uStep;
void main() { o = texture(uFrom, v - texture(uFlow, v).xy * uStep / uSpan); }`;

export const FLUID_GAS_COOL_AND_FEED_SHADER: string = `${FULLSCREEN_PASS_HEADER_GLSL}
uniform sampler2D uFlow, uFrom, uFuel;
uniform float uStep;
${NOISE_GLSL}
void main() {
  vec2 q = v * uSpan, p = v - texture(uFlow, v).xy * uStep / uSpan, e = uPx * 1.2;
  vec4 s = texture(uFrom, p), h = texture(uFuel, v);
  vec4 near = texture(uFrom, p + vec2(e.x, 0)) + texture(uFrom, p - vec2(e.x, 0));
  near += texture(uFrom, p + vec2(0, e.y)) + texture(uFrom, p - vec2(0, e.y));
  s = mix(s, near * .25, vec4(.05, .30, 0., 0.));
  float cool = mix(1.7, 4.6, clamp(1. - s.r, 0., 1.)) * 1.7;
  s.r = max(0., s.r - cool * uStep * (.55 + .9 * vn(q * vec2(40., 70.) + vec2(0., -uTime * 3.))));
  float tongue = vn(vec2(q.x * 11., q.y * 5. - uTime * 4.5)) * .6 + vn(vec2(q.x * 23. + 9., uTime * 7.)) * .4;
  float feed = h.r * (.35 + .95 * smoothstep(.25, .75, tongue));
  s.r = max(s.r, feed * (.75 + .55 * vn(q * vec2(22., 30.) + vec2(uTime * 2., -uTime * 4.))));
  float smoke = h.g + .8 * smoothstep(.05, .3, s.r) * (1. - smoothstep(.3, .6, s.r));
  s.g = s.g * exp(-uStep * .9) + uStep * smoke;
  o = s;
}`;

export const FLUID_BUOYANCY_AND_CURL_FORCE_SHADER: string = `${FULLSCREEN_PASS_HEADER_GLSL}
uniform sampler2D uFlow, uGas;
uniform float uStep;
${NOISE_GLSL}
float curl(vec2 p) {
  vec2 x = vec2(uPx.x, 0), y = vec2(0, uPx.y);
  return texture(uFlow, p + x).y - texture(uFlow, p - x).y - (texture(uFlow, p + y).x - texture(uFlow, p - y).x) / ${PORTRAIT_FRAME_ASPECT_RATIO};
}
void main() {
  vec4 f = texture(uFlow, v);
  vec2 q = v * uSpan, s = texture(uGas, v).rg, x = vec2(uPx.x * 2., 0), y = vec2(0, uPx.y * 2.);
  f.y += uStep * (4.6 * s.r + .10 * s.g);
  vec2 g = vec2(abs(curl(v + x)) - abs(curl(v - x)), abs(curl(v + y)) - abs(curl(v - y)));
  g /= length(g) + 1e-4;
  f.xy += vec2(g.y, -g.x) * curl(v) * uStep * 6.5;
  vec2 wind = vec2(vn(vec2(q.x * 7., q.y * 9. - uTime * 2.2)), vn(vec2(q.x * 8. + 31., q.y * 8. - uTime * 2.))) - .5;
  f.xy += wind * uStep * (2.6 * s.r + .25);
  f.x += uStep * .05 * sin(uTime * 1.3);
  o = f * (1. - uStep * .35);
}`;

export const FLUID_DIVERGENCE_SHADER: string = `${FULLSCREEN_PASS_HEADER_GLSL}
uniform sampler2D uFlow;
void main() {
  float x = texture(uFlow, v + vec2(uPx.x, 0)).x - texture(uFlow, v - vec2(uPx.x, 0)).x;
  float y = texture(uFlow, v + vec2(0, uPx.y)).y - texture(uFlow, v - vec2(0, uPx.y)).y;
  o = vec4(.5 * (x + y * ${PORTRAIT_FRAME_ASPECT_RATIO}), 0, 0, 1);
}`;

export const FLUID_PRESSURE_JACOBI_SHADER: string = `${FULLSCREEN_PASS_HEADER_GLSL}
uniform sampler2D uPressure, uSpreading;
void main() {
  float s = texture(uPressure, v - vec2(uPx.x, 0)).x + texture(uPressure, v + vec2(uPx.x, 0)).x;
  s += texture(uPressure, v - vec2(0, uPx.y)).x + texture(uPressure, v + vec2(0, uPx.y)).x;
  o = vec4((s - texture(uSpreading, v).x) / 4., 0, 0, 1);
}`;

export const FLUID_PRESSURE_GRADIENT_SUBTRACT_SHADER: string = `${FULLSCREEN_PASS_HEADER_GLSL}
uniform sampler2D uFlow, uPressure;
void main() {
  vec4 f = texture(uFlow, v);
  f.x -= .5 * (texture(uPressure, v + vec2(uPx.x, 0)).x - texture(uPressure, v - vec2(uPx.x, 0)).x);
  f.y -= .5 * (texture(uPressure, v + vec2(0, uPx.y)).x - texture(uPressure, v - vec2(0, uPx.y)).x) / ${PORTRAIT_FRAME_ASPECT_RATIO};
  o = f;
}`;

export const COMPOSITE_FLAMES_AND_SMOKE_SHADER: string = `${FULLSCREEN_PASS_HEADER_GLSL}
uniform sampler2D uFrom, uGas, uGlow;
void main() {
  vec4 c = texture(uFrom, v), gas = texture(uGas, v);
  float T = gas.r, smokeTransmittance = exp(-gas.g * .55);
  c = vec4(c.rgb * smokeTransmittance + vec3(.055, .048, .045) * (1. - exp(-gas.g * .5)), 1. - (1. - c.a) * smokeTransmittance);
  float body = smoothstep(.05, .30, T), hot = smoothstep(.30, .85, T), core = smoothstep(.70, 1.12, T);
  vec3 flameLight = vec3(.85, .13, .012) * body * .42 + vec3(1., .36, .045) * hot * .85 + vec3(1., .62, .20) * core * .75;
  flameLight *= 1. - .35 * smoothstep(1.02, 1.3, T);
  float hideBehindFlame = 1. - .45 * hot;
  c = vec4(c.rgb * hideBehindFlame + flameLight, 1. - (1. - c.a) * hideBehindFlame);
  c.rgb += vec3(1., .36, .08) * texture(uGlow, v).r * .11;
  o = c;
}`;

export const INSTANCED_FLAKE_VERTEX_SHADER = `#version 300 es
in vec2 a;
in vec4 aPlace, aLook;
uniform vec2 uPrint;
out vec2 vAt;
out vec4 vLook;
void main() {
  vAt = a * 2. - 1.;
  vLook = aLook;
  float s = sin(aPlace.w), k = cos(aPlace.w);
  vec2 p = mat2(k, s, -s, k) * (vAt * vec2(aPlace.z, aPlace.z * .55)) + aPlace.xy;
  gl_Position = vec4(p.x / uPrint.x * 2. - 1., 1. - p.y / uPrint.y * 2., 0, 1);
}`;

export const INSTANCED_FLAKE_FRAGMENT_SHADER: string = `${FRAGMENT_HEADER_GLSL}
in vec2 vAt;
in vec4 vLook;
void main() {
  float r = dot(vAt, vAt);
  o = vLook * exp(-r * 3.2) * (1. - smoothstep(.7, 1., r));
}`;
