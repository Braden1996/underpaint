# Underpaint, for agents

You write a scene as JSON. `underpaint check` tells you what is wrong and how to fix it. Repeat until it is quiet. Then draw
it and look.
People should read [README.md](README.md) instead. To change this repository's own code, read [AGENTS.md](AGENTS.md).

## Loop

1. Write `<name>.scene.json`.
2. Run `underpaint check <name>.scene.json --json`.
3. Apply each `fix`, or a better one. Go to 2.
4. When a fault is deliberate, add the rule and the reason to the shot's `allow`.
5. Run `underpaint sheet <scene> sheet.png` and **open the picture**. Judge every row. Go to 1 when a frame is dull or unclear.
6. Run `underpaint film <scene> film.mp4` for the person.

| Exit | Meaning                                                    |
| ---- | ---------------------------------------------------------- |
| 0    | No errors. There may be warnings: read them.               |
| 1    | At least one error. The scene cannot be filmed as written. |
| 2    | The file or the command could not be read.                 |

## Commands

| Command                                        | Does                                                             |
| ---------------------------------------------- | ---------------------------------------------------------------- |
| `underpaint check <scene>`                     | Findings as text. Add `--json` for data.                         |
| `underpaint sheet <scene> <out.png>`           | Start, middle and end of every shot on one page. Under a second. |
| `underpaint plan <scene> <out.png>`            | The stage from above: walks, and a numbered camera for each shot |
| `underpaint still <scene> <seconds> <out.png>` | One full frame. Seconds of the film, not of the scene.           |
| `underpaint film <scene> <out>`                | The film as `.mp4` (needs ffmpeg), or a folder of PNG frames     |
| `underpaint convert <from> <to>`               | `.json` to `.msgpack`, or back                                   |
| `underpaint schema`                            | JSON Schema of a scene. The final word on any field.             |

Nothing else exists yet. There is no export for a video model. Do not tell a person that a shot looks good before you
have opened the sheet.

## Space and time

- Metres and seconds.
- The ground is `[east, north]`. Height is separate.
- A bearing is degrees clockwise from north: 0 north, 90 east, 180 south, 270 west.
- Left and right belong to the person, never to the picture.
- Unknown fields are refused. Names are kebab-case and unique across `props` and `cast`.

## Scene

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
      "actions": [{ "kind": "walk", "to": [0, 9.5], "pace": "walk", "start": 0.5, "end": 7.5 }]
    }
  ],
  "shots": [{ "id": "arrival", "from": 0, "seconds": 8, "of": "mara", "size": "wide", "side": "back left", "lens": 28, "operator": "dolly" }]
}
```

**Scene**: `version`, `id`, `fps`, `props`, `cast`, `shots`. Optional: `picture`, `[width, height]` in even pixels, default
`[1280, 536]`.

**Prop**: `id`, `at` (middle of its base), `size` `[east, north, height]`, `lift` (base above ground, default 0).

**Person**: `id`, `height`, `at`, `facing` (bearing), `actions`.

| Action `kind` | Fields                         | Note                                             |
| ------------- | ------------------------------ | ------------------------------------------------ |
| `walk`        | `to`, `pace`, `start`, `end`   | A straight line. Add walks to go round something |
| `look`        | `at`, `start`                  | `at` is a name                                   |
| `hold`        | `prop`, `hand`, `start`, `end` | `hand` is `left` or `right`                      |

| `pace`   | Metres each second |
| -------- | ------------------ |
| `stroll` | 0.4 to 1.0         |
| `walk`   | 0.9 to 1.9         |
| `run`    | 2.0 to 6.5         |

**Shot**: `id`, `from`, `seconds`, `of`, `size`, `lens`. Optional: `over`, `angle`, `side`, `move`, `operator`,
`allow`.

| Field      | Values (first is the default)                                                                                                       |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `size`     | No default. `establishing`, `wide`, `full`, `medium full`, `medium`, `medium close`, `close`, `extreme close`                       |
| `angle`    | `eye level`, `ground level`, `low angle`, `high angle`, `overhead`, `dutch`                                                         |
| `side`     | `front`, `front right`, `right`, `back right`, `behind`, `back left`, `left`, `front left`                                          |
| `move`     | A list. Empty, or `push in`, `pull out`, `orbit left`, `orbit right`, `crane up`, `crane down`, `zoom in`, `zoom out`, `dolly zoom` |
| `operator` | `tripod`, `locked`, `dolly`, `steadicam`, `handheld`                                                                                |
| `lens`     | Millimetres on a 36 mm wide sensor. Usual: wide 28 to 35, medium 50, close 85, extreme close 100                                    |

## How the camera behaves

- `size` and `lens` together fix the distance. A longer lens stands farther away and flattens the background.
- `tripod` and `locked` stand still and are set for the middle of the shot. Use `dolly` or `steadicam` for somebody who walks.
- `over` stands behind that person's shoulder. `side` then only says which shoulder: `front left` looks past the right one.
- For a prop, `side` counts from the front of the person who holds it.

## Rules

| Rule             | Level   | Means                                                            | Usual fix                                   |
| ---------------- | ------- | ---------------------------------------------------------------- | ------------------------------------------- |
| `duplicate-name` | error   | Two things share a name                                          | Rename one                                  |
| `unknown-name`   | error   | Something points at a name that is not there                     | Take the name in `fix`                      |
| `walk-through`   | error   | A straight walk goes through a prop higher than 0.2 m            | Stop 0.3 m short, or add a walk round it    |
| `walk-pace`      | warning | The distance and the times do not fit the pace                   | Move `end`. Then check later actions        |
| `camera-blocked` | error   | The camera is inside a wall, a prop or a person                  | Take the `side` in `fix`: it was tried      |
| `hidden-subject` | error   | Something hides the subject for more than a third of the shot    | Take the `side` in `fix`: it was tried      |
| `crosses-line`   | warning | Two reverse shots film from opposite sides, so people swap sides | `front left` on one, `front right` on other |
| `jump-cut`       | warning | Two shots in a row look almost the same                          | Change the size by two steps, or the side   |
| `time-jump`      | warning | The clock moves at a cut                                         | `from` = previous `from` + `seconds`        |

Allow the last five on the shot that is named: `"allow": { "time-jump": "the walk home is skipped" }`. The reason is for a
person to read, so write one that a director would accept.

## What the rules cannot see

They do not judge the story. Open the sheet and check:

- Does the frame have depth, or does everybody stand flat against one wall?
- Is an over-the-shoulder shot free of the front person's head?
- Does each shot show something that the last one did not?
- Does anybody stand still for longer than a person would?
- Is a held prop held from the first shot that shows it?
