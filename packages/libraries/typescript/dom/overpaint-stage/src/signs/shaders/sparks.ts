export const INSTANCED_SPARK_VERTEX_SHADER = `#version 300 es
in vec2 a;
in vec4 i0, i1, i2;
uniform vec2 uPrint;
uniform vec3 uView;
out vec2 vUv;
out vec4 vC;
flat out float vK;
void main() {
  vUv = a;
  vC = i1;
  vK = i2.x;
  vec2 p = (a * 2. - 1.) * i0.zw;
  float c = cos(i2.y), s = sin(i2.y);
  p = (mat2(c, s, -s, c) * p + i0.xy) * uView.z + uView.xy;
  gl_Position = vec4(p.x / uPrint.x * 2. - 1., 1. - p.y / uPrint.y * 2., 0, 1);
}`;

export const MULTI_SHAPE_SPARK_FRAGMENT_SHADER = `#version 300 es
precision highp float;
in vec2 vUv;
in vec4 vC;
flat in float vK;
out vec4 o;
void main() {
  vec2 p = vUv * 2. - 1., q = abs(p);
  float r = length(p), k;
  if (vK < .5) k = exp(-r * r * 5.) * 1.2 + .8 * exp(-r * r * 40.);
  else if (vK < 1.5) k = exp(-q.x * 22. - q.y * 2.6) + exp(-q.y * 22. - q.x * 3.4) + .9 * exp(-r * 9.);
  else if (vK < 2.5) k = exp(-p.x * p.x * 2.2 - p.y * p.y * 60.) * 1.5;
  else {
    vec2 m = abs(vec2(p.x + p.y, p.x - p.y)) * .7071;
    k = 1.5 * exp(-q.x * 20. - q.y * 2.8) + 1.5 * exp(-q.y * 20. - q.x * 2.8);
    k += .6 * (exp(-m.x * 30. - m.y * 7.) + exp(-m.y * 30. - m.x * 7.)) + 1.2 * exp(-r * 8.) + .35 * exp(-r * 3.);
  }
  o = vec4(vC.rgb * vC.a * k * (1. - smoothstep(.75, 1., r)), 0.);
}`;
