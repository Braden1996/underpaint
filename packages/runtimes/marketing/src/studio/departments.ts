import { SETUPS } from "./setups.ts";

/** Something that the big screen can show for a department. */
export interface Take {
  readonly name: string;
  readonly picture: string;
  readonly film?: string;
  /** What stands at the foot of the screen, as on a camera report. */
  readonly report?: readonly (readonly [name: string, value: string])[];
}

export interface Department {
  readonly id: string;
  readonly name: string;
  readonly text: string;
  readonly takes: readonly Take[];
}

/** Every department works on the same street, so each of them shows it. */
export const DEPARTMENTS: readonly Department[] = [
  {
    id: "camera",
    name: "Camera",
    text: "Block it once, then cover it like a crew with no overtime. Real focal lengths, cranes, dollies, handheld, dolly zooms, or a flight path of your own.",
    takes: SETUPS.map(({ id, name, lens, frame, rig }) => ({
      name,
      picture: `${id}.webp`,
      film: `${id}.mp4`,
      report: [
        ["Lens", lens],
        ["Frame", frame],
        ["Rig", rig],
      ],
    })),
  },
  {
    id: "light",
    name: "Lighting",
    text: "Set the hour, the sun and the haze. Hang lamps that throw real shadows.",
    takes: [
      { name: "Golden", picture: "golden.webp" },
      { name: "Midday", picture: "day.webp" },
      { name: "Dusk", picture: "dusk.webp" },
      { name: "Night", picture: "night.webp" },
    ],
  },
  {
    id: "set",
    name: "Art department",
    text: "Block the set in grey, then dress it. Every plank stays where it is from one shot to the next.",
    takes: [
      { name: "Dressed", picture: "dressed.webp" },
      { name: "Blockout", picture: "blockout.webp" },
    ],
  },
  {
    id: "blocking",
    name: "Blocking",
    text: "Marks, eyelines and entrances, seen from above. People walk as people do, in nine recorded manners.",
    takes: [{ name: "From above", picture: "above.webp" }],
  },
  {
    id: "board",
    name: "Storyboard",
    text: "Drawn from the scene itself, so a board never falls behind. Change a shot and its frame changes.",
    takes: [{ name: "Nine frames", picture: "board.webp" }],
  },
  {
    id: "sound",
    name: "Sound",
    text: "28 stand-in voices and 42 effects, cut to picture. You hear whether a scene plays before you pay for it.",
    takes: [{ name: "Scene with sound", picture: "sound.webp", film: "sound.mp4" }],
  },
];
