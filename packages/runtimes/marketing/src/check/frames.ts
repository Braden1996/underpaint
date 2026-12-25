const FILES: Readonly<Record<string, string>> = import.meta.glob<string>("../assets/frames/*.webp", {
  eager: true,
  import: "default",
  query: "?url",
});

/** The same frame as a person sees it, and as the video model does. */
export interface Frame {
  readonly detailed: string;
  readonly blobs: string;
}

function file(scene: string, second: string): string {
  const address = FILES[`../assets/frames/${scene}-${second}.webp`];
  if (address === undefined) {
    throw new Error(`There is no frame of the ${scene} scene at ${second} s. scripts/frames.sh draws them.`);
  }
  return address;
}

const frame = (scene: string, second: string): Frame => ({
  detailed: file(scene, second),
  blobs: file(scene, `${second}-blobs`),
});

/** The addresses of the frames of the two scenes, by the second of the film. */
export const FRAMES = {
  broken: (second: string): Frame => frame("broken", second),
  repaired: (second: string): Frame => frame("repaired", second),
};
