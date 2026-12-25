import { FEELING_COUNT, INK_RED_CHANNEL_FEELING_STRIDE } from "../feelings.ts";
import { FRAGMENT_HEADER_GLSL, NOISE_GLSL } from "./common.ts";

export const CAMERA_DISTANCE_IN_PAGE_WIDTHS = 3;

export const PAGE_MESH_VERTEX_SHADER: string = `#version 300 es
in vec3 aPoint, aNormal;
in vec2 aPage;
in float aDeep;
uniform mat3 uTurn;
uniform vec3 uShift;
uniform vec2 uLens;
uniform float uFromLight;
out vec3 vNormal, vWorld, vLight;
out vec2 vPage;
out float vDeep;
const vec3 LIGHT = normalize(vec3(-.55, .75, 1.));
void main() {
  vec3 w = uTurn * aPoint + uShift;
  vWorld = w;
  vNormal = uTurn * aNormal;
  vPage = aPage;
  vDeep = aDeep;
  vec3 r = normalize(cross(vec3(0, 1, 0), LIGHT)), u = cross(LIGHT, r);
  vLight = vec3(dot(w, r) / 1.15, dot(w, u) / 1.15, -dot(w, LIGHT) / 2.);
  float away = ${CAMERA_DISTANCE_IN_PAGE_WIDTHS}. - w.z;
  gl_Position = uFromLight > .5 ? vec4(vLight, 1.) : vec4(w.xy * uLens, -w.z / ${CAMERA_DISTANCE_IN_PAGE_WIDTHS}. * away, away);
}`;

const BURNING_SURFACE_HEADER_GLSL = `${FRAGMENT_HEADER_GLSL}
in vec3 vNormal, vWorld, vLight;
in vec2 vPage;
in float vDeep;
uniform sampler2D uPaper, uReach;
uniform float uTime, uFire, uBurning;
${NOISE_GLSL}
float timeSinceFireArrived(vec2 u) {
  if (uBurning < .5) return -9.;
  return uFire - texture(uReach, u).r + .035 * (fbm(u * vec2(26., 36.) + 3.) - .5) + .018 * (vn(u * vec2(150., 210.)) - .5);
}`;

export const PAGE_SHADOW_DEPTH_SHADER: string = `${BURNING_SURFACE_HEADER_GLSL}
void main() {
  if (texture(uPaper, vPage).a < .35 || timeSinceFireArrived(vPage) > .12) discard;
  o = vec4(gl_FragCoord.z, 0, 0, 1);
}`;

export const BURNING_EDGE_FUEL_AND_SMOKE_SHADER: string = `${BURNING_SURFACE_HEADER_GLSL}
void main() {
  if (texture(uPaper, vPage).a < .35) discard;
  float burnAge = timeSinceFireArrived(vPage);
  float flameFeed = smoothstep(-.035, 0., burnAge) * (1. - smoothstep(.02, .10, burnAge));
  flameFeed *= smoothstep(.34, .66, fbm(vPage * vec2(15., 21.) + vec2(uTime * 1.3, -uTime * .9)) + .10);
  float smokeFeed = smoothstep(-.06, .02, burnAge) * (1. - smoothstep(.05, .3, burnAge));
  o = vec4(flameFeed, smokeFeed, 0, 1);
}`;

export const LIT_SCORCHED_PAGE_SHADER: string = `${BURNING_SURFACE_HEADER_GLSL}
uniform sampler2D uInk, uShadow, uWhen;
uniform float uKey, uClose, uFlicker, uScorch[${FEELING_COUNT}];
uniform vec3 uCold[${FEELING_COUNT}], uWarm[${FEELING_COUNT}], uHot[${FEELING_COUNT}];
float shadowLitFraction() {
  float s = 0.;
  vec3 p = vLight * .5 + .5;
  for (int i = 0; i < 12; i++) {
    float a = float(i) * 2.4, r = sqrt(float(i) + .5) * .0016;
    s += step(p.z - .006, texture(uShadow, p.xy + vec2(cos(a), sin(a)) * r).r);
  }
  return s / 12.;
}
float paperLuminance(vec2 u) { return dot(texture(uPaper, u).rgb, vec3(.33)); }
void main() {
  vec4 page = texture(uPaper, vPage);
  if (page.a < .35) discard;
  float burnAge = timeSinceFireArrived(vPage);
  float fineNoise = vn(vPage * vec2(90., 126.)), coarseNoise = fbm(vPage * vec2(40., 56.) + 3.);
  if (burnAge > .05 + .8 * coarseNoise * coarseNoise) discard;
  bool isBackFace = !gl_FrontFacing;
  vec3 N = normalize(vNormal);
  if (isBackFace) N = -N;
  vec2 e = vec2(1.5 / 1400., 1.5 / 1960.);
  float hx = paperLuminance(vPage + vec2(e.x, 0)) - paperLuminance(vPage - vec2(e.x, 0));
  float hy = paperLuminance(vPage + vec2(0, e.y)) - paperLuminance(vPage - vec2(0, e.y));
  N = normalize(N + vec3(hx, -hy, 0.) * 1.1);
  vec3 L = normalize(vec3(-.55, .75, 1.)), V = normalize(vec3(0, 0, ${CAMERA_DISTANCE_IN_PAGE_WIDTHS}.) - vWorld);
  float shade = shadowLitFraction(), facing = max(dot(N, L), 0.), around = max((dot(N, L) + .45) / 1.45, 0.);
  vec3 col = pow(page.rgb, vec3(2.2));
  vec4 ink = texture(uInk, vPage);
  if (isBackFace) {
    col *= .86;
    ink.g *= .10;
  }

  float sinceRead = uTime - texture(uWhen, vPage).r;
  bool staysPlainInk = sinceRead < -900. || isBackFace;
  float heatDrift = fbm(vPage * vec2(46., 64.) + vec2(-uTime * 1.5, uTime * .8));
  float flameLick = vn(vPage * vec2(150., 210.) + vec2(uTime * 2.3, -uTime * 4.5));
  float elapsedAfterRead = max(sinceRead, 0.);
  int feelingMark = int(round(texelFetch(uInk, ivec2(vPage * vec2(textureSize(uInk, 0))), 0).r * 255. / ${INK_RED_CHANNEL_FEELING_STRIDE}.));
  int feelingIndex = max(feelingMark - 1, 0);
  float isKeyWord = feelingMark > 0 ? 1. : 0.;
  float preReadWarmup = exp(max(sinceRead, -9.) / .04);
  float ordinaryWordWarmth = sinceRead < 0. ? preReadWarmup : exp(-elapsedAfterRead / .24);
  float keyWordGlow = sinceRead < 0. ? preReadWarmup : .6 * exp(-elapsedAfterRead / .4) + .4 * exp(-elapsedAfterRead / 1.8);
  float coalBreath = .5 + .5 * sin(uTime * 2.6 + heatDrift * 5.);
  float smolderingCoals = sinceRead < 0. ? 0. : exp(-elapsedAfterRead / 9.) * smoothstep(0., .4, elapsedAfterRead) * (.30 + .16 * coalBreath + .30 * heatDrift);
  float strokeHeat = mix(ordinaryWordWarmth, keyWordGlow, isKeyWord);
  float strokeTemper = strokeHeat * (.80 + .42 * heatDrift + .16 * flameLick) + isKeyWord * smolderingCoals;
  float burnedIntoPaper = smoothstep(-.03, .30, sinceRead);
  if (staysPlainInk) strokeTemper = strokeHeat = burnedIntoPaper = smolderingCoals = 0.;

  float closeUpPaperFibres = .16 * (fbm(vWorld.xy * vec2(7., 16.) + 2.) - .5) + .10 * (vn(vWorld.xy * vec2(60., 9.)) - .5);
  col *= 1. + uClose * (closeUpPaperFibres + .08 * (vn(vWorld.yx * vec2(75., 8.)) - .5));
  float scorchedPaperBesideStroke = ink.b * mix(1., uScorch[feelingIndex], isKeyWord) * (mix(.16, .40, isKeyWord) * burnedIntoPaper + mix(.45, 1.2, isKeyWord) * strokeHeat) * (.7 + .6 * heatDrift);
  col *= mix(vec3(1.), vec3(.56, .30, .13), clamp(scorchedPaperBesideStroke, 0., .92));
  float inkCover = staysPlainInk ? ink.g : ink.g * mix(.60, 1., burnedIntoPaper);
  vec3 blackInk = mix(mix(vec3(.022, .012, .008), vec3(.04, .02, .01), fineNoise), vec3(.011, .006, .004), burnedIntoPaper);
  col = mix(col, blackInk, inkCover * (.985 - .10 * fineNoise * coarseNoise * (1. - uClose)));

  float toast = smoothstep(-.20, -.02, burnAge + .05 * (coarseNoise - .5)), ash = smoothstep(0., .05, burnAge);
  col = mix(col, col * vec3(.50, .27, .12), smoothstep(0., .6, toast));
  col = mix(col, vec3(.030, .017, .011), smoothstep(.45, .95, toast));
  col = mix(col, mix(vec3(.012), vec3(.09, .085, .08), coarseNoise * fineNoise), ash);

  float open = clamp(1. - vDeep, .18, 1.);
  vec3 lamp = vec3(1., .80, .56) * uKey * uFlicker, fill = vec3(.084, .109, .168), rim = vec3(.35, .19, .0875);
  float sun = mix(facing, around, .35) * mix(.12, 1., shade);
  float edge = max(dot(N, normalize(vec3(.8, -.3, .35))), 0.) * open;
  vec3 light = col * (lamp * sun + fill * (.6 + .4 * N.y) * open + rim * edge);
  light += col * vec3(1., .55, .25) * .30 * max(dot(-N, L), 0.) * open * (1. - ash);
  light += lamp * .018 * pow(max(dot(N, normalize(L + V)), 0.), 18.) * shade * (1. - ash);

  vec3 calm = mix(vec3(.10, .022, .006), vec3(.62, .15, .028), smoothstep(.15, 1.1, strokeTemper));
  vec3 ember = mix(uCold[feelingIndex], uWarm[feelingIndex], smoothstep(.10, .55, strokeTemper));
  ember = mix(ember, uHot[feelingIndex], smoothstep(.60, 1.3, strokeTemper));
  light = mix(light, mix(calm, ember, isKeyWord), ink.g * (1. - toast) * smoothstep(.02, mix(.40, .22, isKeyWord), strokeTemper));
  float spill = ink.b * (1. - ink.g) * (1. - toast) * (.62 + .4 * heatDrift) * mix(.32 * strokeHeat, .85 * strokeHeat + .4 * smolderingCoals, isKeyWord);
  vec3 tint = uWarm[feelingIndex];
  vec3 stain = mix(vec3(.82, .27, .05), .12 + .7 * tint / max(tint.r, max(tint.g, tint.b)), isKeyWord);
  light = mix(light, light * stain + mix(vec3(.06, .006, 0.), tint * .05, isKeyWord), clamp(spill, 0., .85));

  float gust = .6 + .8 * vn(vec2(vPage.x * 60. + uTime * 3., vPage.y * 84. - uTime * 5.));
  float vein = smoothstep(.045, 0., abs(fbm(vPage * vec2(34., 48.) + uTime * .12) - .48));
  vein *= exp(-max(burnAge, 0.) / .075) * step(0., burnAge);
  light += vec3(1., .30, .045) * exp(-pow((burnAge - .012) / .016, 2.)) * 9. * gust;
  light += vec3(1., .17, .018) * vein * 3.2 * gust;
  light += vec3(1., .42, .10) * exp(-max(-burnAge, 0.) / .06) * step(burnAge, 0.) * .55 * gust;
  o = vec4(light, 1.);
}`;
