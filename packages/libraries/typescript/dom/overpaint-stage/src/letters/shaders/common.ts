export const NOISE_GLSL = `
float h21(vec2 p) {
  p = fract(p * vec2(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}
float vn(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3. - 2. * f);
  return mix(mix(h21(i), h21(i + vec2(1, 0)), f.x), mix(h21(i + vec2(0, 1)), h21(i + vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p) {
  float a = .5, s = 0.;
  for (int i = 0; i < 5; i++) {
    s += a * vn(p);
    p = mat2(1.6, 1.2, -1.2, 1.6) * p;
    a *= .5;
  }
  return s;
}`;

export const FRAGMENT_HEADER_GLSL = `#version 300 es
precision highp float;
precision highp sampler2D;
out vec4 o;`;

export const FULLSCREEN_QUAD_VERTEX_SHADER = `#version 300 es
in vec2 a;
out vec2 v;
void main() {
  v = a;
  gl_Position = vec4(a * 2. - 1., 0, 1);
}`;

export const FULLSCREEN_PASS_HEADER_GLSL: string = `${FRAGMENT_HEADER_GLSL}
in vec2 v;
uniform vec2 uPx, uSpan;
uniform float uTime;`;
