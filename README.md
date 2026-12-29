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

![The same seconds of one tavern scene, twice. On the left with firelight, wooden planks and dressed people. On the right a red and a blue solid without arms or legs move through the same grey room.](docs/brand/two-films.webp)

|            | The animatic                                              | The guide                                                                                                              |
| ---------- | --------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| For        | People who judge the film, and agents that look           | The video model                                                                                                        |
| Shows      | Materials, five skies, lamps with shadows, clothes, faces | One plain solid for each person, in one colour, and a grey place. In close-ups and hard moments it goes soft by itself |
| Sounds     | Voices, sound effects, and captions of both               | Nothing                                                                                                                |
| Leaves out | Nothing                                                   | Arms, legs and faces. The model copies them, and people get stiff                                                      |

The guide holds what has to be exact: the camera, the cuts, and who is where. **The acting travels in words**, and that is half of what
you write. `underpaint prompt` turns the scene into those words.

And this is what a video model made of it. On the left is the guide. On the right is the better of two takes from Muse Video 2, which also
got a picture of the room and of each person:

![Eight seconds of a tavern scene, twice. On the left a red and a blue solid in a grey room. On the right a heavy man in a leather apron takes a letter from a red-haired messenger beside a fire, and reads the seal.](docs/brand/clay-to-take.webp)

We gave the same scene and the same words to two models with three guides, nine takes in all. With jointed bodies, one model copied the
stiff arms. With nobody in the guide, people lost their places. The plain solids gave the best of both. That is a hint and not a proof:
[the roadmap](docs/roadmap.md#what-nine-takes-showed) says what each guide gave.

### Direct it like actors

A scene says what people do **and how they play it**. Anything that a grey solid cannot show goes into `act` and `how`:

```ts
osric
  .look(letter)
  .act("turns the letter to the firelight and sees the seal, and the breath stops", 1.1)
  .act("moves a thumb once across the wax, and swallows", 0.9)
  .look(wren)
  .say("I have no brother.")
  .how("quietly, a little too fast");
wren.at(osric).meanwhile("lets both shoulders sink a little", 0.6);
```

The check reads these words as well. "Osric is shocked" names a feeling and shows nothing. "An outstretched hand" came back from a model
as an arm like a plank. Both are findings, each with a better way to say it.

### People who move like people

You judge a scene by watching it. So nobody in Underpaint walks by formula. Standing, walking, turning and running are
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
    A["Agent writes<br/>the scene"] --> B["Check<br/><i>about 0.1 s</i>"]
    B -- "finding + fix" --> A
    B --> C["Animatic<br/>and contact sheet"]
    C -- "agent and person look" --> A
    C --> D["Plain guide + acting in words<br/>for the video model"]
    D --> E["Finished video"]
    E --> F["Review against<br/>the plan"]
    F -- "what is wrong" --> A
```

> [!NOTE]
> This repository is young. Everything on this page works today unless it says otherwise. Fourteen paid takes have been made
> of one place and two people so far, which is enough to see that it works and too few to give a rate. The [roadmap](docs/roadmap.md) says
> what was measured.

## See it work

Underpaint has four parts. The [SDK reference](docs/sdk/README.md) lists every scene helper and option.

| Part                                                                          | Takes                                               | Gives                                                                      |
| ----------------------------------------------------------------------------- | --------------------------------------------------- | -------------------------------------------------------------------------- |
| **Block-in**, the 3D engine                                                   | A scene written as code                             | Findings, the animatic with its sound, and the guide                       |
| [**The cut**](packages/libraries/typescript/pure/cut/README.md)               | The takes that come back                            | One film, with its joins checked, in one light and with one sound          |
| [**The soundtrack**](packages/libraries/typescript/pure/soundtrack/README.md) | What touches what, recordings, voices and one music | One sound for the whole film, checked and mixed                            |
| [**Overpaint**](packages/libraries/typescript/pure/overpaint/README.md)       | A finished film                                     | The same film with captions, titles, notes, letters and code panels on top |

The `underpaint` command and the desktop app stand round them. They keep what belongs to the whole movie, write the words for the video model, and review what it gives back.

### Write it

`underpaint init my-film` writes a typed library and a finished first scene. People get a script, in order. You say `go("stroll", wren)` and
not where to stop. Nobody has to work out how long a walk takes, how long a line takes to say, or which side of two people the camera
belongs on:

```ts
const osric = actor("osric", { height: 1.86, ...beside(hearth, "front", 0.55), look: "About fifty, heavy, leather apron" });
const wren = actor("wren", { height: 1.66, at: [0.75, 1.15], facing: 270, look: "Cropped red hair, muddy green coat" });

wren.hold(letter).look(osric);
osric.look(wren).go("stroll", wren).how("heavy on tired feet, wiping both palms on the apron");
wren.at(osric.now - 0.6).give(letter, osric).how("elbow at the side, not sure this is the right man");
const taken = together(osric, wren);
osric.say("I have no brother.").how("quietly, a little too fast");

const talk = between(osric, wren);
const shots = cut(
  talk.single(osric, { id: "takes-it", until: taken, size: "medium full", lens: 35 }),
  talk.over(osric, { id: "denies-it", until: whole(osric.now), size: "medium close", lens: 65 }),
);
```

`between` keeps the camera on one side, so the two never swap places. `until` ends a shot on a moment of the story, and the cut moves when
the acting does. The whole scene is in [`scene.effect.ts`](packages/libraries/rust/pure/block-in-script/src/ts/scene.effect.ts), and a second one is in
[`last-train.ts`](examples/last-train.ts). In [`under-the-door.ts`](examples/under-the-door.ts) two people run from a wolf round two corners and roll under a falling door, with the camera ahead of them.

Things can move as well: `moves` turns a dial or sails a ship, `on` lets one thing carry another, `beast` makes a wolf that gallops, and `path` flies a camera
where no word describes the way. [`the-rider.ts`](examples/the-rider.ts) uses all four, and `underpaint animatic a.ts b.ts film.mp4` joins scenes into one film.

It needs Node 22.18 or newer, or Bun, and nothing else to install. Scenes can also be plain JSON.

### Hear it

The animatic speaks. Each line is read aloud by [Kokoro](https://huggingface.co/hexgrad/Kokoro-82M), an open voice model that runs on your own computer, for
nothing and with nothing sent anywhere. A scene also says what is heard, and Underpaint makes the sound itself, or plays a recording of yours:

```ts
sounds: [
  sound("fire crackles", { start: 0, level: "bed", of: fire, like: ["fire"] }),
  sound("steps on boards", { start: walks, end: arrives, of: osric, like: ["steps"] }),
],
```

It comes from where the thing is in the picture, steps back while somebody speaks, and stands in words under the picture together with the lines. The guide for the video model
stays silent and has no words on it. These are stand-ins, there to judge the timing and the story: the finished film gets real voices and real sounds.

Underpaint also finds the real sounds, free ones, from places that let a film use them:

```sh
underpaint sounds find "wood door creak" --longest 10
underpaint sounds hear <id>                 # loudness, background noise, when it strikes, how long it rings on, and a picture
underpaint sounds take <id> my-film         # into the movie, with its licence. `sounds credits my-film` prints whom to thank
```

They come from Freesound through [Openverse](https://openverse.org), from [Wikimedia Commons](https://commons.wikimedia.org), from [Incompetech](https://incompetech.com), and from any folder of your own, such
as the bundles that [Sonniss](https://sonniss.com/gameaudiogdc) gives away. None of them needs an account. Only the words of your search leave the computer. A sound whose licence could bind or stop your film is not shown.

The first film with a spoken line loads the model and what runs it, once: about 500 MB on disk. Without a network the animatic is made all the same, with captions and sounds and no voices, and says so.

When a real voice is recorded, `underpaint words take.mp3 script.txt --cuts 4.4,9.2` says when each word is spoken and names every cut that falls on one, with the nearest pause. The
[Montreal Forced Aligner](https://montreal-forced-aligner.readthedocs.io) finds the words, also on your own computer: thirty seconds of speech take about three on four processor cores.

[The cut](packages/libraries/typescript/pure/cut/README.md) joins the takes to one film with one light and one sound. The [soundtrack](packages/libraries/typescript/pure/soundtrack/README.md) makes that sound from what the film shows. Captions, titles, letters and code panels go over the finished film with [Overpaint](packages/libraries/typescript/pure/overpaint/README.md): written as code, timed by the voice, and checked like a scene.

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
  camera 1.61 m high at the start and 1.61 m at the end, level, travels 0.0 m
  first frame, from left to right:
    left-wall     at the left edge, about 7 metres from the camera, taller than the picture, 12% visible
    beam          at the left edge, about 7 metres from the camera, taller than the picture, 12% visible
    back-wall     left of the middle, about 7 metres from the camera, taller than the picture, 15% visible
    letter        in the middle, about 2 metres from the camera, 22% of its height, 46% visible
    osric         in the middle, about 3 metres from the camera, seen half from the front, taller than the picture, 45% visible
    wren          right of the middle, about 2 metres from the camera, seen half from behind, taller than the picture, 36% visible
```

<details>
<summary>The same scene from above, with <code>underpaint plan</code></summary>

![The tavern from above: walls, a table, dashed lines for the walks and a numbered camera for each shot.](docs/brand/plan.png)

</details>

### Hand it over, and check what comes back

`underpaint next <folder>` says everything that can be done now, and stops a scene, a picture or a take that is not ready before money goes into it.

`underpaint prepare <folder>` makes everything that is free in one go. It reads from the scene who wears what, and where, and works out which pictures need another one first. The others can be painted at the same time. A long scene is filmed in several
takes, and each ends on the very picture that the next one begins on, so all of them can be made at the same time too. Asked again, it makes only what has changed. It also writes one list of files to upload, each of them once.
Underpaint itself talks to no service and has no account: you or your agent send the requests.

`underpaint pack` writes the guide, a prompt and a request that the video model accepts. The prompt says which colour stands for whom, and
then, shot by shot, the camera, who is on which side, what is behind them, which side of the letter we see, what they do and how they play it. A model drops
things from a long prompt and does not say which. So Underpaint keeps to the number of words that each model plays, leaves out what the guide shows anyway, and lists it. What you wrote stays.
For our run of 17 seconds that made 598 words out of 964. `--guide` chooses `plain`, `empty` or `jointed`: one scene, three films. `--blur 6` takes the guide out of focus by six pixels.

`underpaint frames` does the same for key frames: for each one the plan, the approved pictures of whoever is in it, and the words of that one moment, for three image models.

`underpaint match` takes a painted key frame and the second it is for. It finds the people in it and compares them with the plan: too
large, in the wrong place, missing, or one too many. `underpaint review` does the same for a finished video at every key moment. It also measures the length, finds the cuts,
puts plan and take side by side on one page, and prints a short list for each shot that is answered with yes or no. Both write questions for somebody who has not
read the script, because whoever made a picture sees in it what they asked for. The model that finds people runs on your own computer.

### Keep one look

A movie keeps its people, things and places in `movie.ts`, each described and pictured once. A scene takes them from there: `...ada.as("shop")`. The style of the movie, and the hour, the weather and the sky
of each sequence, go into every request too. A scene says only what is different.

```sh
underpaint library examples/the-key
```

It looks through every camera and lists which pictures are still missing, the most useful first. Underpaint has no taste of its own: it asks how your movie is photographed, and keeps the answer.

### Look round in it

```sh
underpaint open scenes/
```

<img src="docs/brand/desk.webp" alt="The desk: every scene of a movie at the left, the stage with the film camera floating over it, and a timeline of who does and says what" width="100%">

A folder is one movie, and every script in it is a scene, in the order of the file names. A [`movie.ts`](examples/the-key/movie.ts) beside them can give a title,
another order, a style and a library. Change a script, and the desk changes with it, at the same second. If a script breaks, the last good scene stays. Films in `takes/`
play beside the stage on one clock.

**Watch** (<kbd>W</kbd>) plays the whole movie on the whole screen, with its voices, sounds and captions. It looks like the film that `underpaint animatic` writes, but
nothing has to be rendered first, so it always shows the scripts as they are now. The controls go when the pointer rests, and <kbd>Esc</kbd> goes back to the desk at that second.

Almost everything happens in one place, and four views show it: the stage, the storyboard, the brief and the library (<kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> <kbd>4</kbd>).

- **The stage** shows the animatic, or the solids that the video model gets (<kbd>B</kbd>), with captions and sound (<kbd>M</kbd>). <kbd>C</kbd> goes from the free view to a
  seat behind the film camera, and to what that camera films. The free view finds a clear place at each cut. Turn it by hand and it stays there. <kbd>F</kbd> lets it follow again.
- **The storyboard** has one strip as long as the movie, and under it every scene with its shots, as pictures or as a list. The film goes on in a corner. Two
  fingers on a trackpad make the strip longer and the pictures larger.
- **The brief** is the whole movie in words, for a person or a video model. Nobody writes it. `underpaint brief scenes/` works it out from the scripts, so it cannot go stale.
- **The library** shows the style of the movie, where and when its scenes happen, and every character, extra, prop and set in its finished pictures. What has no picture yet stands there in grey, and those that the
  cameras need most come first.
- **A press on a scene or a shot takes you there** and plays just that part. **A double click opens it in a window**, with everything about it underneath: who and what is seen, the action,
  the key frames and the finished takes. People and props open in windows too: how they look, when they are seen, and their references. A window that opens from another one
  lies on top of it, and <kbd>Esc</kbd> goes back one.
- **The timeline** plays the movie, one scene or one shot, once or in a loop (<kbd>L</kbd>). It marks who is seen, who speaks and what is heard. The line under the pointer
  sticks to key frames, so one press lands exactly there. <kbd>J</kbd> and <kbd>K</kbd> go by shot, <kbd>↓</kbd> and <kbd>↑</kbd> by key frame. The eye on a row takes this person or thing
  off the stage, until you press it again.
- **The sidebar** follows the film: the scene that plays unfolds. Cast, extras, props and set dressing are folded under the scenes.

The circle beside a shot fills as the work goes on: staged, pictures under way, ready to film, filmed. A filled diamond is a frame that is worth a picture for the video model,
and a hollow one only helps a reader. `underpaint keys` prints both, and [Which frames are worth a picture](docs/key-frames.md) says how they are chosen. <kbd>⌘K</kbd> finds anything.

`underpaint desk <scene or folder> <to>` writes the same as files, for a page without a server.

## What it does

| Part                | What it does                                                                                                                                                 | State                                                                             |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------- |
| **Code mode**       | Stage levels, floors and rows of slabs, paired props, gates, and props carried in hand or under an arm until release                                         | [Rescue scene](examples/rescue.ts)                                                |
| **Acting**          | What people do beyond the stage, and how they play everything, in words that are timed and checked                                                           | Works                                                                             |
| **Actions**         | Walk, look, hold, hand over, touch, strike, open, sit, kneel, crouch, bow, fall, lie prone, hang, speak, roll, slide, dive and stumble                       | Getting up from prone includes an automatic brace                                 |
| **Physical acting** | Automatic limb limits, floor, seat and ledge support, weight transfer, wrist pulls that brake on release, and reactions to loads and prop hits               | [How to read the estimates](docs/motion.md#who-takes-the-weight)                  |
| **Checks**          | Staging, hands, acting, lines, cameras, cuts and promises about size, movement, support, carry, sustained wrist contact through a lift and speech            | Works. [Rescue regression tests](packages/runtimes/underpaint-cli/src/rescue.rs)  |
| **Guide geometry**  | `measure` exports exact pixel ownership and depth before blur, camera matrices, landmark tracks, in-frame occlusion and blockers                             | [Format and limits](docs/measurements.md)                                         |
| **Motion**          | `motion` checks hand contacts, planted feet, keyed acceleration and the apparent tilt of moving floors, then tests repairs against the original edit         | [Rehearse movement](docs/motion.md)                                               |
| **Sequences**       | `optimize` coordinates running bodies and four-legged rigs, searches moving cameras across cuts and verifies the chosen guide before export                  | [Rehearse a sequence](docs/sequence.md)                                           |
| **Camera search**   | `improve` tests angles, lenses and moving paths. It verifies the finalists at film resolution, saves an editable candidate and can render a local comparison | [Offline workflow](docs/measurements.md)                                          |
| **Quick review**    | `pulse` measures cuts, frame changes and still intervals across several videos. `--clay` estimates subject coverage in the coloured rehearsal                | [Guide and limits](docs/directing.md)                                             |
| **Expectations**    | 12 kinds of things that must be true, proved on every check                                                                                                  | Works                                                                             |
| **Camera**          | Ask for "medium, over his shoulder". Underpaint finds the place, follows like a tripod, dolly or hand, and can take a wall away                              | Works                                                                             |
| **Animatic**        | 14 materials in their real size, five skies, haze, lamps that throw shadows, clothes, hair and faces. No graphics card needed                                | Works                                                                             |
| **Sound**           | 42 sound effects made in code, 28 English voices from a model on your own computer, captions of both, all in place and in balance                            | Works, as a stand-in. Not a finished mix                                          |
| **Sound library**   | Free recordings and music from four sources, each with its licence checked, measured before it is chosen, and named in the credits                           | Works. An agent chooses by numbers and cannot hear                                |
| **Soundtrack**      | One mix for the whole film: steps and hits from what touches, changed by weight and speed, rooms, one music or a drum that follows the danger, voices        | Works on one film of 32 seconds, whose sound its owner likes                      |
| **Lip sync**        | Recorded lines go with the request, each with its speaker, its listener and its second                                                                       | Works. One paid take with two lines, both on the right lips                       |
| **Guides**          | One plain solid for each person and each animal, nobody at all, or jointed bodies. Each with its own prompt and request                                      | Works. Requests for Seedance 2.5 and 2.6. Muse Video 2 was driven by hand         |
| **Review**          | People, length and cuts, camera, leaps and missing things in pictures and videos, plan above take, a list for each shot, questions for a stranger            | Works for sizes and places. Not yet: who is who, or if it looks filmed            |
| **Desk**            | Any folder of scenes, live from the scripts: stage, storyboard, timeline, cast and takes                                                                     | Works, for looking. Scenes are changed in their script                            |
| **Library**         | One `movie.ts` with the style, and every character, prop, set and sky described and pictured once. It says which pictures are still missing                  | Works. Pictures are made elsewhere                                                |
| **Key frames**      | The few frames that are worth a picture for the video model, each with its reason                                                                            | Works, with a request for each. Not yet tried against other choices in paid takes |
| **Film Language**   | Check types on save, compare marked beats and preview camera and cut suggestions from looks, dialogue, movement, contact and repeated compositions           | [Workflow and limits](docs/film-language.md)                                      |
| **Camera rigs**     | Frame a list of subjects at a chosen angle, time a path by cuts or compose subject, fixed, route, mounted and group views with timed moves                   | [Camera controls and recipes](docs/sdk/camera.md)                                 |
| **Agent plugin**    | Optional entry points for writing, production and finishing. The CLI supplies the workflow                                                                   | [Reference guides](plugins/underpaint/references/README.md)                       |
| **Changes**         | Clothes that turn into others and places that give way, each with its seconds, its words and a picture of its middle                                         | Works in plans and requests. Not yet: the desk, a paid take                       |
| **Tries**           | Every paid picture and take, its price, what a person said, and what caused it. The next request begins with that                                            | Works                                                                             |
| **Next step**       | `underpaint next` says all that can be done now, and `underpaint prepare` makes what is free. Both stop what is not ready before money goes into it          | Works. Not yet tried by an agent that did not know it                             |
| **Bodies**          | Standing, walking, turning and running recorded from a real person, in nine manners, bent to fit the scene                                                   | Works                                                                             |
| **Physics**         | Things with a weight that fall, swing, slide, break and knock each other over, each from a named cause. Cloth and ropes are next                             | Works in plans and guides. Not yet: a paid take                                   |

We read what is out there before we built this. [Prior art](docs/prior-art.md) says what each tool does well, and what we did not find in any
of them.

## Fast enough to think with

An agent that waits six minutes for a preview will guess instead of look. Speed is a feature of the design, and
every number here was measured on this repository, on a small cloud machine with four processor cores and no graphics card.

| Step                                                                        | Time  |
| --------------------------------------------------------------------------- | ----- |
| `check` on the gate: 4 shots                                                | 40 ms |
| `check` on the tavern: 7 shots, 10 expectations, every contact              | 97 ms |
| `check` on a TypeScript scene, with the start of Node                       | 0.2 s |
| `sheet` of the tavern: 21 frames                                            | 2.7 s |
| `pack`: 17 seconds of guide at 1280 × 536, with prompt and request          | 13 s  |
| `animatic`: the same 17 seconds with materials, two lamps and their shadows | 53 s  |

## For agents

Agents have their own page: **[README.agents.md](README.agents.md)**. It holds the whole format, every rule and
the working loop, and leaves out everything on this page that does not help to make a scene.

To install the skills in Claude Code:

```console
/plugin marketplace add Braden1996/underpaint
/plugin install underpaint@underpaint
```

With the skills come the tools that find sounds. Claude Code starts them as `underpaint mcp`, so the `underpaint` command has to be on your search path.

Choose an [optional style recipe](docs/style-skills.md) when the brief calls for it. The code and checks also work without plugins.

The same folder, [`plugins/underpaint`](plugins/underpaint), carries the manifest that ChatGPT and Codex read.

## Words you will meet

| Word              | Meaning                                                                                                      |
| ----------------- | ------------------------------------------------------------------------------------------------------------ |
| **Animatic**      | The film before the film, for people: everybody in their clothes, with voices, sounds and captions           |
| **Guide**         | The same film for a video model: a plain solid for each person, silent                                       |
| **Blocking**      | Where people stand and when they move                                                                        |
| **Shot**          | One view, from one cut to the next                                                                           |
| **Take**          | One finished try at a shot or a film. Here: what the video model sends back                                  |
| **The line**      | An imaginary line between two people. Keep the camera on one side of it and they never swap places on screen |
| **Lens**          | A small number (28) sees a wide view. A large number (85) sees a narrow one and brings the background closer |
| **Contact sheet** | One picture with small frames from each shot                                                                 |

## Build it

You need [Rust](https://rustup.rs) and [Sergeant](https://github.com/Braden1996/sergeant-releases), which runs every check. The desk also needs [Bun](https://bun.sh) and [Node](https://nodejs.org).
To write an `.mp4` or review a video you also need [ffmpeg](https://ffmpeg.org).

```console
git clone https://github.com/Braden1996/underpaint && cd underpaint
cargo run --release -- check examples/letter.scene.json
cargo run --release -- animatic examples/letter.scene.json letter.mp4

mise install
sgt install --frozen
sgt check    # format, lints, types (including examples) and crate layers
sgt test
```

The desk is a React app that Vite builds, with a small Rust server behind it. Sergeant builds and runs both. It needs nothing but your own computer:

```console
sgt install --frozen

# While you work on it: the page changes as you edit it, and the server starts again.
UNDERPAINT_MOVIE=~/films/my-movie sgt dev underpaint-renderer

# The finished parts: the command, the desk and the desktop app, in .sergeant/out/underpaint/
sgt build
.sergeant/out/underpaint/cli/underpaint-cli open ~/films/my-movie
.sergeant/out/underpaint/main/underpaint-main
```

The desktop app has the same desk in a window of its own. It remembers your movies, and opens a folder that you drop on it. There is no download yet: the first one will be for the Mac.
[Contributing](.github/CONTRIBUTING.md) lists what Linux needs to build it, and how to pack it.

Without `UNDERPAINT_MOVIE` it shows the examples.

| Read this                               | To learn                                                    |
| --------------------------------------- | ----------------------------------------------------------- |
| [Architecture](docs/architecture.md)    | What each crate owns, and why scenes are stored as they are |
| [Roadmap](docs/roadmap.md)              | What is next, and the test that decides each step           |
| [Prior art](docs/prior-art.md)          | The tools and papers we studied, and what we took from each |
| [Contributing](.github/CONTRIBUTING.md) | How to change this repository                               |

## Licence

[MIT](LICENSE), except for the recordings of people. They are pieces of the
[100STYLE](https://zenodo.org/records/8127870) dataset by Ian Mason, Sebastian Starke and Taku Komura, under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [What we changed](packages/libraries/rust/pure/block-in-bank/src/people/README.md) is written beside them. We are not
lawyers: a line of credit under a published film is polite, and settles the question. The people in the banner do not exist: it is an illustration, made with an image model over a
frame from an early prototype. Every other picture on this page is output from Underpaint. The letters on sheets
and plans are Instrument Sans, under the [SIL Open Font License](packages/libraries/rust/pure/block-in-draw/src/font/OFL.txt).
