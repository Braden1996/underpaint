export interface Film {
  readonly path: string;
  readonly width: number;
  readonly height: number;
  /** Pictures in a second, as ffmpeg writes it, such as `24000/1001`. */
  readonly rate: string;
}

interface Plan {
  /** The second of the overlay at which the film starts. */
  readonly from: number;
  /** Seconds of which a PNG is written, in place of the film. */
  readonly stills: readonly number[];
  readonly output: string;
}

type Draw = (picture: number, pixels: Uint8Array, time: number) => Promise<Uint8Array>;

const QUIET = ["-v", "error", "-nostdin"];

const secondsOf = (rate: string): number => {
  const [top = 24, under = 1] = rate.split("/").map(Number);
  return under / top;
};

async function ended(program: string, child: { readonly exited: Promise<number> }): Promise<void> {
  const code = await child.exited;
  if (code !== 0) {
    throw new Error(`${program} stopped with ${code}`);
  }
}

/** Asks a film how many pictures it has in a second. */
export async function filmOf(path: string, width: number, height: number): Promise<Film> {
  const child = Bun.spawn(
    [
      "ffprobe",
      "-v",
      "error",
      "-select_streams",
      "v:0",
      "-show_entries",
      "stream=r_frame_rate",
      "-of",
      "csv=p=0",
      path,
    ],
    { stderr: "inherit" },
  );
  const rate = (await new Response(child.stdout).text()).trim().replace(/,$/u, "");
  await ended("ffprobe", child);
  return { path, width, height, rate };
}

/** The pictures of a film one after the other, each four bytes for a pixel, without keeping more than one. */
async function* pictures({ path, width, height, rate }: Film, limit: readonly string[]): AsyncGenerator<Uint8Array> {
  const cover = `scale=${width}:${height}:force_original_aspect_ratio=increase:flags=lanczos:in_color_matrix=bt709,crop=${width}:${height}`;
  const child = Bun.spawn(
    [
      "ffmpeg",
      ...QUIET,
      "-i",
      path,
      "-an",
      "-vf",
      cover,
      "-r",
      rate,
      ...limit,
      "-pix_fmt",
      "rgba",
      "-f",
      "rawvideo",
      "-",
    ],
    { stderr: "inherit" },
  );
  const size = width * height * 4;
  let picture = new Uint8Array(size);
  let filled = 0;
  try {
    for await (const chunk of child.stdout) {
      let read = 0;
      while (read < chunk.length) {
        const part = chunk.subarray(read, read + size - filled);
        picture.set(part, filled);
        filled += part.length;
        read += part.length;
        if (filled === size) {
          yield picture;
          picture = new Uint8Array(size);
          filled = 0;
        }
      }
    }
    await ended("ffmpeg", child);
  } finally {
    child.kill();
  }
}

/** Starts an ffmpeg that takes pictures as the page gives them: from the bottom up. */
const encoder = ({ width, height, rate }: Film, rest: readonly string[]): Bun.Subprocess<"pipe", "ignore", "inherit"> =>
  Bun.spawn(
    [
      "ffmpeg",
      "-y",
      "-v",
      "error",
      "-f",
      "rawvideo",
      "-pix_fmt",
      "rgba",
      "-s",
      `${width}x${height}`,
      "-r",
      rate,
      "-i",
      "-",
      ...rest,
    ],
    { stdin: "pipe", stdout: "ignore", stderr: "inherit" },
  );

/** Draws every picture of a film and writes them with the sound of the film, or writes some of them as stills. */
export async function writeFilm(film: Film, { from, stills, output }: Plan, draw: Draw): Promise<void> {
  const long = secondsOf(film.rate);
  const wanted = new Map(stills.map((second) => [Math.round((second - from) / long), second]));
  const colour = "vflip,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p";
  const marks = ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"];
  const sound = ["-map", "0:v", "-map", "1:a?", "-c:a", "copy"];
  const video = ["-c:v", "libx264", "-crf", "14", "-preset", "slow", "-movflags", "+faststart"];
  const whole =
    wanted.size > 0 ? undefined : encoder(film, ["-i", film.path, ...sound, "-vf", colour, ...marks, ...video, output]);
  const limit = wanted.size > 0 ? ["-frames:v", String(Math.max(...wanted.keys()) + 1)] : [];
  let picture = 0;
  for await (const pixels of pictures(film, limit)) {
    const second = wanted.get(picture);
    if (whole !== undefined || second !== undefined) {
      const made = await draw(picture, pixels, from + picture * long);
      const child =
        whole ?? encoder(film, ["-vf", "vflip", "-frames:v", "1", output.replace(/(?=\.\w+$)/u, `-${second}`)]);
      await child.stdin.write(made);
      await child.stdin.flush();
      if (whole === undefined) {
        await child.stdin.end();
        await ended("ffmpeg", child);
      }
    }
    picture += 1;
  }
  if (whole !== undefined) {
    await whole.stdin.end();
    await ended("ffmpeg", whole);
  }
}
