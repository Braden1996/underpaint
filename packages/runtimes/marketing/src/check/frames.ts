const FILES: Readonly<Record<string, string>> = import.meta.glob<string>("../assets/frames/*.webp", {
  eager: true,
  import: "default",
  query: "?url",
});

function frame(scene: string, second: string): string {
  const address = FILES[`../assets/frames/${scene}-${second}.webp`];
  if (address === undefined) {
    throw new Error(`There is no frame of the ${scene} scene at ${second} s. scripts/frames.sh draws them.`);
  }
  return address;
}

/** The addresses of the frames of the two scenes, by the second of the film. */
export const FRAMES = {
  broken: (second: string): string => frame("broken", second),
  repaired: (second: string): string => frame("repaired", second),
};
