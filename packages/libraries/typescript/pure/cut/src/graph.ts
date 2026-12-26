import type { Cut, Light, Look } from "./cut.ts";
import type { Placed } from "./place.ts";

/** Seconds in which a sound comes and goes at a cut, so that it does not click. */
const EDGE = 0.01;
/** How much of the light warmth moves from blue to red at most. */
const WARMTH = 0.15;
/** Grain of 1 in steps of brightness. */
const GRAIN = 24;
const SOUND = "aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo";

/** Files for ffmpeg, and what it does with them. */
export interface Graph {
  readonly inputs: readonly string[];
  readonly filter: string;
}

const short = (value: number): string => String(Number(value.toFixed(5)));

const lit = ([red, green, blue]: Light): string =>
  red === 1 && green === 1 && blue === 1
    ? ""
    : `,format=gbrp,colorchannelmixer=rr=${short(red)}:gg=${short(green)}:bb=${short(blue)}`;

/** One look for the whole film. The grain comes last, so nothing changes it. */
function looked({ contrast = 1, saturation = 1, warmth = 0, table, grain = 0 }: Look): string {
  const steps = [
    warmth === 0 ? "" : lit([1 + warmth * WARMTH, 1, 1 - warmth * WARMTH]).slice(1),
    table === undefined
      ? ""
      : `format=gbrp,lut3d=file='${table
          .replaceAll("\\", "/")
          .replaceAll(":", String.raw`\:`)
          .replaceAll("'", String.raw`'\''`)}'`,
    contrast === 1 && saturation === 1 ? "" : `eq=contrast=${short(contrast)}:saturation=${short(saturation)}`,
    grain === 0 ? "" : `format=yuv444p,noise=c0s=${Math.round(grain * GRAIN)}:c0f=t+u`,
  ].filter(Boolean);
  return ["", ...steps].join(",");
}

/** The pictures of the film. The last thing that it gives is called `v`. */
export function picturesOf({ plan }: Cut, film: readonly Placed[]): Graph {
  const [width, height] = plan.size;
  const pieces = film.flatMap((one) => one.pieces);
  const fitted = `scale=${width}:${height}:force_original_aspect_ratio=increase:flags=lanczos,crop=${width}:${height},setsar=1`;
  const chains = pieces.map(
    ({ first, count, light }, index) =>
      `[${index}:v]fps=${short(plan.rate)},trim=start_frame=${first}:end_frame=${first + count},setpts=PTS-STARTPTS,${fitted}${lit(light)},format=yuv444p[p${index}];`,
  );
  const all = pieces.map((_, index) => `[p${index}]`).join("");
  return {
    inputs: pieces.map(({ file }) => file),
    filter: `${chains.join("")}${all}concat=n=${pieces.length}${looked(plan.look ?? {})}[v]`,
  };
}

/** The sound of the film, before it is made as loud as it should be. The last thing that it gives is called `a`. */
export function soundOf({ plan }: Cut, film: readonly Placed[], heard: (file: string) => boolean): Graph {
  const whole = film.reduce((sum, { count }) => sum + count, 0) / plan.rate;
  const one = `[voice]`;
  const recording = `${SOUND},apad,atrim=end=${short(whole)}`;
  if (plan.sound !== undefined && plan.under === undefined) {
    return { inputs: [plan.sound], filter: `[0:a]${recording}[a]` };
  }
  const inputs: string[] = [];
  const chains = film.map(({ clip, first, count }, index) => {
    const long = count / plan.rate;
    const edges = `afade=t=in:d=${EDGE},afade=t=out:st=${short(Math.max(0, long - EDGE))}:d=${EDGE}`;
    if (!heard(clip.file)) {
      return `anullsrc=r=48000:cl=stereo,atrim=end=${short(long)}[s${index}];`;
    }
    inputs.push(clip.file);
    const from = first / plan.rate;
    return `[${inputs.length - 1}:a]${SOUND},atrim=start=${short(from)}:end=${short(from + long)},asetpts=PTS-STARTPTS,apad,atrim=end=${short(long)},volume=${short(clip.louder)}dB,${edges}[s${index}];`;
  });
  const joined = `${chains.join("")}${film.map((_, index) => `[s${index}]`).join("")}concat=n=${film.length}:v=0:a=1`;
  if (plan.sound === undefined || plan.under === undefined) {
    return { inputs, filter: `${joined}[a]` };
  }
  const voice = `;[${inputs.length}:a]${recording}${one}`;
  inputs.push(plan.sound);
  return {
    inputs,
    filter: `${joined},volume=${short(plan.under)}dB[under]${voice};${one}[under]amix=inputs=2:normalize=0[a]`,
  };
}
