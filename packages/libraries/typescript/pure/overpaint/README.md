# Overpaint

What lies over a finished film, written as code. This package is the description and its check. It draws nothing, so it runs anywhere and answers at once.

```ts
import { captions, letter, type Overlay, overlay, panel, said, title } from "@underpaint/overpaint";

import voice from "./voice.json"; // underpaint words take.mp3 script.txt --json

const { words } = voice;

const film: Overlay = overlay(
  { size: [1920, 804], seconds: 21.7, cuts: [11] },
  title("Nevada", { under: "First light", at: 0.5, until: 2.5 }),
  captions(words, { falls: "danger" }),
  panel("barn.ts", {
    width: 940,
    place: "middle left",
    code: [{ at: 3, lines: ['red.at(0).stand("mark", { right: 1.4 });'] }],
    foot: [{ at: said(words, "too close").end, tone: "error", says: "The wall hits Red", about: "1.4" }],
    until: 9,
  }),
  letter(["Stand on the mark.", "Burn this."], { at: 11, voice: words, paper: "old", ending: "burn" }),
);

export default film;
```

| Layer      | What it is                                                                                                                        |
| ---------- | --------------------------------------------------------------------------------------------------------------------------------- |
| `captions` | What is said, on pages that end with a sentence. Quiet lines on a wide film, and words that light up with the voice on a tall one |
| `title`    | A place, a time or a person                                                                                                       |
| `note`     | One true sentence that the voice leaves out                                                                                       |
| `panel`    | A file behind glass, and a foot in which a check answers                                                                          |
| `letter`   | A page that is read word by word, and then put away, burned, thrown, or flown through                                             |
| `own`      | Anything else, on a canvas of your own. It comes from `@underpaint/overpaint-stage`                                               |

A feeling (`danger`, `anger`, `love`, `sorrow`, `gain`, `name`) gives a word its colour. One or two in a film are enough.

## The check

`overpaint check film.ts` prints what is wrong and how to mend it, in the same form as `underpaint check`. `--json` is for programs.

| Rule             | What it finds                                                                       |
| ---------------- | ----------------------------------------------------------------------------------- |
| `cut-word`       | A cut falls on a word. It names the nearest pause                                   |
| `doubtful-word`  | The aligner was not sure when a word is said                                        |
| `not-said`       | A feeling, or the word of an ending, that the recording or the letter does not have |
| `too-fast`       | Nobody can read it in that time                                                     |
| `flash`          | It comes or goes just beside a cut                                                  |
| `covers`         | Two layers stand on the same place at the same time                                 |
| `out-of-picture` | It leaves the picture, or stands where a phone or a player covers it                |
| `too-long`       | A line is wider than its panel, or a word than a caption                            |
| `about-nothing`  | The foot speaks about code that is not there at that second                         |
| `never-up`       | It ends before it starts                                                            |
| `after-film`     | It goes on when the film has ended                                                  |
| `out-of-order`   | The steps of a panel are not in the order in which they happen                      |

The check knows no typefaces, so the width of lettering is an estimate. Look at a still before you render.
