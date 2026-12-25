const FILES: Readonly<Record<string, string>> = import.meta.glob<string>("../assets/frames/*.webp", {
  eager: true,
  import: "default",
  query: "?url",
});

/** The address of a frame of the broken scene or of the repaired one, by the second of the film. */
export function frameOf(scene: "broken" | "repaired", second: string): string {
  const address = FILES[`../assets/frames/${scene}-${second}.webp`];
  if (address === undefined) {
    throw new Error(`There is no frame of the ${scene} scene at ${second} s. scripts/frames.sh draws them.`);
  }
  return address;
}
