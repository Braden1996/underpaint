# The soundtrack

A video model gives every take a sound of its own, and put together they are five pieces of music in five rooms. A soundtrack is the sound of the whole film as one plan: what touches what, where that is, who speaks, and one piece of music. This package
is the plan, its check and the mix. It opens no file: the program `underpaint-soundtrack` does, in `packages/runtimes/soundtrack`.

```ts
import { contactsOf, soundtrack } from "@underpaint/soundtrack";

import log from "./night.impacts.json";

export default soundtrack({
  idea: "Everything is far away until the door falls",
  seconds: 14,
  takes: [{ file: "takes/one.effects.wav", at: 0, until: 6.2 }],
  places: [{ name: "hall", from: 0, size: [3, 3.2, 40], walls: "wood", floor: "carpet", bed: "sounds/hall.wav" }],
  contacts: contactsOf(log, { ground: "carpet" }),
  recordings: [
    { file: "sounds/boots.wav", kind: "step", of: ["leather", "carpet"], hits: [0.21, 0.9, 1.62, 2.3] },
    { file: "sounds/slab.wav", kind: "hit", of: ["stone"], mass: 40, hits: [0.05] },
  ],
  score: { file: "score.mp3", key: "C minor", tempo: 98, first: 0.33, lands: [6.2, 11] },
  voices: { ada: "a dry, low voice", ben: "a young man, quick" },
  lines: [{ who: "ben", words: "Behind us!", file: "voices/behind.mp3", at: 3, side: -0.3, far: 2 }],
  cues: [{ file: "sounds/steam.wav", at: 8, until: 10, why: "the pipe on the left has burst" }],
  silences: [[10.4, 10.95]],
});
```

- **`takes`** are the steps, hits and noises that the video model gave to each take, parted from its music and its voices: `{ file, at, from, until }`, with the seconds of the cut. Where one plays, no contact is made a second time, not even a large one: added weight was heard as loud noises that do not belong there. All takes are brought to one strength, and `louder` moves one.
- **`contacts`** come from the physics of the scene or from steps and hits that were found in the takes. `contactsOf` reads the log that `underpaint impacts <scene> --json` writes, or a list. A `measured` time counts more than the planned `time`. `film` turns
  the seconds of a scene into those of the film.
- **A recording is chosen and then changed.** The mix takes the one whose materials, weight and speed are nearest, and never the same hit twice in a row. It parts the blow from the ringing: a heavier thing rings lower and longer, and a faster one has
  a sharper blow. What breaks throws off pieces.
- **A place gives everything its echo**, from its size and its walls. Steps stay nearly dry, because in a small hard room an echo turns them into knocking.
- **Beats fall on the picture.** The music is stretched by a few percent between the moments in `lands`, and its key stays.
- **Voices are never pushed down.** Everything else makes room while somebody speaks.
- The same plan gives the same bytes.

`underpaint-soundtrack check night.sound.ts` reads the files and mixes nothing. `underpaint-soundtrack render night.sound.ts night.wav --tracks tracks` mixes them and writes each track as well. 32 seconds with 188 contacts took 40 seconds on one slow core. The [cut](../cut/README.md) takes the
file as its `sound`.

## The check

| Rule             | What it finds                                                                                |
| ---------------- | -------------------------------------------------------------------------------------------- |
| `no-place`       | The film begins nowhere, or the places are not in order                                      |
| `no-recording`   | Something is seen to hit, and nothing is there to be heard                                   |
| `other-material` | The nearest recording is of another kind of material: a stone that would sound like cloth    |
| `same-again`     | Many of the same steps or hits, and fewer than three recordings of them                      |
| `no-voice`       | Somebody speaks and nobody has chosen a voice                                                |
| `no-line`        | A line without a recording                                                                   |
| `broken-line`    | A line that goes on after the film                                                           |
| `talk-over`      | A line that runs into the next one, or into a silence                                        |
| `no-cause`       | A sound for which nothing is seen                                                            |
| `bent-music`     | The music is stretched by more than 8 % to land. It names a moment that would do             |
| `past-end`       | The music or a take is shorter than what is asked of it, or a sound begins after the film    |
| `no-quiet`       | Nothing is quiet before any large hit. It names the `silences` for it                        |
| `too-many`       | More than five kinds of sound at once, or two takes. All steps are one kind                  |
| `deep-music`     | After the mix: a phone plays the music more than 15 dB softer, because it is nearly all bass |
| `thin`           | After the mix: a phone plays everything but the voices more than 9 dB softer                 |
| `flat`           | After the mix: the loudness of the film moves by less than 6 LU                              |
| `hidden-voice`   | After the mix: a voice is less than 4 dB over everything else                                |

Nothing here can say whether it sounds good. The limits are set on one film of 32 seconds, by measurement, and a person has to listen.
