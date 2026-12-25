const FILES: Readonly<Record<string, string>> = import.meta.glob<string>("../assets/recordings/*", {
  eager: true,
  import: "default",
  query: "?url",
});

/** The address of a recording that `scripts/takes.sh` made, or of its first picture. */
function recorded(name: string): string {
  const address = FILES[`../assets/recordings/${name}`];
  if (address === undefined) {
    throw new Error(`There is no ${name}. Run scripts/takes.sh`);
  }
  return address;
}

const take = (id: string, name: string, about: string) => ({
  id,
  name,
  about,
  wide: { film: recorded(`${id}.mp4`), picture: recorded(`${id}.webp`) },
  tall: { film: recorded(`${id}-tall.mp4`), picture: recorded(`${id}-tall.webp`) },
});

/** Recordings of the desk at work. All of them begin and end with the same picture. */
export const TAKES = [
  take(
    "play-a-scene",
    "Play a scene",
    "The desk: somebody presses a scene in the timeline, and it plays on the stage.",
  ),
  take(
    "walk-round",
    "Walk the stage",
    "The desk: the view goes round the stage while the camera of the shot stays in a corner.",
  ),
  take("storyboard", "Read the board", "The desk: the storyboard, with every shot of three scenes."),
];
