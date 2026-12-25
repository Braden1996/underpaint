const FILMS: Readonly<Record<string, string>> = import.meta.glob<string>("../assets/checks/*.mp4", {
  eager: true,
  import: "default",
  query: "?url",
});
const PICTURES: Readonly<Record<string, string>> = import.meta.glob<string>("../assets/checks/*.webp", {
  eager: true,
  import: "default",
  query: "?url",
});

export interface Clip {
  readonly film: string;
  /** Its first frame. */
  readonly picture: string;
}

/** A film that `scripts/studio.sh` drew of a rule: with the fault, or without it. */
export function clipOf(rule: string, isBroken: boolean): Clip {
  const name = `../assets/checks/${rule}${isBroken ? "-broken" : ""}`;
  const [film, picture] = [FILMS[`${name}.mp4`], PICTURES[`${name}.webp`]];
  if (film === undefined || picture === undefined) {
    throw new Error(`There is no film of ${name}. Run scripts/studio.sh`);
  }
  return { film, picture };
}
