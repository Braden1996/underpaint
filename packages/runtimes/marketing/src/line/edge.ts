import wave from "../assets/line/wave.png?url";
import { loadPicture } from "../lib/pane.ts";
import { clamp } from "../lib/share.ts";

/** How many places down a picture the edge is worked out at. */
const PLACES = 56;

/** How bright the picture of the wobble is anywhere, from 0 to 1. */
type Wobble = (x: number, y: number) => number;

async function read(): Promise<Wobble> {
  const picture = await loadPicture(wave);
  const canvas = document.createElement("canvas");
  const [wide, high] = [picture.naturalWidth, picture.naturalHeight];
  [canvas.width, canvas.height] = [wide, high];
  const pen = canvas.getContext("2d", { willReadFrequently: true });
  if (pen === null) {
    return () => 0.5;
  }
  pen.drawImage(picture, 0, 0);
  const { data } = pen.getImageData(0, 0, wide, high);
  const dot = (x: number, y: number): number =>
    (data.at((clamp(y, 0, high - 1) * wide + clamp(x, 0, wide - 1)) * 4) ?? 128) / 255;
  return (x, y) => {
    const [across, down] = [clamp(x) * wide - 0.5, clamp(y) * high - 0.5];
    const [left, top] = [Math.floor(across), Math.floor(down)];
    const [right, low] = [across - left, down - top];
    const upper = dot(left, top) * (1 - right) + dot(left + 1, top) * right;
    const lower = dot(left, top + 1) * (1 - right) + dot(left + 1, top + 1) * right;
    return upper * (1 - low) + lower * low;
  };
}

let loaded: Promise<Wobble> | undefined;

/** The wobble of the line of light, to cut a picture of the page along it. It is the same as in `line.ts`. */
export async function loadWobble(): Promise<Wobble> {
  loaded ??= read();
  return loaded;
}

/** The part of a picture that the line has passed, as a `clip-path`. `front` and `time` are the numbers that the line is drawn with. */
export function passed(wobble: Wobble, front: number, time: number): string {
  const edge: string[] = [];
  for (let place = 0; place <= PLACES; place += 1) {
    const y = place / PLACES;
    const sway = 0.16 * Math.sin(y * 9 + time * 1.7) + 0.1 * Math.sin(y * 23 - time * 2.6);
    let x = front;
    // The wobble depends on the place that it moves, so the place is guessed three times, nearer each time.
    for (let guess = 0; guess < 3; guess += 1) {
      x = front - 0.1 * (y - 0.5) - 0.022 * ((wobble(x, y) - 0.5) * 8 + sway);
    }
    edge.push(`${(x * 100).toFixed(2)}% ${(y * 100).toFixed(2)}%`);
  }
  return `polygon(-30% 0%, ${edge.join(", ")}, -30% 100%)`;
}
