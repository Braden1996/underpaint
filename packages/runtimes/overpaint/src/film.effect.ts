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
  readonly output: string;
}

/** Gives one picture of the film to the page, and gets it back with the overlay on it. */
export type Draw = (picture: number, pixels: Uint8Array, time: number) => Promise<Uint8Array>;

const QUIET = ["-v", "error", "-nostdin"];

/** Every player reads the colours of a film with these marks in the same way. */
export const COLOUR = "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p";
export const MARKS: readonly string[] = ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"];

const secondsOf = (rate: string): number => {
  const [top = 24, under = 1] = rate.split("/").map(Number);
  return under / top;
};

/** Waits for a program, and fails when it did. */
export async function ended(program: string, child: { readonly exited: Promise<number> }): Promise<void> {
  const code = await child.exited;
  if (code !== 0) {
    throw new Error(`${program} stopped with ${code}`);
  }
}

/** Asks a film how many pictures it has in a second. */
export async function filmOf(path: string, [width, height]: readonly [number, number]): Promise<Film> {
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
async function* pictures(
  { path, width, height, rate }: Film,
  at: number,
  limit: readonly string[],
): AsyncGenerator<Uint8Array, undefined> {
  const cover = `scale=${width}:${height}:force_original_aspect_ratio=increase:flags=lanczos:in_color_matrix=bt709,crop=${width}:${height}`;
  const child = Bun.spawn(
    [
      "ffmpeg",
      ...QUIET,
      "-ss",
      String(at),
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
    return undefined;
  } finally {
    child.kill();
  }
}

/** Starts an ffmpeg that takes pictures as they are drawn, four bytes for each pixel. */
export const encoder = (
  { width, height, rate }: Omit<Film, "path">,
  rest: readonly string[],
): Bun.Subprocess<"pipe", "ignore", "inherit"> =>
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

/** Draws the picture of one second of the overlay, and writes it as a PNG. */
export async function writeStill(
  film: Film,
  { from, second, output }: Plan & { readonly second: number },
  draw: Draw,
): Promise<void> {
  // Half a picture earlier, so that the one that begins at this second is the first that ffmpeg gives.
  const start = Math.max(0, second - from - secondsOf(film.rate) / 2);
  const one = pictures(film, start, ["-frames:v", "1"]);
  const { value: pixels } = await one.next();
  await one.return(undefined);
  if (pixels === undefined) {
    throw new Error(`${film.path} has no picture at ${second - from} s`);
  }
  const made = await draw(0, pixels, second);
  const child = encoder(film, ["-vf", "vflip", "-frames:v", "1", output]);
  await child.stdin.write(made);
  await child.stdin.end();
  await ended("ffmpeg", child);
}

/** Draws every picture of a film, and writes them with the sound of the film. */
export async function writeFilm(film: Film, { from, output }: Plan, draw: Draw): Promise<void> {
  const long = secondsOf(film.rate);
  const sound = ["-map", "0:v", "-map", "1:a?", "-c:a", "copy"];
  const video = ["-c:v", "libx264", "-crf", "14", "-preset", "slow", "-movflags", "+faststart"];
  const child = encoder(film, ["-i", film.path, ...sound, "-vf", `vflip,${COLOUR}`, ...MARKS, ...video, output]);
  try {
    let picture = 0;
    for await (const pixels of pictures(film, 0, [])) {
      await child.stdin.write(await draw(picture, pixels, from + picture * long));
      await child.stdin.flush();
      picture += 1;
    }
    await child.stdin.end();
    await ended("ffmpeg", child);
  } finally {
    // It waits for pictures for ever when the page has failed.
    child.kill();
  }
}
