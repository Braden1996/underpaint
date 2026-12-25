import { FULLSCREEN_PASS_HEADER_GLSL, NOISE_GLSL } from "./common.ts";

export const BACKGROUND_DIM_VEIL_SHADER: string = `${FULLSCREEN_PASS_HEADER_GLSL}
uniform float uDim;
void main() {
  vec2 q = v - .5;
  o = vec4(0, 0, 0, uDim * (1. + .8 * dot(q, q)));
}`;

export const SEPARABLE_GAUSSIAN_BLUR_SHADER: string = `${FULLSCREEN_PASS_HEADER_GLSL}
uniform sampler2D uFrom;
uniform vec2 uAlong;
void main() {
  vec4 s = vec4(0);
  float w = 0.;
  for (int i = -9; i <= 9; i++) {
    float k = exp(-float(i * i) / 32.);
    s += texture(uFrom, v + uAlong * float(i)) * k;
    w += k;
  }
  o = s / w;
}`;

export const BLOOM_BRIGHT_EXTRACT_SHADER: string = `${FULLSCREEN_PASS_HEADER_GLSL}
uniform sampler2D uFrom;
void main() { o = vec4(max(texture(uFrom, v).rgb - 1., 0.), 1.); }`;

export const DIVE_WORD_CUTOUT_WINDOW_SHADER: string = `${FULLSCREEN_PASS_HEADER_GLSL}
uniform sampler2D uFrom, uWord;
uniform float uOpen, uNear;
${NOISE_GLSL}
void main() {
  vec4 c = texture(uFrom, v);
  float wordMask = texture(uWord, vec2(v.x, 1. - v.y)).r;
  float lipAlpha = .55 * (1. - smoothstep(.62, 1., wordMask));
  vec4 transparentInsideWord = mix(c, vec4(0, 0, 0, lipAlpha), uOpen);
  c = mix(c, transparentInsideWord, smoothstep(.35, .62, wordMask));
  float rimGlow = 1.2 + 1.6 * fbm(v * uSpan * vec2(14., 25.) + vec2(0, -uTime));
  c.rgb += vec3(1., .55, .16) * exp(-pow((wordMask - .5) / .17, 2.)) * uNear * rimGlow;
  o = c;
}`;

export const TONEMAP_AND_GLOW_ALPHA_FINISH_SHADER: string = `${FULLSCREEN_PASS_HEADER_GLSL}
uniform sampler2D uFrom, uGlow, uWide;
${NOISE_GLSL}
void main() {
  vec4 s = texture(uFrom, v);
  vec3 c = s.rgb + texture(uGlow, v).rgb * .34 + texture(uWide, v).rgb * .26;
  c = (c * (2.51 * c + .03)) / (c * (2.43 * c + .59) + .14);
  c = pow(clamp(c, 0., 1.), vec3(1. / 2.2));
  vec2 q = v - .5;
  c *= 1. - .67 * dot(q, q);
  c += (h21(v * 1931. + fract(uTime) * 17.) - .5) * .022 * s.a * smoothstep(0., .1, c.r);
  c = clamp(c, 0., 1.);
  float glowPreservingAlpha = clamp(max(s.a, max(c.r, max(c.g, c.b))), 0., 1.);
  o = vec4(c, glowPreservingAlpha);
}`;
