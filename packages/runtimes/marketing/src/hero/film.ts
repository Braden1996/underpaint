import large from "../assets/films/opening.mp4?url";
import small from "../assets/films/opening-small.mp4?url";
import { begin } from "../lib/begin.ts";
import { loadFilm, play } from "../lib/films.ts";

/** The width of the picture in the larger file. */
const WIDE = 1280;
/** Where the film happens, by its second: across and down, as shares of the picture. The largest piece of glass goes there. */
const ACTION: readonly (readonly [second: number, across: number, down: number])[] = [
  [0, 0.42, 0.42],
  [0.9, 0.52, 0.52],
  [1.8, 0.55, 0.5],
  [3.9, 0.55, 0.5],
  [4.2, 0.47, 0.5],
  [7.6, 0.46, 0.5],
  [8.4, 0.54, 0.5],
  [10.4, 0.56, 0.46],
  [13, 0.47, 0.5],
  [17.4, 0.42, 0.48],
];

/** Where the film happens at a second of it. */
export function actionAt(second: number): readonly [number, number] {
  const after = Math.max(
    1,
    ACTION.findIndex(([at]) => at > second),
  );
  const [from, to] = [ACTION.at(after - 1), ACTION.at(after)];
  if (from === undefined || to === undefined) {
    return [0.5, 0.5];
  }
  const share = Math.min(1, Math.max(0, (second - from[0]) / (to[0] - from[0])));
  return [from[1] + (to[1] - from[1]) * share, from[2] + (to[2] - from[2]) * share];
}

/** The film of the opening, in the size that this screen can show. */
export function openFilm(width: number): HTMLVideoElement {
  const video = document.createElement("video");
  video.muted = true;
  video.loop = true;
  video.playsInline = true;
  begin(
    loadFilm(video, width * devicePixelRatio > WIDE * 0.8 ? large : small).then(() => {
      play(video);
    }),
  );
  return video;
}
