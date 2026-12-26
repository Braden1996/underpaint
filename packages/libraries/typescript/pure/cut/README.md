# The cut

A video model gives takes of a few seconds. A cut makes one film of them: joined to the picture, mended, in one light and one look, with one sound. This package is the description and its check. It opens no file: the program `underpaint-cut` does, in `packages/runtimes/cut`.

```ts
import { clip, cut, type Cut, mend } from "@underpaint/cut";

import voice from "./voice.json";

const night: Cut = cut(
  {
    size: [1280, 720],
    rate: 24,
    sound: "voice.wav", // one recording for the whole film
    under: -14, // the takes are heard softly beneath it
    voice: voice.words,
    look: { contrast: 1.05, warmth: 0.2, grain: 0.2 },
  },
  clip("takes/night-1.mp4", { until: 6 }),
  clip("takes/night-2.mp4", { goesOn: true, light: [1.04, 1, 0.96] }),
  clip("takes/door-1.mp4", { from: 0.5, mends: [mend("takes/hand.mp4", { at: 2, until: 3.5 })] }),
);

export default night;
```

- **`goesOn`** is for a take that was made from the last picture of the one before. That picture is shown once.
- **`mend`** puts better pictures in the place of a bad piece, and the sound of the take goes on. So one bad second does not cost a whole take.
- **`light`** and **`louder`** bring a take nearer to those beside it. The check says the numbers.
- **`look`** lies over everything, and grain comes last. That hides the seams between takes better than a look for each of them. `table` is a .cube file of a grading program.
- Without `sound` each take brings its own, which is hardly ever one film. The [soundtrack](../soundtrack/README.md) makes one for all of it. The film is as loud as the web plays it, -14 LUFS, or as `loudness` says.

`underpaint-cut check night.ts` watches the takes, which takes about a second for each of them. `underpaint-cut joins night.ts joins.png` draws the pictures beside every join: look at them. `underpaint-cut render night.ts night.mp4` makes the film, and
an [overlay](../overpaint/README.md) can lie over it. The check prints the `cuts` and the length that the overlay wants. All paths are from the folder of the file.

## The check

| Rule          | What it finds                                                                                                                       |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `leap`        | A take goes on, or a mended piece begins, and the picture is another one                                                            |
| `shown-twice` | A take begins with the last picture of the one before, and nobody said `goesOn`                                                     |
| `other-light` | The colours change in the middle of a movement, or a clip is darker or warmer than those on both sides. It names the `light` for it |
| `loud-jump`   | The sound is more than 6 dB louder or softer than just before the cut. It names the `louder` for it                                 |
| `own-sounds`  | Two or more takes play the sounds that the model gave them. A [soundtrack](../soundtrack/README.md) is one for the whole film       |
| `cut-word`    | A cut falls on a word. That is an error when every take brings its own sound                                                        |
| `past-end`    | The film wants a piece that a take does not have, or two repairs want the same one                                                  |
| `small`       | A take grows to more than one and a half times its size                                                                             |
| `not-there`   | A file that cannot be read                                                                                                          |

It compares small pictures, so it does not see that a face or a coat has changed. The limits come from films with faults that we put there, and not yet from paid takes.
