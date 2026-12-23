<div align="center">

![A plain grey stand-in walks up a grey lane. A stroke of paint crosses the frame, and past it the same lane is a finished film at golden hour.](docs/brand/banner.jpg)

**Previs that agents write in code, check in milliseconds, and hand to a video model.**

[The idea](#the-idea) · [See it work](#see-it-work) · [The toolkit](#the-toolkit) · [For agents](README.agents.md) · [Architecture](docs/architecture.md) · [Roadmap](docs/roadmap.md)

![MIT licence](https://img.shields.io/badge/licence-MIT-17181A?style=flat-square)
![Rust 2024](https://img.shields.io/badge/rust-2024-17181A?style=flat-square)
![Stage: early](https://img.shields.io/badge/stage-early-E4502B?style=flat-square)

</div>

## The idea

Before a painter adds colour, they paint the whole picture in grey. Where each person stands, how large they
are and where the light falls is all settled in that layer. It is called the **underpainting**.

Film crews do the same. **Previs**, short for previsualisation, is a rough grey 3D version of a scene, made so
that the director can choose the shots before anyone pays for the real ones.

A video model needs that layer more than a film crew does. It draws light, cloth and faces very well. It
does not know that the guard is on the left, that the walk takes seven seconds, or that the lantern stays in the
right hand after the cut. If you describe a scene only in words, each shot is a new guess.

**Underpaint is the grey layer, written as code by an agent.** The agent describes the stage, the people and the
shots. Underpaint checks the scene, tells the agent exactly what is wrong, draws the grey film, and packs it for
the video model.

```mermaid
flowchart LR
    A["Agent writes<br/>the scene"] --> B["Check<br/><i>about 3 ms</i>"]
    B -- "finding + fix" --> A
    B --> C["Grey film<br/>and contact sheet"]
    C -- "agent looks" --> A
    C --> D["Reference pack<br/>for the video model"]
    D --> E["Finished shot"]
    E -- "compare with the plan" --> A
```

There is no editor with buttons, on purpose. A person says what they want and judges the picture. The agent does
the work in between, and can go round the loop many times before one frame of paid video is made.

> [!NOTE]
> This repository is young. The scene format, the linter, the camera and the grey film work today. Recorded movement,
> physics and the video hand-over are designed and not built. Each table on this page says which is which.

## See it work

A scene is plain data with a strict type. This is a short part of
[`examples/gate-broken.scene.json`](examples/gate-broken.scene.json), in which a woman carries a lantern to a
guarded gate:

```jsonc
"shots": [
  { "id": "guard-waits", "from": 7.5, "seconds": 2.5, "of": "guard", "over": "mara",
    "size": "medium", "side": "front left", "lens": 50 },
  { "id": "mara-answers", "from": 10, "seconds": 2.5, "of": "mara", "over": "guard",
    "size": "close", "side": "front left", "lens": 85, "move": ["push in"] }
]
```

Underpaint reads it the way a script supervisor would:

```console
$ underpaint check examples/gate-broken.scene.json

error   unknown-name   mara at 6.0 s
        nothing is named "guards"
        fix: write "guard"

warning walk-pace      mara at 0.5 s
        9.5 m in 3.5 s is 2.7 m/s, and the limit here is 1.9
        fix: end the walk at 7.3 s, or choose another pace

error   walk-through   mara at 1.9 s
        mara walks into "cart"
        fix: stop before it, or add a walk that goes round "cart"

error   camera-blocked arrival at 2.8 s
        the camera is inside "left-wall"
        fix: film it from "left"

error   hidden-subject lantern-light at 13.0 s
        "guard" hides lantern for 100% of the shot
        fix: film it from "front right"

warning crosses-line   mara-answers at 10.0 s
        the cut from "guard-waits" crosses the line, so the two people swap places
        fix: put the camera on the subject's other side

warning time-jump      lantern-light at 13.0 s
        the clock goes from 12.5 s to 13.0 s at the cut
        fix: start at 12.5 s, or allow it with a reason

4 errors, 3 warnings
```

Every finding says who, when, what was measured, and one change that settles it. With `--json` an agent gets the
same thing as data. A fix for a camera is tried before it is offered: the side that Underpaint names has nothing in the
way.

When the scene is quiet, look at it. `underpaint sheet` draws three frames of every shot, with cameras that were
worked out from words such as "medium", "over" and "front left":

![A contact sheet with four shots: an arrival at a gate, a guard seen over a shoulder, a face, and a lantern.](docs/brand/sheet.png)

`underpaint plan` draws the same scene from above, and `underpaint film` makes the film.

## The toolkit

| Part             | What it does                                                                                                            | State                |
| ---------------- | ----------------------------------------------------------------------------------------------------------------------- | -------------------- |
| **Scene format** | One typed description of the stage, the people and the shots. JSON to read, MessagePack to store.                       | Works                |
| **Linter**       | Names, walking speed, walking through things, blocked cameras, hidden faces, crossing the line, jump cuts.              | Works, 9 rules       |
| **Agent plugin** | Skills that teach an agent to block a scene, direct it and settle findings. For Claude, ChatGPT and Codex.              | Works, 3 skills      |
| **Code mode**    | Scenes as short TypeScript programs, with types printed from the Rust code. No Node to install.                         | Designed             |
| **Bodies**       | People who walk, look and hold things, with feet that stay planted. Next: movement recorded from real people.           | Works, computed walk |
| **Camera**       | You ask for "medium, over his shoulder". Underpaint finds the place to stand, and follows like a tripod, dolly or hand. | Works                |
| **Grey film**    | Every frame with light and shadow, on any machine. No graphics card needed. Also a contact sheet and an overhead plan.  | Works                |
| **Coverage**     | Act a scene once and film it from many cameras. Compare takes side by side on one contact sheet.                        | Designed             |
| **Physics**      | Doors, dropped props, cloth and falls, with the same result on every machine.                                           | Designed             |
| **Hand-over**    | Video, depth, blurred reference, first frames and prompt, each cut to what one video model accepts.                     | Designed             |
| **Film review**  | Measures the finished video against the plan: who moved, who swapped sides, what the camera did.                        | Research             |

## Fast enough to think with

An agent that waits six minutes for a preview will guess instead of look. Speed is a feature of the design, and
every number here was measured.

| Step                                                                  | Time   | Measured on     |
| --------------------------------------------------------------------- | ------ | --------------- |
| `underpaint check` on the example, program start and cameras included | 3 ms   | This repository |
| `underpaint sheet`, twelve frames on one page                         | 0.3 s  | This repository |
| `underpaint film`, 14 seconds at 1280 × 536 with shadows              | 9.7 s  | This repository |
| Start a script engine and run a scene program                         | 2.7 ms | Prototype       |

All on a small cloud machine with four processor cores and no graphics card.

## For agents

Agents have their own page: **[README.agents.md](README.agents.md)**. It holds the whole format, every rule and
the working loop, and leaves out everything on this page that does not help to make a scene.

To install the skills in Claude Code:

```console
/plugin marketplace add Braden1996/underpaint
/plugin install underpaint@underpaint
```

The same folder, [`plugins/underpaint`](plugins/underpaint), carries the manifest that ChatGPT and Codex read.

## Words you will meet

| Word              | Meaning                                                                                                      |
| ----------------- | ------------------------------------------------------------------------------------------------------------ |
| **Blocking**      | Where people stand and when they move                                                                        |
| **Shot**          | One view, from one cut to the next                                                                           |
| **Coverage**      | The same moment filmed from more than one place, so an editor can choose                                     |
| **The line**      | An imaginary line between two people. Keep the camera on one side of it and they never swap places on screen |
| **Lens**          | A small number (28) sees a wide view. A large number (85) sees a narrow one and brings the background closer |
| **Contact sheet** | One picture with a small frame from each shot                                                                |

## Build it

You need [Rust](https://rustup.rs) and [Sergeant](https://github.com/Braden1996/sergeant-releases), which runs every check.
To write an `.mp4` you also need [ffmpeg](https://ffmpeg.org).

```console
git clone https://github.com/Braden1996/underpaint && cd underpaint
cargo run -- check examples/gate.scene.json
cargo run --release -- film examples/gate.scene.json gate.mp4

sgt check    # format, lints, types and crate layers
sgt test
```

| Read this                               | To learn                                                    |
| --------------------------------------- | ----------------------------------------------------------- |
| [Architecture](docs/architecture.md)    | What each crate owns, and why scenes are stored as they are |
| [Roadmap](docs/roadmap.md)              | What is next, and the test that decides each step           |
| [Prior art](docs/prior-art.md)          | The tools we studied, and what we took from each            |
| [Contributing](.github/CONTRIBUTING.md) | How to change this repository                               |

## Licence

[MIT](LICENSE). The people in the banner do not exist: it is an illustration, made with an image model over a
frame from an early prototype. It is not output from Underpaint. The letters on sheets
and plans are Instrument Sans, under the [SIL Open Font License](packages/underpaint_draw/src/font/OFL.txt).
