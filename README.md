<div align="center">

![A plain grey stand-in walks up a grey lane. A stroke of paint crosses the frame, and past it the same lane is a finished film at golden hour.](docs/brand/banner.jpg)

**Previs that agents write in code, prove in milliseconds, and hand to a video model.**

[The idea](#the-idea) · [See it work](#see-it-work) · [What it does](#what-it-does) · [For agents](README.agents.md) · [Architecture](docs/architecture.md) · [Roadmap](docs/roadmap.md)

![MIT licence](https://img.shields.io/badge/licence-MIT-17181A?style=flat-square)
![Rust 2024](https://img.shields.io/badge/rust-2024-17181A?style=flat-square)
![Stage: early](https://img.shields.io/badge/stage-early-E4502B?style=flat-square)

</div>

## The idea

Before a painter adds colour, they paint the whole picture in grey. Where each person stands, how large they
are and where the light falls is all settled in that layer. It is called the **underpainting**.

Film crews do the same. **Previs**, short for previsualisation, is a rough 3D version of a scene, made so
that the director can choose the shots before anyone pays for the real ones.

A video model needs that layer more than a film crew does. It draws light, cloth and faces very well. It
does not know that the guard is on the left, that the walk takes seven seconds, or that the letter changes hands
before the punch. If you describe a scene only in words, each shot is a new guess.

**Underpaint is that layer, written as code by an agent.** There is no editor with buttons, on purpose. A person
says what they want and judges the picture. The agent does the work in between.

### One scene, two films

A person and a video model need opposite things from a previs. A person needs light, material and faces to judge
it. A model copies whatever it sees, so every detail in the reference is a detail it may paint into the final film. Research
from December 2026 found that [the plainest previs gave the best-looking result](https://arxiv.org/abs/2612.02018).

So Underpaint draws both, from the same scene:

![The same seconds of one tavern scene, twice. On the left with firelight, wooden planks and dressed people. On the right the same movements by a red and a blue clay figure in a grey room.](docs/brand/two-films.webp)

|            | The rich film                                             | The clay film                                                       |
| ---------- | --------------------------------------------------------- | ------------------------------------------------------------------- |
| For        | People, and agents that look                              | The video model                                                     |
| Shows      | Materials, five skies, lamps with shadows, clothes, faces | One colour for each person, grey for the place                      |
| Leaves out | Nothing                                                   | Everything the model should invent. Eyes appear only in close shots |

And this is what a video model made of it. On the left is the blurred clay film that it was given. On the right is the fifth draft from
Seedance 2.5, at its cheapest setting, which also got a picture of the room and of each person:

![Eight seconds of the tavern scene, twice. On the left red and blue clay figures, out of focus. On the right a heavy man in a leather apron and a red-haired messenger make the same movements in a dark tavern with a fire.](docs/brand/clay-to-take.webp)

Every cut landed within three frames of its plan. The hearth burns in the corner where the scene has it, and he walks and falls as the clay
does. One thing is wrong, and the review finds it: in the close-up of the letter the two people have swapped arms.

### People who move like people

A video model copies how the clay moves. So nobody in Underpaint walks by formula. Standing, walking, turning and running are
recordings of a real person, in nine manners:

![Nine people walk toward the camera, each in a manner of their own: plain, heavy, hurried, old, proud, sad, angry, drunk and limping.](docs/brand/manners.webp)

You say where somebody goes and when. Underpaint looks at the whole way first, finds the row of recorded moments that fits it best, and joins them so
that no foot slides. Tests hold the result to numbers measured on the real person. When nobody could move as a scene asks, the
check says so.

### A scene is a test suite

A film that looks right to an agent is often wrong. The camera is too high, or the letter never leaves the hand. So a scene can say
**what must be true**, the way a program has tests:

```ts
expect: [
  { kind: "showsFace", shot: "denies", who: "osric" },
  { kind: "leftOf", shot: "denies", what: "osric", of: "wren" },
  { kind: "holds", who: "osric", prop: "letter", time: 8 },
  { kind: "cameraHeight", shot: "leaves", least: 0.1, most: 0.8 },
]
```

The check proves each line in milliseconds, before anything is paid for. When one fails, Underpaint tries other
cameras and names one that makes everything true. Later, the same list is used to judge the finished video.

```mermaid
flowchart LR
    A["Agent writes<br/>the scene"] --> B["Check<br/><i>about 0.06 s</i>"]
    B -- "finding + fix" --> A
    B --> C["Rich film<br/>and contact sheet"]
    C -- "agent and person look" --> A
    C --> D["Clay film + prompt<br/>for the video model"]
    D --> E["Finished video"]
    E --> F["Review against<br/>the plan"]
    F -- "what is wrong" --> A
```

> [!NOTE]
> This repository is young. Everything on this page works today unless it says otherwise. Five paid drafts have been made
> from one scene so far, which is enough to see that it works and too few to give a rate. The [roadmap](docs/roadmap.md) says
> what was measured.

## See it work

### Write it

`underpaint init my-film` writes a typed library and a first scene. People get a script, in order. Nobody has to work out how
long a walk takes, how long a line takes to say, or where a wall ends when it has a door in it:

```ts
import { actor, cut, room, scene } from "./underpaint.ts";

const osric = actor("osric", { height: 1.86, at: [0, 1.2], facing: 180 });
const wren = actor("wren", { height: 1.66, at: [2.4, 0], facing: 270 });

wren.hold("letter", { grip: "upright" }).walk([0.62, 0]).say("It is from your brother.").give("letter", osric);
osric.look("wren").walk([0, 0]).at(wren.now).say("I have no brother.");
wren.at(osric.now).strike("osric", { spot: "head" });
osric.at(wren.now).pose("lie", 5);
```

It needs Node 22.18 or newer, or Bun, and nothing else to install. Scenes can also be plain JSON.

### Check it

Underpaint reads a scene the way a script supervisor would. This is
[`examples/gate-broken.scene.json`](examples/gate-broken.scene.json), in which a woman carries a lantern to a guarded gate:

```console
$ underpaint check examples/gate-broken.scene.json

error   unknown-name   mara at 6.0 s
        nothing is named "guards"
        fix: write "guard"

warning walk-pace      mara at 0.5 s
        8.7 m in 3.5 s is 2.5 m/s, and the limit here is 1.9
        fix: end the walk at 6.7 s, or choose another pace

error   walk-through   mara at 2.0 s
        mara walks into "cart"
        fix: stop before it, or add a walk that goes round "cart"

error   camera-blocked arrival at 2.8 s
        the camera is inside "left-wall"
        fix: take it away for this shot: "without": ["left-wall"]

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

Every finding says who, when, what was measured, and one change that settles it. A camera that is named in a fix was tried
first. With `--json` an agent gets the same thing as data.

### Look at it

`underpaint sheet` draws three frames of every shot. This is
[`examples/letter.scene.json`](examples/letter.scene.json): a messenger brings a letter, and it goes badly. All of the cameras were worked out
from words such as "medium close", "over" and "front right".

![A contact sheet with seven shots of a tavern scene: a messenger enters, speaks, hands over a letter, is refused, throws a punch and leaves through a door.](docs/brand/sheet.jpg)

`underpaint facts` says the same in words, because an agent reads numbers better than it reads pictures:

```console
denies, 8.5 to 10.3 s of the film
  camera 1.57 m high at the start and 1.57 m at the end, level, travels 0.0 m
  first frame, from left to right:
    osric         in the middle, about 3 metres from the camera, seen half from the front, taller than the picture, 45% visible
    wren          right of the middle, about 2 metres from the camera, seen half from behind, taller than the picture, 36% visible
```

<details>
<summary>The same scene from above, with <code>underpaint plan</code></summary>

![The tavern from above: walls, a table, dashed lines for the walks and a numbered camera for each shot.](docs/brand/plan.png)

</details>

### Hand it over, and check what comes back

`underpaint pack` writes the clay film, a prompt and a request that the video model accepts. The prompt names each figure by its
colour and says, shot by shot and second by second, what happens and where everybody is in the picture.

`underpaint review` takes the finished video. It measures its length and finds its cuts, puts plan and take
side by side on one page, and prints a short list for each shot that is answered with yes or no.

## What it does

| Part             | What it does                                                                                                                          | State                                        |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| **Code mode**    | Scenes in TypeScript, with types printed from the Rust code, scripts that time themselves, walls with doors, whole rooms              | Works                                        |
| **Acting**       | Walk, look, hold, hand over, touch, strike, open, sit, kneel, crouch, bow, fall and speak. Hands land where they go, and it is proved | Works. Sitting, falls and blows are computed |
| **Checks**       | 18 rules for people, hands, doors, lines, cameras and cuts                                                                            | Works                                        |
| **Expectations** | 11 kinds of things that must be true, proved on every check                                                                           | Works                                        |
| **Camera**       | Ask for "medium, over his shoulder". Underpaint finds the place, follows like a tripod, dolly or hand, and can take a wall away       | Works                                        |
| **Rich film**    | 14 materials in their real size, five skies, haze, lamps that throw shadows, clothes, hair and faces. No graphics card needed         | Works                                        |
| **Clay film**    | The plain reference, in full or blurred, with a prompt and a request                                                                  | Works, for Seedance 2.5. Five paid drafts    |
| **Review**       | Length and cuts measured, plan above take, a list for each shot                                                                       | Works. People are not yet found in a video   |
| **Agent plugin** | Skills for staging, directing, repairing and reviewing. For Claude, ChatGPT and Codex                                                 | Works, 4 skills                              |
| **Bodies**       | Standing, walking, turning and running recorded from a real person, in nine manners, bent to fit the scene                            | Works                                        |
| **Physics**      | Cloth, ropes and things that knock each other over                                                                                    | Designed                                     |

We read what is out there before we built this. [Prior art](docs/prior-art.md) says what each tool does well, and what we did not find in any
of them.

## Fast enough to think with

An agent that waits six minutes for a preview will guess instead of look. Speed is a feature of the design, and
every number here was measured on this repository, on a small cloud machine with four processor cores and no graphics card.

| Step                                                                    | Time  |
| ----------------------------------------------------------------------- | ----- |
| `check` on the gate: 4 shots                                            | 28 ms |
| `check` on the tavern: 7 shots, 10 expectations, every contact          | 60 ms |
| `check` on a TypeScript scene, with the start of Node                   | 0.3 s |
| `sheet` of the tavern: 21 frames                                        | 2.0 s |
| `pack`: 17 seconds of clay film at 1280 × 536, with prompt and request  | 11 s  |
| `film`: the same 17 seconds with materials, two lamps and their shadows | 38 s  |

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
| **Take**          | One finished try at a shot or a film. Here: what the video model sends back                                  |
| **The line**      | An imaginary line between two people. Keep the camera on one side of it and they never swap places on screen |
| **Lens**          | A small number (28) sees a wide view. A large number (85) sees a narrow one and brings the background closer |
| **Contact sheet** | One picture with small frames from each shot                                                                 |

## Build it

You need [Rust](https://rustup.rs) and [Sergeant](https://github.com/Braden1996/sergeant-releases), which runs every check.
To write an `.mp4` or review a video you also need [ffmpeg](https://ffmpeg.org).

```console
git clone https://github.com/Braden1996/underpaint && cd underpaint
cargo run --release -- check examples/letter.scene.json
cargo run --release -- film examples/letter.scene.json letter.mp4

sgt check    # format, lints, types and crate layers
sgt test
```

| Read this                               | To learn                                                    |
| --------------------------------------- | ----------------------------------------------------------- |
| [Architecture](docs/architecture.md)    | What each crate owns, and why scenes are stored as they are |
| [Roadmap](docs/roadmap.md)              | What is next, and the test that decides each step           |
| [Prior art](docs/prior-art.md)          | The tools and papers we studied, and what we took from each |
| [Contributing](.github/CONTRIBUTING.md) | How to change this repository                               |

## Licence

[MIT](LICENSE), except for the recordings of people. They are pieces of the
[100STYLE](https://zenodo.org/records/8127870) dataset by Ian Mason, Sebastian Starke and Taku Komura, under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [What we changed](packages/underpaint_bank/src/people/README.md) is written beside them. We are not
lawyers: a line of credit under a published film is polite, and settles the question. The people in the banner do not exist: it is an illustration, made with an image model over a
frame from an early prototype. Every other picture on this page is output from Underpaint. The letters on sheets
and plans are Instrument Sans, under the [SIL Open Font License](packages/underpaint_draw/src/font/OFL.txt).
