# Overpaint

What lies over a finished film, written as code, and the film itself when it is made of [several takes](#a-film-made-of-takes). This package is the description and its check. It draws nothing, so it runs anywhere and answers at once.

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

## A film made of takes

A video model gives takes of a few seconds. A cut makes one film of them: joined to the picture, mended, in one light and one look, with one sound. Import it from `@underpaint/overpaint/cut`.

```ts
import { clip, cut, type Cut, mend } from "@underpaint/overpaint/cut";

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
- Without `sound` each take brings its own. The film is as loud as the web plays it, -14 LUFS, or as `loudness` says.

`overpaint check night.ts` watches the takes, which takes about a second for each of them. `overpaint joins night.ts joins.png` draws the pictures beside every join: look at them. `overpaint render night.ts night.mp4` makes the film, and
an overlay can lie over it. The check prints the `cuts` and the length that the overlay wants. All paths are from the folder of the file.

| Rule          | What it finds                                                                                                                       |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `leap`        | A take goes on, or a mended piece begins, and the picture is another one                                                            |
| `shown-twice` | A take begins with the last picture of the one before, and nobody said `goesOn`                                                     |
| `other-light` | The colours change in the middle of a movement, or a clip is darker or warmer than those on both sides. It names the `light` for it |
| `loud-jump`   | The sound is more than 6 dB louder or softer than just before the cut. It names the `louder` for it                                 |
| `cut-word`    | A cut falls on a word. That is an error when every take brings its own sound                                                        |
| `past-end`    | The film wants a piece that a take does not have, or two repairs want the same one                                                  |
| `small`       | A take grows to more than one and a half times its size                                                                             |
| `not-there`   | A file that cannot be read                                                                                                          |

It compares small pictures, so it does not see that a face or a coat has changed. The limits come from films with faults that we put there, and not yet from paid takes.

## A recording of a page

A take films a page that somebody uses, in a window on a backdrop: the cursor moves as a hand does, the camera goes to what matters and back, and what moves fast is blurred as in a film. It is written against the real page, so a recording is never older than the app. Import it from `@underpaint/overpaint/take`.

```ts
import { button, css, look, press, rest, type Take, take } from "@underpaint/overpaint/take";

const play: Take = take(
  {
    page: "dist", // a folder with a built page, or the address of one that runs
    ready: button("Play"),
    formats: [
      { name: "play", size: [1600, 1000], margin: 52 },
      { name: "play-tall", size: [1080, 1350], margin: 52, whole: { at: css("canvas"), fill: 1 } },
    ],
    loops: true,
  },
  press(button("Play")),
  look(css("canvas"), { fill: 0.95, pace: "slow" }),
  rest(4),
);

export default play;
```

| Action   | What it does                                                                                              |
| -------- | --------------------------------------------------------------------------------------------------------- |
| `press`  | Goes to a button, and presses it                                                                          |
| `move`   | Goes there and stays, for what a page shows under a cursor                                                |
| `drag`   | Takes hold of something, and pulls it                                                                     |
| `scroll` | Scrolls what is under the cursor                                                                          |
| `write`  | Writes into what has the focus, letter by letter                                                          |
| `keys`   | Presses a key, or several at once                                                                         |
| `look`   | Turns the camera to something, or back to `"all"`. The next action begins at once, while the camera moves |
| `rest`   | Lets the page go on                                                                                       |

`overpaint record play.ts <folder>` writes an MP4 and its first picture for each format, and films all formats at once. `--draft` does it in a tenth of the time. A page is not filmed as it runs: its clock stands still while a picture is drawn, so a slow computer makes the same film as a fast one. That holds for timers, CSS, smooth scrolling and films in the page. It does not hold for a worker or a frame with a page of its own. A take has no sound.

The result is a film like any other, so an overlay can lie over it: `overpaint render`.

`overpaint check play.ts` plays a take without a camera:

| Rule          | What it finds                                                           |
| ------------- | ----------------------------------------------------------------------- |
| `not-there`   | Nobody can see this button at that second                               |
| `covered`     | Something lies over it, so a press would not reach it                   |
| `several`     | The page has more than one of that name                                 |
| `restless`    | The camera turns away before it has arrived                             |
| `not-close`   | The camera can't come that close, because the window has no more pixels |
| `odd-size`    | A film can't have a side with an odd number of pixels                   |
| `broken-page` | The page threw an error, or did not open                                |
