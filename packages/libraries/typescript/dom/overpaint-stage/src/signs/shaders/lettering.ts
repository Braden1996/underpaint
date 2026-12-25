import { NOISE_GLSL, SIGN_FRAGMENT_HEADER_GLSL } from "./common.ts";

export const WORD_LETTERING_FRAGMENT_SHADER: string = `${SIGN_FRAGMENT_HEADER_GLSL}
uniform sampler2D uT;
uniform vec2 uPx;
uniform vec3 uRest, uLit, uHot, uGlow, uEdge;
uniform float uAdv, uSince, uDur, uTime, uA, uOut, uPass, uMode, uKey, uSeed, uH, uRange, uCalm, uHop, uN;
uniform float uL[24];
${NOISE_GLSL}
float singleLetterHop(float letterCenterFraction) {
  float s = uSince - letterCenterFraction * uDur;
  return uHop * (smoothstep(-.05, .05, s) * exp(-max(s - .05, 0.) / .085) - .16 * exp(-pow((s - .27) / .07, 2.)));
}
float blendedLetterHopWithoutCuts(float x) {
  if (uHop < .01 || uN < 1.) return 0.;
  float h = 0.;
  for (int i = 0; i < 24; i++) {
    if (float(i) >= uN) break;
    float a = uL[i], b = float(i) + 1. < uN ? uL[i + 1] : 1., m = singleLetterHop((a + b) * .5);
    h = i == 0 ? m : mix(h, m, smoothstep(a - .012, a + .012, x));
  }
  return h;
}
float signedEdgeDistance(vec2 u) { return (texture(uT, u).b - .5) * 2. * uRange; }
void main() {
  if (uMode == 3.) {
    if (uPass > .5 && uPass < 1.5) discard;
    float shade = .5 * exp(-max(signedEdgeDistance(vUv - vec2(0., 2.) / uPx), 0.) / 9.);
    float a = uA * (uPass < .5 ? shade : texture(uT, vUv).g);
    o = vec4((uPass < .5 ? vec3(.01, .025, .05) : uLit) * a, a);
    return;
  }
  float up = blendedLetterHopWithoutCuts((vP.x + uAdv * .5) / uAdv);
  vec2 uv = vec2(vUv.x, vUv.y + up / uPx.y), p = vec2(vP.x, vP.y + up);
  vec4 packedSample = texture(uT, uv);
  float d = (packedSample.b - .5) * 2. * uRange;
  float secondsSinceStroke = uSince - (uMode == 1. ? 0. : packedSample.r * uDur);
  float n = fbm(p * .022 + vec2(uSeed - uTime * .55, uTime * .35));
  float n2 = fbm(p * .05 + vec2(uTime * .4, -uTime * .9) + uSeed);
  float said = smoothstep(-.02, .05, secondsSinceStroke);
  float tip = exp(-pow(secondsSinceStroke / .055, 2.)) * step(-.2, secondsSinceStroke);
  float wake = said * exp(-max(secondsSinceStroke, 0.) / .42);
  if (uPass < .5) {
    float shadow = (1. - smoothstep(-2., 26., signedEdgeDistance(uv - vec2(0, 9.) / uPx))) * .62;
    float line = 1. - smoothstep(uOut - 1.2, uOut + 1.2, d);
    float a = max(line, shadow) * uA;
    if (uMode == 1.) a *= said;
    if (uMode == 2.) {
      float hard = 1. - smoothstep(-1., 1.5, signedEdgeDistance(uv - vec2(2.5) / uPx));
      o = vec4(0., 0., 0., max(hard, (1. - smoothstep(1., 7., d)) * .45) * said * uA);
      return;
    }
    o = vec4(mix(vec3(.02, .012, .01), uEdge, line) * a, a);
    return;
  }
  if (uPass < 1.5) {
    float r = max(d - uOut * .75, 0.);
    float rim = mix(.10, 1., smoothstep(uOut * .35, uOut * 1.15, d));
    float near = exp(-r / 9.), far = exp(-r / 30.);
    float fall = 1. - smoothstep(uRange * .62, uRange * .97, r), k;
    if (uMode == 0.)
      k = near * (tip + .62 * wake + .22 * said * (.6 + .8 * n) * mix(.35, 1.6, uKey)) +
          far * (.42 * tip + .30 * wake * (.6 + .8 * n2) + .2 * uKey * said);
    else if (uMode == 1.) k = uKey * said * (near * .55 + far * .35) * (.75 + .5 * n) + near * wake * .35;
    else k = said * near * (.8 * tip + .6 * wake + uKey * .3);
    o = vec4(uGlow * k * uCalm * uA * fall * rim, 0.);
    return;
  }
  vec2 e = 1.6 / uPx;
  vec2 g = vec2(
    signedEdgeDistance(uv + vec2(e.x, 0)) - signedEdgeDistance(uv - vec2(e.x, 0)),
    signedEdgeDistance(uv + vec2(0, e.y)) - signedEdgeDistance(uv - vec2(0, e.y))
  );
  g /= max(length(g), 1e-3);
  float slope = 1. - clamp(-d / 7., 0., 1.), lit = dot(g, normalize(vec2(-.45, -.9))) * slope;
  vec3 c;
  float a = packedSample.g * uA;
  if (uMode == 0.) {
    vec3 rest = uRest * (.8 + .32 * lit) * (.93 + .14 * n);
    float drift = fbm(p * .012 + vec2(-uTime * .5, uTime * .12) + uSeed);
    vec3 warm = mix(uLit, vec3(1.), .35 * smoothstep(.5, .72, drift)) * (.98 + .36 * lit);
    c = mix(rest, warm, said);
    c = mix(c, uGlow * 1.25 + .25 * n2, clamp(wake * 1.05 * (.55 + .7 * n), 0., 1.));
    c = mix(c, uHot, clamp(tip * 1.3, 0., 1.));
  } else if (uMode == 1.) {
    float band = smoothstep(-.95, .1, p.y / uH);
    c = mix(mix(uLit, vec3(1.), .45), uLit, smoothstep(0., .45, band));
    c = mix(c, uLit * .72, smoothstep(.55, 1.1, band));
    float sweep = p.x * .9 + p.y * .5 - fract((uTime + uSeed * .13) * .42) * 1500. + 500.;
    c += .5 * exp(-pow(sweep / 42., 2.)) + .6 * wake * uKey + .35 * lit * slope;
    a *= said;
  } else {
    c = mix(uLit, vec3(1., .97, .86), clamp(tip * 1.2 + wake * .7, 0., 1.));
    a *= said;
  }
  o = vec4(clamp(c, 0., 1.) * a, a);
}`;
