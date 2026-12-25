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
  for (int i = 0; i < 4; i++) {
    s += a * vn(p);
    p = mat2(1.6, 1.2, -1.2, 1.6) * p;
    a *= .5;
  }
  return s;
}`;

export const CENTERED_SIGN_QUAD_VERTEX_SHADER = `#version 300 es
in vec2 a;
uniform vec4 uBox;
uniform vec2 uC, uPrint;
uniform vec3 uView;
uniform float uRot, uScale;
out vec2 vUv, vP;
void main() {
  vUv = a;
  vP = uBox.xy + a * uBox.zw;
  float c = cos(uRot), s = sin(uRot);
  vec2 q = (mat2(c, s, -s, c) * (vP * uScale) + uC) * uView.z + uView.xy;
  gl_Position = vec4(q.x / uPrint.x * 2. - 1., 1. - q.y / uPrint.y * 2., 0, 1);
}`;

export const SIGN_FRAGMENT_HEADER_GLSL = `#version 300 es
precision highp float;
in vec2 vUv, vP;
out vec4 o;`;
