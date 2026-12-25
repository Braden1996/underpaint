import guides from "../assets/films/guides.mp4?url";
import { begin } from "../lib/begin.ts";
import { isStill, loadFilm, play } from "../lib/films.ts";

/** The film holds four versions of the same seconds, one under the other, so that they never drift apart. */
const HIGH = 402;
const WIDE = 960;
/** The second at which everybody stands on their mark. */
const STANDS = 5.2;

export type Version = "arms" | "blobs" | "blurred" | "detailed";
const ROWS: Readonly<Record<Version, number>> = { detailed: 0, arms: 1, blobs: 2, blurred: 3 };

type Draw = (paint: (version: Version, context: CanvasRenderingContext2D) => void) => void;

interface Reel {
  readonly video: HTMLVideoElement;
  readonly shown: Set<Draw>;
  /** Draws every frame until nobody looks any more. */
  readonly start: () => void;
}

let reel: Reel | undefined;

function open(): Reel {
  const video = document.createElement("video");
  video.muted = true;
  video.loop = true;
  video.playsInline = true;
  const shown = new Set<Draw>();
  const paint = (version: Version, context: CanvasRenderingContext2D): void => {
    const { width, height } = context.canvas;
    context.drawImage(video, 0, ROWS[version] * HIGH + 1, WIDE, HIGH - 2, 0, 0, width, height);
  };
  let isRunning = false;
  const frame = (): void => {
    isRunning = shown.size > 0 && video.readyState >= HTMLMediaElement.HAVE_CURRENT_DATA;
    if (isRunning) {
      for (const draw of shown) {
        draw(paint);
      }
      requestAnimationFrame(frame);
    }
  };
  const start = (): void => {
    if (!isRunning) {
      frame();
    }
  };
  video.addEventListener("loadeddata", () => {
    video.currentTime = STANDS;
    start();
  });
  begin(loadFilm(video, guides));
  return { video, shown, start };
}

/** Draws from the film for as long as this part of the page is near the screen. */
export function showReel(near: boolean, draw: Draw): void {
  reel ??= open();
  const { video, shown, start } = reel;
  if (near) {
    shown.add(draw);
  } else {
    shown.delete(draw);
  }
  if (shown.size === 0 || isStill()) {
    video.pause();
  } else {
    play(video);
  }
  start();
}
