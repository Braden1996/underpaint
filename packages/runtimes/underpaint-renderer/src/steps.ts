import { beside } from "./places.ts";
import { type Studio, stretch } from "./studio.ts";

/** What a step by shot has to know of a movie. */
interface Cuts {
  scenes: readonly { shots: readonly { start: number }[] }[];
}

/** What a step by key frame has to know of it. */
interface Marks {
  frames: readonly { key: { film: number } }[];
}

/** Seconds into a shot after which a step back goes to its beginning first, as on every player. */
const IN = 0.6;

/** The second at which the next shot begins, or the one before. */
const shotFrom = ({ scenes }: Cuts, time: number, way: 1 | -1): number | undefined => {
  const starts = scenes.flatMap(({ shots }) => shots.map(({ start }) => start));
  const at = starts.findLastIndex((start) => start <= time + 0.01);
  if (way > 0) return starts.at(at + 1 === starts.length ? starts.length : at + 1);
  const own = starts.at(at) ?? 0;
  return time - own > IN ? own : starts.at(Math.max(0, at - 1));
};

/** The second of the next key frame, or of the one before. */
const keyFrom = ({ frames }: Marks, time: number, way: 1 | -1): number | undefined => {
  const all = frames.map(({ key }) => key.film);
  return way > 0 ? all.find((film) => film > time + 0.01) : all.findLast((film) => film < time - 0.01);
};

type Stepper = Pick<Studio, "movie" | "windows" | "scope"> & {
  player: Pick<Studio["player"], "time" | "seek">;
};

/** What a window or the desk may step to: a scene that plays alone in a window is all there is in it. */
const within = ({ movie, player, windows, scope }: Stepper, second: number | undefined): number | undefined => {
  if (second === undefined || windows.length === 0) return second;
  const [from, to] = stretch(movie, scope, player.time);
  return second >= from && second < to ? second : undefined;
};

/**
 * One shot on, or one back, always. A film that plays goes on playing. In the window of a shot, a person or a thing the
 * next one of these comes into the window.
 */
export const stepShot = (studio: Stepper & Pick<Studio, "send">, way: 1 | -1): void => {
  const { movie, player, windows, send } = studio;
  const front = windows.at(-1);
  if (front && front.kind !== "scene" && front.kind !== "take") {
    const next = beside(movie, front, way);
    if (next) send({ type: "turn", place: next });
    return;
  }
  const second = within(studio, shotFrom(movie, player.time, way));
  if (second !== undefined) player.seek(second);
};

/** One key frame on, or one back. The film stops there, because a key frame is a moment. */
export const stepKey = (studio: Stepper & Pick<Studio, "seek">, way: 1 | -1): void => {
  const second = within(studio, keyFrom(studio.movie, studio.player.time, way));
  if (second !== undefined) studio.seek(second);
};
