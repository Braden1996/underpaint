/** The three films that are made from one move. */
export type TakeName = "library" | "space" | "west";

export interface Take {
  readonly name: TakeName;
  readonly label: string;
  /** What the picture shows. */
  readonly alt: string;
  /** What the model is told, with who Red and Blue stand in for. */
  readonly words: readonly [string, string, string];
}

export const TAKES: readonly Take[] = [
  {
    name: "west",
    label: "Stable",
    alt: "A sheriff in a stable, where Red stood. A young rider waits at the left, where Blue stood.",
    words: [
      "a sheriff",
      "a rider",
      "The sheriff comes in from the dark, stops by the lamp and looks at us, tired and watchful.",
    ],
  },
  {
    name: "space",
    label: "Engine room",
    alt: "An engineer in an orange suit, where Red stood. An officer waits at the left, where Blue stood.",
    words: [
      "an engineer",
      "an officer",
      "The engineer comes in through the airlock, stops by the lamp and looks at us, dry and exhausted.",
    ],
  },
  {
    name: "library",
    label: "Library",
    alt: "A widow in a library, where Red stood. A detective waits at the left, where Blue stood.",
    words: [
      "a widow",
      "a detective",
      "The widow comes in out of the storm, stops by the lamp and looks at us with the start of a private smile.",
    ],
  },
];

const FILES: Readonly<Record<string, string>> = import.meta.glob<string>("../assets/takes/*.webp", {
  eager: true,
  import: "default",
  query: "?url",
});

/** The address of a picture in `assets/takes`. */
export function picture(name: string): string {
  const address = FILES[`../assets/takes/${name}.webp`];
  if (address === undefined) {
    throw new Error(`There is no picture named ${name}`);
  }
  return address;
}
