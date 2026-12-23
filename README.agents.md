# Underpaint, for agents

You write a scene in TypeScript or JSON. `underpaint check` proves it, or says what is wrong and how to fix it. Repeat until it is quiet.
Then draw it and look.
People should read [README.md](README.md) instead. To change this repository's own code, read [AGENTS.md](AGENTS.md).

## Loop

1. `underpaint init <folder>` writes `underpaint.ts` (helpers), `schema.ts` (every type), `scene.ts` (a first scene without faults) and `tsconfig.json`.
   Or write `<name>.scene.json` yourself.
2. Write the scene. Then write `expect`: what must be true for the story to be understood. Do this before you look at any picture.
3. `underpaint check <scene> --json`. Apply each `fix`, or a better one. Repeat.
4. When a fault is deliberate, add the rule and the reason to the shot's `allow`.
5. `underpaint facts <scene>`. Read where everybody is in the picture, and how high the camera is. Is that what you meant?
6. `underpaint sheet <scene> sheet.png` and **open the picture**. Judge every row. Go to 2 when a frame is dull or unclear.
7. `underpaint film <scene> film.mp4` for the person. They judge this film, not the clay one.
8. When the person agrees: `underpaint pack <scene> <folder>`. **Ask before you pay for a video.**
9. `underpaint review <scene> <video> <folder>` on what comes back. Open `review.png` and answer every line of the list with yes or no.

| Exit | Meaning                                                                 |
| ---- | ----------------------------------------------------------------------- |
| 0    | No errors. There may be warnings: read them.                            |
| 1    | At least one error, or a video whose length or cuts are not as planned. |
| 2    | The file or the command could not be read.                              |

## Commands

`<scene>` is a `.ts`, `.mts`, `.js`, `.mjs`, `.json` or `.msgpack` file. Scripts need Node 22.18 or newer, or Bun.

| Command                                      | Does                                                                                     |
| -------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `underpaint init <folder>`                   | Types, helpers and a first scene in TypeScript                                           |
| `underpaint check <scene>`                   | Findings as text. `--json` for data                                                      |
| `underpaint facts <scene>`                   | Each shot in words: camera height, and who is where, how large and how visible. `--json` |
| `underpaint sheet <scene> <out.png>`         | Start, middle and end of every shot on one page. A few seconds                           |
| `underpaint plan <scene> <out.png>`          | The stage from above: walks, and a numbered camera for each shot                         |
| `underpaint still <scene> <seconds> <out>`   | One full frame. Seconds of the film, not of the scene                                    |
| `underpaint film <scene> <out>`              | The rich film as `.mp4` (needs ffmpeg), or a folder of PNG frames. About 2 s per second  |
| `underpaint pack <scene> <folder>`           | `clay.mp4`, `prompt.txt` and `request.json` for the video model. `--blur` hides bodies   |
| `underpaint review <scene> <video> <folder>` | Measures length and cuts. Writes `review.png` and `review.json`, prints a list to tick   |
| `underpaint convert <from> <to>`             | `.json` to `.msgpack`, or back                                                           |
| `underpaint schema`                          | JSON Schema of a scene. The final word on any field                                      |

Nothing else exists yet. The review does not find people in a video: you do, with the list. Do not tell a person that a shot
looks good before you have opened the sheet.

## Space and time

- Metres and seconds.
- The ground is `[east, north]`. Height is separate.
- A bearing is degrees clockwise from north: 0 north, 90 east, 180 south, 270 west.
- Left and right belong to the person, never to the picture. Only `leftOf` and `goes` count in the picture.
- Unknown fields are refused. Names are kebab-case and unique across `props` and `cast`.

## Scene in TypeScript

```ts
import { actor, cut, room, scene } from "./underpaint.ts";

const ada = actor("ada", { height: 1.7, at: [-1.6, 0], facing: 90, look: "A clockmaker of about sixty" });
ada.hold("key", { grip: "point" }).look("clock").wait(0.8).walk([1.3, 0]).reach("clock", 1.2, { hand: "left" });

export default scene({ id: "the-clock", props: [room("shop", [0, 0], [5, 4.6])], cast: [ada], shots: cut(/* … */) });
```

An actor's script is written in order. Each call starts when the last one ends, and takes as long as it takes. `ada.now` is the time it has got
to, so `bob.at(ada.now)` waits for her.

| Helper                                            | Takes                                                                  |
| ------------------------------------------------- | ---------------------------------------------------------------------- |
| `.walk(...places)`, `.go(pace, ...places)`        | The length of the way at that pace                                     |
| `.say(line)`                                      | As long as its words                                                   |
| `.look(name)`, `.hold(prop)`, `.drop(prop)`       | No time                                                                |
| `.give(prop, to)`, `.reach(name)`, `.open(prop)`  | The hand's way there, and back                                         |
| `.strike(name)`                                   | 0.6 s. `now` is then the moment it lands                               |
| `.pose(pose, seconds, on)`                        | The seconds, and one to get up                                         |
| `.turn(bearing)`, `.wait(seconds)`, `.at(second)` |                                                                        |
| `wall(id, from, to, { gaps })`                    | A wall with openings. A gap with `door` gets a door that can be opened |
| `room(id, middle, [wide, deep], { gaps })`        | `<id>-north`, `-east`, `-south`, `-west` and `-ceiling`                |
| `cut(...shots)`                                   | Fills in `from`, so the clock never jumps by accident                  |
| `bearing(from, to)`, `toward(from, to, metres)`   |                                                                        |

## Scene in JSON

```json
{
  "version": 1,
  "id": "the-gate",
  "fps": 24,
  "props": [{ "id": "gate", "at": [0, 12], "size": [3, 0.2, 2.4] }],
  "cast": [
    {
      "id": "mara",
      "height": 1.68,
      "at": [0, 0],
      "facing": 0,
      "actions": [{ "kind": "walk", "to": [0, 9.5], "pace": "walk", "start": 0.5, "end": 7.5, "how": "tired, one hand on the strap of the bag" }]
    }
  ],
  "shots": [{ "id": "arrival", "from": 0, "seconds": 8, "of": "mara", "size": "wide", "side": "back left", "lens": 28, "operator": "dolly" }]
}
```

**Scene**: `version`, `id`, `fps`, `props`, `cast`, `shots`. Optional: `picture` (`[width, height]` in even pixels, default
`[1280, 536]`), `light`, `ground`, `expect`, `look` and `image`.

- `light`: `sky` (`day`, `golden`, `overcast`, `dusk`, `night`), `sun` (`[bearing, height]` in degrees), `haze` (0 to 1).
- `ground`: `material`, `colour`.
- `look`: place, light and style of the finished film. `image`: a finished picture, as a path from the scene. People and props can have
  both too. They go to the video model. Only props with a `look` or an `image` are named to it.

**Prop**: `id`, `at` (middle of its base), `size` `[width, depth, height]`. Optional: `facing` (the bearing of its front, default 0, so
width is along east), `lift` (base above ground), `shape`, `material`, `colour` (`#rrggbb`), `glow`, `look`, `image`.

- `shape`: `block`, `cylinder`, `cone`, `ball`, `roof`.
- `material`: `plaster`, `stone`, `brick`, `wood`, `cobbles`, `earth`, `grass`, `snow`, `sand`, `water`, `leaves`, `tiles`, `metal`, `cloth`.
- `glow`: `colour` and `reach`, the metres at which it is as bright as a lit room. A candle 0.5, a lantern 1.5, a bonfire 5.
- A table is a top with `lift` and two legs. One solid block hides everybody behind it.

**Person**: `id`, `height`, `at`, `facing` (bearing), `actions`. Optional: `look`, `image`, `manner`, `wears` (`cut`: `plain`, `coat`, `robe`.
`head`: `short`, `long`, `bald`, `hood`, `helmet`. `top`, `legs`, `hair`, `skin`: colours).

- `manner`: how they stand and walk. `plain`, `heavy`, `hurried`, `old`, `proud`, `sad`, `angry`, `drunk`, `limping` (spares the left leg).
  Each is a recording of a real person. The prompt says it too.

| Action `kind` | Fields                                             | Note                                                                         |
| ------------- | -------------------------------------------------- | ---------------------------------------------------------------------------- |
| `walk`        | `to`, `pace`, `start`, `end`                       | A straight line. Add walks to go round something                             |
| `look`        | `at`, `start`                                      | `at` is a name. The body follows when the head cannot turn that far          |
| `turn`        | `to`, `start`                                      | `to` is a bearing                                                            |
| `hold`        | `prop`, `hand`, `grip`, `start`, `end`             | `grip`: `hang`, `point`, `upright`. Picked up at `start`, falls at `end`     |
| `give`        | `prop`, `to`, `hand`, `start`                      | Both hands are on it at `start`. The other person has it from then on        |
| `reach`       | `at`, `spot`, `hand`, `start`, `end`               | `spot`: `head`, `shoulder`, `chest`, `waist`, `hand`                         |
| `strike`      | `at`, `spot`, `hand`, `start`                      | Lands at `start`, with what the hand holds. Give the other a `pose` of `lie` |
| `open`        | `prop`, `hand`, `hinge`, `degrees`, `start`, `end` | `degrees` clockwise from above. Negative swings the other way                |
| `pose`        | `pose`, `on`, `start`, `end`                       | `sit`, `kneel`, `crouch`, `bow`, `lie`. `lie` with no `on` is also a fall    |
| `say`         | `line`, `start`, `end`                             | The mouth moves, and the line goes into the prompt                           |

| `pace`   | Metres each second |
| -------- | ------------------ |
| `stroll` | 0.4 to 1.0         |
| `walk`   | 0.9 to 1.9         |
| `run`    | 2.0 to 6.5         |

**Shot**: `id`, `from`, `seconds`, `of`, `size`, `lens`. Optional: `over`, `angle`, `side`, `move`, `operator`, `without`, `story`,
`allow`.

| Field      | Values (first is the default)                                                                                                       |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `size`     | No default. `establishing`, `wide`, `full`, `medium full`, `medium`, `medium close`, `close`, `extreme close`                       |
| `angle`    | `eye level`, `ground level`, `low angle`, `high angle`, `overhead`, `dutch`                                                         |
| `side`     | `front`, `front right`, `right`, `back right`, `behind`, `back left`, `left`, `front left`                                          |
| `move`     | A list. Empty, or `push in`, `pull out`, `orbit left`, `orbit right`, `crane up`, `crane down`, `zoom in`, `zoom out`, `dolly zoom` |
| `operator` | `tripod`, `locked`, `dolly`, `steadicam`, `handheld`                                                                                |
| `lens`     | Millimetres on a 36 mm wide sensor. Usual: wide 28 to 35, medium 50, close 85, extreme close 100                                    |
| `without`  | Props taken away for this shot, as a crew takes out a wall to make room for the camera. They still throw their shadow               |
| `story`    | What happens and what people feel, in a sentence or two. The video model cannot see it in clay                                      |

## How the camera behaves

- `size` and `lens` together fix the distance. A longer lens stands farther away and flattens the background.
- `tripod` and `locked` stand still and are set for the middle of the shot. Use `dolly` or `steadicam` for somebody who walks.
- `over` stands behind that person's shoulder. `side` then only says which shoulder: `front left` looks past the right one.
- For a prop, `side` counts from the front of the person who holds it.
- In a room, the camera needs space. Take the wall behind it away with `without`.

## How bodies behave

- Walking, running, turning and standing are recordings, chosen and joined to fit your times. Feet stay where they are put down.
- A walk starts and stops inside its `start` and `end`, so leave about a second for that. A turn of 180 degrees takes about 1.7 seconds.
- The head turns first and the body follows. Two walks without a pause between them are one way with a round corner.
- Hands, sitting, kneeling, falling and blows are worked out, and look plainer than the walks.
- Recordings of walking end near 1.5 m/s and of running near 3 m/s. Faster ways are stretched.

## Expectations

Write them from the story, not from what the scene already does. All are errors when they fail.

| `kind`         | Fields                          | True when                                                                    |
| -------------- | ------------------------------- | ---------------------------------------------------------------------------- |
| `sees`         | `shot`, `what`, `least`         | It can be seen for this share of the shot. Default 0.9                       |
| `hides`        | `shot`, `what`                  | It is never in the picture                                                   |
| `showsFace`    | `shot`, `who`                   | A face, not a profile, for most of the shot                                  |
| `reads`        | `shot`, `what`                  | The front of a letter or a dial is turned to the camera and at least 9% high |
| `leftOf`       | `shot`, `what`, `of`            | Left of it in the picture, all the time                                      |
| `fills`        | `shot`, `what`, `least`, `most` | Its share of the height of the picture, in the middle of the shot            |
| `goes`         | `shot`, `what`, `way`           | `left`, `right`, `nearer` or `farther`, from the first frame to the last     |
| `cameraHeight` | `shot`, `least`, `most`         | Metres above the ground, for the whole shot                                  |
| `near`         | `who`, `to`, `within`, `time`   | At most this many metres apart                                               |
| `faces`        | `who`, `to`, `time`             | The face points at it                                                        |
| `holds`        | `who`, `prop`, `time`           | It is in their hand                                                          |

Good ones to start with: `showsFace` for each spoken line, `holds` before and after each hand-over, `leftOf` for each
conversation, `cameraHeight` for each low or high angle.

## Rules

| Rule             | Level   | Means                                                              | Usual fix                                     |
| ---------------- | ------- | ------------------------------------------------------------------ | --------------------------------------------- |
| `duplicate-name` | error   | Two things share a name                                            | Rename one                                    |
| `unknown-name`   | error   | Something points at a name that is not there                       | Take the name in `fix`                        |
| `walk-through`   | error   | A straight walk goes through a prop higher than 0.2 m              | Stop 0.3 m short, or add a walk round it      |
| `inside-prop`    | error   | A body is inside a prop, also when somebody falls, sits or turns   | Move the prop, or the person                  |
| `out-of-reach`   | error   | A hand stops short of what it goes to                              | Stand at the place in `fix`                   |
| `not-held`       | error   | Somebody gives away what they do not hold                          | Add a `hold` that lasts until the `give`      |
| `swings-into`    | error   | A door swings through somebody                                     | Change the sign of `degrees`                  |
| `misses-seat`    | error   | Somebody sits down beside the seat                                 | Stand at the place in `fix`                   |
| `unmet`          | error   | An expectation is not true                                         | Take the camera in `fix`: it was tried        |
| `walk-pace`      | warning | The distance and the times do not fit the pace                     | Move `end`. Then check later actions          |
| `forced-step`    | warning | Nobody starts, turns or stops as fast as this walk asks            | Give the walk the seconds in `fix`            |
| `rushed-line`    | warning | More than 3.6 words a second                                       | Move `end`, or cut words                      |
| `camera-blocked` | error   | The camera is inside a wall, a prop or a person                    | Take the `side` or `without` in `fix`         |
| `hidden-subject` | error   | Something hides the subject for more than a third of the shot      | Take the `side` or `without` in `fix`         |
| `out-of-picture` | error   | The subject is outside the edges for more than a third of the shot | `operator`: `tripod`, or start the shot later |
| `crosses-line`   | warning | Two reverse shots film from opposite sides, so people swap sides   | `front left` on one, `front right` on other   |
| `jump-cut`       | warning | Two shots in a row look almost the same                            | Change the size by two steps, or the side     |
| `time-jump`      | warning | The clock moves at a cut                                           | `from` = previous `from` + `seconds`          |

Allow the last five on the shot that is named: `"allow": { "time-jump": "the walk home is skipped" }`. The reason is for a
person to read, so write one that a director would accept.

## What the rules cannot see

They do not judge the story. Open the sheet and check:

- Does the frame have depth, or does everybody stand flat against one wall?
- Is an over-the-shoulder shot free of the front person's head?
- Does each shot show something that the last one did not?
- Do people move like people? **Judge this in the moving film, never on the sheet.** Look at 8 frames of each second of one walk: do the arms
  swing against the legs, does the trunk turn, does the weight go from foot to foot?
- Does anybody stand still for longer than a person would?
- Is a held prop held from the first shot that shows it?
- Does the punch, the hand-over or the fall read at a glance, or does a table hide it?

## The video model

`pack` writes for Seedance 2.5: 4 to 30 whole seconds, 24 to 60 frames a second. It refuses a scene that does not fit and says why.

- Write `look` for the scene and for each person, and `story` for each shot. Without them the model invents.
- Past about 5,000 characters a prompt is followed less well. Seven shots with acting come to about 5,600, so split a longer scene.
- Use `--blur`: the model then copies less of the clay. It does not stop people from swapping in a close-up without faces. That happened in
  one of four blurred drafts. So write clothes in each `look`: the prompt then says who wears what in such a shot.
- Give the scene an `image` of the place when it matters where things stand. From words alone the model moved the fireplace in all three
  drafts. With a picture, and with the hearth as a prop, it stood where the scene has it in both. Draw that picture from an empty still of your
  own scene.
- Do not add detail to the clay film. A model paints what it sees, and plain clay gave the best pictures in published tests.
